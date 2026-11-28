//! Coverage tests for the auto-generated `RecordPatcher` impls — proves the
//! `#[derive(RecordPatcher)]` macro handles every field shape currently in
//! use across `references/`: strings, primitives of varying widths, u8
//! arrays, and enum-discriminants. Hand-rolled patchers (multi-section
//! INIs, scripts, dialogues) live in their own files alongside these.

#[cfg(test)]
mod tests {
    use crate::modding::patcher::RecordPatcher;
    use crate::modding::patchers::{EditItemPatcher, HealItemPatcher};
    use crate::modding::value::Value;
    use crate::references::edit_item_db::EditItem;
    use crate::references::enums::{EditItemEffect, HealItemFlag};
    use crate::references::extractor::Extractor;
    use crate::references::heal_item_db::HealItem;
    use std::io::Cursor;

    // -------------------------------------------------------------------- HealItem

    fn heal_blob() -> Vec<u8> {
        let mut data = 1i32.to_le_bytes().to_vec();
        let mut name_buf = [0u8; 30];
        name_buf[..6].copy_from_slice(b"Potion");
        data.extend_from_slice(&name_buf);
        data.extend(vec![0u8; 202]); // description
        data.extend_from_slice(&50i32.to_le_bytes()); // base_price
        data.extend_from_slice(&0i32.to_le_bytes()); // runtime item index slot
        data.extend_from_slice(&100i16.to_le_bytes()); // health_points
        data.extend(vec![0u8; 7]); // MP + five effect flags
        data.extend(vec![0u8; 3]); // reserved trailer
        data
    }

    fn parse_heal(b: &[u8]) -> Vec<HealItem> {
        HealItem::parse(&mut Cursor::new(b), b.len() as u64).unwrap()
    }

    #[test]
    fn heal_string_field() {
        let p = HealItemPatcher;
        let out = p
            .apply_field(&heal_blob(), 0, "name", &Value::String("Elixir".into()))
            .unwrap();
        assert_eq!(parse_heal(&out)[0].name, "Elixir");
    }

    #[test]
    fn heal_i16_primitive_via_i64() {
        let p = HealItemPatcher;
        let out = p
            .apply_field(&heal_blob(), 0, "health_points", &Value::I64(250))
            .unwrap();
        assert_eq!(parse_heal(&out)[0].health_points, 250);
    }

    #[test]
    fn heal_i32_primitive_via_string() {
        let p = HealItemPatcher;
        let out = p
            .apply_field(&heal_blob(), 0, "base_price", &Value::String("999".into()))
            .unwrap();
        assert_eq!(parse_heal(&out)[0].base_price, 999);
    }

    #[test]
    fn heal_enum_from_u8_via_i64() {
        // HealItemFlag::Active discriminant.
        let active_disc = u8::from(HealItemFlag::Active);
        let p = HealItemPatcher;
        let out = p
            .apply_field(
                &heal_blob(),
                0,
                "cures_poison",
                &Value::I64(active_disc as i64),
            )
            .unwrap();
        assert_eq!(parse_heal(&out)[0].cures_poison, HealItemFlag::Active);
    }

    #[test]
    fn heal_enum_invalid_discriminant_falls_back_to_default() {
        // Per the parse-side behavior, an unknown discriminant becomes
        // `Default::default()`. We mirror that on patch.
        let p = HealItemPatcher;
        let out = p
            .apply_field(&heal_blob(), 0, "cures_poison", &Value::I64(255))
            .unwrap();
        assert_eq!(parse_heal(&out)[0].cures_poison, HealItemFlag::default());
    }

    #[test]
    fn heal_runtime_item_index_slot_via_i64() {
        let p = HealItemPatcher;
        let out = p
            .apply_field(&heal_blob(), 0, "runtime_item_index_slot", &Value::I64(42))
            .unwrap();
        assert_eq!(parse_heal(&out)[0].runtime_item_index_slot, 42);
    }

    // -------------------------------------------------------------------- EditItem

    fn edit_blob() -> Vec<u8> {
        // 4-byte header + 268-byte record.
        let mut data = 1i32.to_le_bytes().to_vec();
        let mut name_buf = [0u8; 30];
        name_buf[..5].copy_from_slice(b"Sword");
        data.extend_from_slice(&name_buf);
        data.extend(vec![0u8; 202]);
        // 13 i16 fields (base_price, padding1-3, hp, mp, str, agi, wis, con,
        // dodge, hit, offense), defense, magical_power, item_destroying_power
        // = 16 i16 = 32 bytes
        data.extend(vec![0u8; 32]);
        // padding4 u8 + modifies_item u8 + additional_effect i16 = 4 bytes
        data.extend(vec![0u8; 4]);
        data
    }

    fn parse_edit(b: &[u8]) -> Vec<EditItem> {
        EditItem::parse(&mut Cursor::new(b), b.len() as u64).unwrap()
    }

    #[test]
    fn edit_index_field_rejected() {
        let p = EditItemPatcher;
        let err = p
            .apply_field(&edit_blob(), 0, "index", &Value::I64(7))
            .unwrap_err();
        assert!(err.to_string().contains("positional"));
    }

    #[test]
    fn edit_enum_from_i16_via_i64() {
        let p = EditItemPatcher;
        let target = i16::from(EditItemEffect::HealthLeech);
        let out = p
            .apply_field(
                &edit_blob(),
                0,
                "additional_effect",
                &Value::I64(target as i64),
            )
            .unwrap();
        assert_eq!(
            parse_edit(&out)[0].additional_effect,
            EditItemEffect::HealthLeech
        );
    }

    #[test]
    fn edit_unknown_field_errors() {
        let p = EditItemPatcher;
        let err = p
            .apply_field(&edit_blob(), 0, "nonexistent", &Value::I64(1))
            .unwrap_err();
        assert!(err.to_string().contains("unknown field"));
    }

    #[test]
    fn binary_u8_field_rejects_out_of_range_i64() {
        let p = EditItemPatcher;
        let err = p
            .apply_field(&edit_blob(), 0, "reserved_byte", &Value::I64(300))
            .unwrap_err();
        assert!(
            err.to_string().contains("reserved_byte"),
            "error must name the offending field: {err}"
        );
    }

    #[test]
    fn binary_i32_field_rejects_out_of_range_i64() {
        let p = EditItemPatcher;
        let err = p
            .apply_field(&edit_blob(), 0, "base_price", &Value::I64(5_000_000_000))
            .unwrap_err();
        assert!(
            err.to_string().contains("base_price"),
            "error must name the offending field: {err}"
        );
    }

    #[test]
    fn binary_enum_field_rejects_out_of_range_wire_value() {
        let p = EditItemPatcher;
        let err = p
            .apply_field(&edit_blob(), 0, "modifies_item", &Value::I64(300))
            .unwrap_err();
        assert!(
            err.to_string().contains("modifies_item"),
            "error must name the offending field: {err}"
        );
    }

    #[test]
    fn text_i32_field_rejects_out_of_range_i64() {
        let p = crate::modding::patchers::ExtraPatcher;
        let err = p
            .apply_field(
                b"1,sprite,0,null\r\n",
                0,
                "activation_sprite_frame_mode",
                &Value::I64(5_000_000_000),
            )
            .unwrap_err();
        assert!(
            err.to_string().contains("activation_sprite_frame_mode"),
            "error must name the offending field: {err}"
        );
    }

    #[test]
    fn text_enum_field_rejects_out_of_range_i64() {
        let p = crate::modding::patchers::MapPatcher;
        let err = p
            .apply_field(&allmap_blob(), 0, "lighting", &Value::I64(5_000_000_000))
            .unwrap_err();
        assert!(
            err.to_string().contains("lighting"),
            "error must name the offending field: {err}"
        );
    }

    // -------------------------------------------------------------------- ExtraRef (pattern + complex enums)

    fn extra_ref_blob() -> Vec<u8> {
        let mut data = 1i32.to_le_bytes().to_vec();
        let mut rec = vec![0u8; 184];
        rec[0] = 1; // number_in_file
        rec[2] = 3; // ext_id
        rec[3..3 + 6].copy_from_slice(b"Chest1");
        // x_pos at 36
        rec[36..40].copy_from_slice(&10i32.to_le_bytes());
        // y_pos at 40
        rec[40..44].copy_from_slice(&20i32.to_le_bytes());
        // gold at 80
        rec[80..84].copy_from_slice(&50i32.to_le_bytes());
        data.extend_from_slice(&rec);
        data
    }

    fn parse_extra(b: &[u8]) -> Vec<crate::references::extra_ref::ExtraRef> {
        crate::references::extra_ref::ExtraRef::parse(&mut Cursor::new(b), b.len() as u64).unwrap()
    }

    #[test]
    fn extra_ref_string_field() {
        let p = crate::modding::patchers::ExtraRefPatcher;
        let out = p
            .apply_field(
                &extra_ref_blob(),
                0,
                "object_name",
                &Value::String("Treasure".into()),
            )
            .unwrap();
        assert_eq!(parse_extra(&out)[0].object_name, "Treasure");
    }

    #[test]
    fn extra_ref_i32_primitive() {
        let p = crate::modding::patchers::ExtraRefPatcher;
        let out = p
            .apply_field(&extra_ref_blob(), 0, "gold_amount", &Value::I64(9999))
            .unwrap();
        assert_eq!(parse_extra(&out)[0].gold_amount, 9999);
    }

    #[test]
    fn extra_ref_vec_u8_field() {
        let p = crate::modding::patchers::ExtraRefPatcher;
        let bytes = vec![0xAA, 0xBB, 0xCC];
        let out = p
            .apply_field(
                &extra_ref_blob(),
                0,
                "direction_padding",
                &Value::Bytes(bytes.clone()),
            )
            .unwrap();
        assert_eq!(parse_extra(&out)[0].direction_padding, bytes);
    }

    #[test]
    fn extra_ref_enum_from_i32_via_i64() {
        // BooleanFlag::True discriminant = 1 (per references/enums.rs).
        use crate::references::enums::BooleanFlag;
        let p = crate::modding::patchers::ExtraRefPatcher;
        let out = p
            .apply_field(&extra_ref_blob(), 0, "requires_key", &Value::I64(1))
            .unwrap();
        let parsed = &parse_extra(&out)[0];
        assert_ne!(parsed.requires_key, BooleanFlag::default());
    }

    #[test]
    fn extra_ref_wide_enum_wire_is_u8() {
        // open_sfx_id is a plain u8 Wave.ini index (record +0xAC); the old
        // ActivationEffectId enum collapsed unknown indices to 255.
        let p = crate::modding::patchers::ExtraRefPatcher;
        let out = p
            .apply_field(&extra_ref_blob(), 0, "open_sfx_id", &Value::I64(1))
            .unwrap();
        // Round-trip should not panic; just verify parse succeeds.
        assert!(!parse_extra(&out).is_empty());
    }

    #[test]
    fn extra_ref_inventory_item_rejects_out_of_range_i64() {
        let p = crate::modding::patchers::ExtraRefPatcher;
        let err = p
            .apply_field(
                &extra_ref_blob(),
                0,
                "required_item",
                &Value::I64(i32::MAX as i64 + 1),
            )
            .unwrap_err();
        let msg = err.to_string();
        assert!(
            msg.contains("required_item") && msg.contains("i32"),
            "an out-of-range inventory id must be rejected, got: {msg}"
        );
    }

    #[test]
    fn extra_ref_id_field_rejected() {
        let p = crate::modding::patchers::ExtraRefPatcher;
        let err = p
            .apply_field(&extra_ref_blob(), 0, "record_index", &Value::I64(7))
            .unwrap_err();
        assert!(err.to_string().contains("positional"));
    }

    // -------------------------------------------------------------------- Monster (binary, no header)

    fn monster_blob() -> Vec<u8> {
        // 24-byte name + 34 × i32 = 160 bytes; no record-count header
        // (`counter_size = 0`).
        let mut data = Vec::with_capacity(160);
        let mut name = [0u8; 24];
        name[..6].copy_from_slice(b"Goblin");
        data.extend_from_slice(&name);
        for _ in 0..34 {
            data.extend_from_slice(&0i32.to_le_bytes());
        }
        data
    }

    fn parse_monster(b: &[u8]) -> Vec<crate::references::monster_db::Monster> {
        crate::references::monster_db::Monster::parse(&mut Cursor::new(b), b.len() as u64).unwrap()
    }

    #[test]
    fn monster_string_field() {
        let p = crate::modding::patchers::MonsterPatcher;
        let out = p
            .apply_field(&monster_blob(), 0, "name", &Value::String("Dragon".into()))
            .unwrap();
        assert_eq!(parse_monster(&out)[0].name, "Dragon");
    }

    #[test]
    fn monster_i32_field() {
        let p = crate::modding::patchers::MonsterPatcher;
        let out = p
            .apply_field(&monster_blob(), 0, "health_points_max", &Value::I64(500))
            .unwrap();
        assert_eq!(parse_monster(&out)[0].health_points_max, 500);
    }

    #[test]
    fn monster_index_field_rejected() {
        let p = crate::modding::patchers::MonsterPatcher;
        let err = p
            .apply_field(&monster_blob(), 0, "id", &Value::I64(7))
            .unwrap_err();
        assert!(err.to_string().contains("positional"));
    }

    // -------------------------------------------------------------------- AllMap.ini (text, derived)

    fn allmap_blob() -> Vec<u8> {
        b"1,cat1,Forest,null,null,0\r\n2,cat2,Dungeon,pgp2,dlg2,1\r\n".to_vec()
    }

    fn parse_allmap(b: &[u8]) -> Vec<crate::references::all_map_ini::Map> {
        crate::references::all_map_ini::Map::parse(&mut Cursor::new(b), b.len() as u64).unwrap()
    }

    #[test]
    fn allmap_string_field() {
        let p = crate::modding::patchers::MapPatcher;
        let out = p
            .apply_field(
                &allmap_blob(),
                0,
                "map_name",
                &Value::String("Plains".into()),
            )
            .unwrap();
        let recs = parse_allmap(&out);
        assert_eq!(recs[0].map_name, "Plains");
        assert_eq!(recs[1].map_name, "Dungeon"); // row 1 untouched
    }

    #[test]
    fn allmap_option_string_set_to_some() {
        let p = crate::modding::patchers::MapPatcher;
        let out = p
            .apply_field(
                &allmap_blob(),
                0,
                "pgp_filename",
                &Value::String("new.pgp".into()),
            )
            .unwrap();
        assert_eq!(
            parse_allmap(&out)[0].pgp_filename.as_deref(),
            Some("new.pgp")
        );
    }

    #[test]
    fn allmap_option_string_set_to_null_via_string_literal() {
        let p = crate::modding::patchers::MapPatcher;
        let out = p
            .apply_field(
                &allmap_blob(),
                1,
                "pgp_filename",
                &Value::String("null".into()),
            )
            .unwrap();
        assert_eq!(parse_allmap(&out)[1].pgp_filename, None);
    }

    #[test]
    fn allmap_enum_field_via_i64() {
        // MapLighting::Dark == 1
        let p = crate::modding::patchers::MapPatcher;
        let out = p
            .apply_field(&allmap_blob(), 0, "lighting", &Value::I64(1))
            .unwrap();
        use crate::references::enums::MapLighting;
        assert_eq!(parse_allmap(&out)[0].lighting, MapLighting::Dark);
    }

    #[test]
    fn allmap_id_field_rejected() {
        let p = crate::modding::patchers::MapPatcher;
        let err = p
            .apply_field(&allmap_blob(), 0, "id", &Value::I64(99))
            .unwrap_err();
        assert!(err.to_string().contains("positional"));
    }

    // -------------------------------------------------------------------- Eventnpc.ref (text, derived)

    #[test]
    fn eventnpc_text_record() {
        use crate::references::event_npc_ref::{COLUMN_COUNT, EventNpcRef};
        let p = crate::modding::patchers::EventNpcRefPatcher;

        // A well-formed row carries 40 columns.
        let row = |id: i32, npc_ini_id: i32, name: &str| -> String {
            let mut columns = vec![
                id.to_string(),
                npc_ini_id.to_string(),
                name.to_string(),
                "0".to_string(),
            ];
            columns.extend(std::iter::repeat_n(
                "0".to_string(),
                COLUMN_COUNT - columns.len(),
            ));
            columns.join(",")
        };
        let blob = format!(
            "{}\r\n{}\r\n",
            row(0, 61, "Guard Bob"),
            row(1, 9, "Merchant")
        );

        let out = p
            .apply_field(blob.as_bytes(), 1, "name", &Value::String("Hero".into()))
            .unwrap();
        let recs = EventNpcRef::parse(&mut Cursor::new(&out), out.len() as u64).unwrap();
        assert_eq!(recs[1].name, "Hero");
        assert_eq!(recs[0].name, "Guard Bob");
    }
}
