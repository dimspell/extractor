//! Editable fields of the per-map entity tables (all nine `MapsTableKind`s),
//! with get/set accessors over `MapSectionData` and `map:` history-field
//! encoding, so the Maps section uses the same table + inspector-aside editing
//! idiom as the Inventory and Events → Session sections.
//!
//! Field specs: a numeric type (`u8`/`u16`/`u32`/`i8`/`i16`/`i32`) parses with
//! `str::parse`; `string` is free text; `loot` is the `InventoryItem` wire word
//! (`raw()` i32); `hexarr`/`hexvec` are byte arrays shown as hex.

use dispel_core::references::enums::InventoryItem;
use dispel_core::references::save_file::{
    DrawItemEditItem, DrawItemEventItem, DrawItemHealItem, DrawItemMiscItem, DrawItemWeaponItem,
    ExtraObjectRecord, ExtraObjectTrailerRecord, MapSectionData, MonsterRecord, NpcRecord,
};

use super::state::MapsTableKind;
use super::update::table::hex_bytes;

/// Parse a hex string (`"DE AD BE"` or `"DEADBE"`) into bytes.
fn parse_hex_bytes(value: &str) -> Result<Vec<u8>, String> {
    let cleaned: String = value.chars().filter(|c| !c.is_whitespace()).collect();
    if !cleaned.len().is_multiple_of(2) {
        return Err(format!("hex value \"{value}\" has an odd number of digits"));
    }
    (0..cleaned.len())
        .step_by(2)
        .map(|i| {
            u8::from_str_radix(&cleaned[i..i + 2], 16)
                .map_err(|_| format!("hex value \"{value}\" is not valid hex"))
        })
        .collect()
}

macro_rules! map_field_get {
    ($r:ident, $f:ident, string) => {
        $r.$f.clone()
    };
    ($r:ident, $f:ident, loot) => {
        $r.$f.raw().to_string()
    };
    ($r:ident, $f:ident, hexarr) => {
        hex_bytes(&$r.$f)
    };
    ($r:ident, $f:ident, hexvec) => {
        hex_bytes(&$r.$f)
    };
    ($r:ident, $f:ident, $t:ident) => {
        $r.$f.to_string()
    };
}

macro_rules! map_field_set {
    ($r:ident, $f:ident, string, $v:expr, $label:expr) => {{
        $r.$f = $v.to_string();
        Ok(())
    }};
    ($r:ident, $f:ident, loot, $v:expr, $label:expr) => {{
        $r.$f = InventoryItem::from(
            $v.parse::<i32>()
                .map_err(|_| format!("{} expects an i32 wire value, got \"{}\"", $label, $v))?,
        );
        Ok(())
    }};
    ($r:ident, $f:ident, hexarr, $v:expr, $label:expr) => {{
        let bytes = parse_hex_bytes($v).map_err(|e| format!("{}: {e}", $label))?;
        $r.$f = bytes.as_slice().try_into().map_err(|_| {
            format!(
                "{} expects {} hex bytes, got {}",
                $label,
                $r.$f.len(),
                bytes.len()
            )
        })?;
        Ok(())
    }};
    ($r:ident, $f:ident, hexvec, $v:expr, $label:expr) => {{
        $r.$f = parse_hex_bytes($v).map_err(|e| format!("{}: {e}", $label))?;
        Ok(())
    }};
    ($r:ident, $f:ident, $t:ident, $v:expr, $label:expr) => {{
        $r.$f = $v.parse::<$t>().map_err(|_| {
            format!(
                "{} expects a {} value, got \"{}\"",
                $label,
                stringify!($t),
                $v
            )
        })?;
        Ok(())
    }};
}

macro_rules! define_map_fields {
    ($( ($kind:ident, $get:expr, $getm:expr, $ty:ty) { $( $name:ident : $spec:ident ),* $(,)? } ),* $(,)?) => {
        /// Editable fields of a map table kind as `(field name, label)`.
        pub fn fields(kind: MapsTableKind) -> &'static [(&'static str, &'static str)] {
            match kind {
                $( MapsTableKind::$kind => &[$((stringify!($name), stringify!($name))),*], )*
            }
        }

        /// Number of records in the table.
        pub fn row_count(map: &MapSectionData, kind: MapsTableKind) -> usize {
            match kind {
                $( MapsTableKind::$kind => { let get: fn(&MapSectionData) -> &Vec<$ty> = $get; get(map).len() } )*
            }
        }

        /// Read a field of the record at `idx`.
        pub fn get_field(
            map: &MapSectionData,
            kind: MapsTableKind,
            idx: usize,
            name: &str,
        ) -> Option<String> {
            match kind {
                $(
                    MapsTableKind::$kind => {
                        let get: fn(&MapSectionData) -> &Vec<$ty> = $get;
                        let record: &$ty = get(map).get(idx)?;
                        match name {
                            $( stringify!($name) => Some(map_field_get!(record, $name, $spec)), )*
                            _ => None,
                        }
                    }
                )*
            }
        }

        /// Parse `value` and assign it to the named field of the record at `idx`.
        pub fn set_field(
            map: &mut MapSectionData,
            kind: MapsTableKind,
            idx: usize,
            name: &str,
            value: &str,
        ) -> Result<(), String> {
            match kind {
                $(
                    MapsTableKind::$kind => {
                        let getm: fn(&mut MapSectionData) -> &mut Vec<$ty> = $getm;
                        let record: &mut $ty = getm(map)
                            .get_mut(idx)
                            .ok_or_else(|| format!("no {kind:?} record at index {idx}"))?;
                        match name {
                            $(
                                stringify!($name) => {
                                    map_field_set!(record, $name, $spec, value, stringify!($name))
                                }
                            )*
                            _ => Err(format!("unknown map field \"{name}\"")),
                        }
                    }
                )*
            }
        }
    };
}

define_map_fields! {
    (Monsters, |m: &MapSectionData| &m.monsters, |m: &mut MapSectionData| &mut m.monsters, MonsterRecord) {
        ai_action_state: u32, record_index: u32, sprite_frame_id: u32, name: string,
        monster_db_id: u32, hp_current: u16, hp_maximum: u16, mp_current: u16, mp_maximum: u16,
        attack_cooldown_ticks: u8, hit_rate: u8, dodge_rate: u8, offense_rate: u16,
        defense_rate: u16, magic_rate: u16, is_undead: u8, has_blood: u8, monster_ai_type: u8,
        experience_on_kill: u16, gold_drop_on_kill: u16, distance_range_size: u8,
        detection_sight_size: u8, aggression_flag: u8, spell_slot_1: i8, spell_slot_2: i8,
        spell_slot_3: i8, oversize: u8, magic_level: u32, patrol_countdown: u8, behavior_flag: u8,
        ai_state: u8, ai_sub_state: u8, movement_direction: u8, target_position_x: u32,
        target_position_y: u32, status_effect_ticks_remaining: u32, status_effect_type: u32,
        polymorph_transition_gate: u8, combat_target_entity_index: u32, event_id_on_kill: u32,
        status_effect_parameter: i32, current_position_x: u16, current_position_y: u16,
        spawn_position_x: u16, spawn_position_y: u16, path_target_x: u16, path_target_y: u16,
        render_direction_flag: u8, cell_offset_x: u8, cell_offset_y: u8, own_entity_id: u16,
        marker_byte: u8, movement_animation_frame: u8, dead_or_removed_flag: u8,
        sprite_render_override_pending: u8, movement_animation_frame_count: u32,
        periodic_status_animation_timer: u32, status_effect_animation_frame: u32,
        status_effect_animation_active: u8, status_effect_animation_ticks_remaining: u32,
        ground_effect_animation_active: u8, ground_effect_animation_frame: u32,
        selected_spell_id: i32, path_buffer_length: u32, path_buffer_index: u32,
        loot_item1: loot, loot_item2: loot, loot_item3: loot,
        force_ai_update: u32, drop_all_loot: u32, respawn_timer: u32, saved_sprite_frame_id: u32,
        saved_render_direction: u32, special_attack: u32, special_attack_chance: u32,
        special_attack_duration: u32, special_attack_effect_ticks_remaining: u32,
        special_attack_effect_frame: u32, boldness: u32, attack_speed: u32, guard_flag: u8,
        guard_effect_active: u8, guard_effect_frame: u32, blood_effect_active: u8,
        blood_effect_frame: u32, blood_effect_direction: u32, timed_overlay_active: u8,
        timed_overlay_ticks_remaining: u32, flee_throttle: u32, sight_backup: u8,
        patrol_countdown_backup: u8, hidden_or_delisted_flag: u8, path_waypoint_x: u32,
        path_waypoint_y: u32, polymorph_form_present: u8, polymorph_form_record: hexvec,
    },
    (Npcs, |m: &MapSectionData| &m.npcs, |m: &mut MapSectionData| &mut m.npcs, NpcRecord) {
        name: string, role_description: string, movement_state: u32, tile_data_entry: u32,
        path_progress: u32, current_position_x: u16, current_position_y: u16,
        last_position_x: u16, last_position_y: u16, target_position_x: u16, target_position_y: u16,
        path_destination_x: u16, path_destination_y: u16, render_direction_flag: u8,
        cell_offset_x: u8, cell_offset_y: u8, map_npc_index_plus_500: u16,
        path_step_direction: u8, path_step_animation_frame: u8, path_handle: u32,
        path_step_counter: u32, npc_ini_id: u8, patrol_waypoint_count: u8,
        current_patrol_waypoint_index: u8, world_active: u8, transient_spawn: u8,
        removed_from_world: u8, event_npc_origin: u8, current_waypoint_index: u8,
        player_interaction_latched: u8, wait_tick_counter: u32, padding_0x90: u32,
        footprint_flag: u32, npc_ref_party_member_slot: u8, npc_ref_show_on_event_id: u32,
        npc_ref_movement_mode: u8,
        waypoint1_filled: u32, waypoint1_x: u32, waypoint1_y: u32, waypoint1_wait_time: u32,
        waypoint1_facing_direction: u32, waypoint1_animation_category: u32,
        waypoint2_filled: u32, waypoint2_x: u32, waypoint2_y: u32, waypoint2_wait_time: u32,
        waypoint2_facing_direction: u32, waypoint2_animation_category: u32,
        waypoint3_filled: u32, waypoint3_x: u32, waypoint3_y: u32, waypoint3_wait_time: u32,
        waypoint3_facing_direction: u32, waypoint3_animation_category: u32,
        waypoint4_filled: u32, waypoint4_x: u32, waypoint4_y: u32, waypoint4_wait_time: u32,
        waypoint4_facing_direction: u32, waypoint4_animation_category: u32,
        activation_rect_x1: u32, activation_rect_y1: u32, activation_rect_x2: u32,
        activation_rect_y2: u32, npc_ref_interaction_mode: u8, npc_ref_interaction_result: u32,
        npc_ref_interaction_range: u8, npc_ref_dialog_id: u32, dialogue_face_sprite_id: u8,
        move_mode: u32, start_dialogue_on_arrival: u32, runtime_target_position_x: u32,
        runtime_target_position_y: u32, arrival_dialogue_id: u32, freeze_flag: u32,
        freeze_counter: u32,
    },
    (ExtraObjects, |m: &MapSectionData| &m.extra_objects, |m: &mut MapSectionData| &mut m.extra_objects, ExtraObjectRecord) {
        render_state_slot: u32, render_variant_index: u32, current_sprite_frame: u32,
        map_object_id: u16, extra_definition_id: u8, object_name: string, object_type: u8,
        map_x: u32, map_y: u32, direction: u8, direction_padding: hexarr,
        interaction_state: u32, requires_key: u32, required_item: u32, required_item2: u32,
        requirement_range_2_start: u32, requirement_range_2_end: u32,
        requirement_range_3_start: u32, requirement_range_3_end: u32, gold_amount: u32,
        loot_item: u32, loot_item_count: u32, additional_loot_1: u32, additional_loot_1_count: u32,
        additional_loot_2: u32, additional_loot_2_count: u32, loot_delivery_mode: u32,
        is_trapped: u32, trap_spell_id: u32, padding_0x78: u32, padding_0x7c: u32,
        use_counter: u32, interaction_event_id: u32, interaction_message_id: u32,
        footprint_width: u32, footprint_height: u32, footprint_orientation: u8,
        interaction_range: u8, interaction_range_padding: hexarr, is_quest_element: u32,
        post_activation_tile_flag: u32, post_activation_footprint_mode: u32,
        reset_to_base_sprite_frame: u32, alternate_render_mode: u32, wave_index: u32,
        active_overlay_enabled: u32, map_object_active: u32, interaction_pending: u32,
    },
    (Weapon, |m: &MapSectionData| &m.draw_items_weapon, |m: &mut MapSectionData| &mut m.draw_items_weapon, DrawItemWeaponItem) {
        name: string, description: string, base_price: u32, weapon_item_id: u32,
        health_points: i16, mana_points: i16, strength: i16, agility: i16, wisdom: i16,
        constitution: i16, to_dodge: i16, to_hit: i16, attack: i16, defense: i16,
        magical_strength: i16, modification_budget: i16, weapon_proc: i32, req_strength: i32,
        req_agility: i32, req_wisdom: i32, req_constitution: i32, map_coordinate_x: u32,
        map_coordinate_y: u32, ground_item_object_id: u16, ground_item_object_id_padding: hexarr,
    },
    (Heal, |m: &MapSectionData| &m.draw_items_heal, |m: &mut MapSectionData| &mut m.draw_items_heal, DrawItemHealItem) {
        name: string, description: string, base_price: u32, heal_item_id: u32,
        health_points: i16, mana_points: i16, restore_full_health: u8, restore_full_mana: u8,
        poison_heal: u8, cures_paralysis: u8, polimorph_heal: u8, reserved_0xf9: u8,
        stock_instance_count: u16, map_coordinate_x: u32, map_coordinate_y: u32,
        ground_item_object_id: u16, ground_item_object_id_padding: hexarr,
    },
    (Edit, |m: &MapSectionData| &m.draw_items_edit, |m: &mut MapSectionData| &mut m.draw_items_edit, DrawItemEditItem) {
        name: string, description: string, base_price: u32, edit_item_id: u32,
        health_points: i16, mana_points: i16, strength: i16, agility: i16, wisdom: i16,
        constitution: i16, to_dodge: i16, to_hit: i16, offense: i16, defense: i16,
        magical_power: i16, modification_cost: i16, reserved_0x108: u8, modifies_item: u8,
        additional_effect: i16, map_coordinate_x: u32, map_coordinate_y: u32,
        ground_item_object_id: u16, ground_item_object_id_padding: hexarr,
    },
    (Misc, |m: &MapSectionData| &m.draw_items_misc, |m: &mut MapSectionData| &mut m.draw_items_misc, DrawItemMiscItem) {
        name: string, description: string, base_price: u32, rune_mark_x: u32, rune_mark_y: u32,
        rune_mark_map_id: u32, unassigned_word: u32, misc_item_id: u32, map_coordinate_x: u32,
        map_coordinate_y: u32, ground_item_object_id: u16, ground_item_object_id_padding: hexarr,
    },
    (Event, |m: &MapSectionData| &m.draw_items_event, |m: &mut MapSectionData| &mut m.draw_items_event, DrawItemEventItem) {
        name: string, description: string, base_price: u32, event_item_id: u32,
        map_coordinate_x: u32, map_coordinate_y: u32, ground_item_object_id: u16,
        ground_item_object_id_padding: hexarr,
    },
    (PendingPlacements, |m: &MapSectionData| &m.extra_objects_trailer.records, |m: &mut MapSectionData| &mut m.extra_objects_trailer.records, ExtraObjectTrailerRecord) {
        item_category: u8, padding_0x01: u8, global_item_id: u16, landing_draw_count: u8,
        landing_draw_limit: u8, padding_0x06_0x07: hexarr, category_table_index: u32,
        owner_player_id: u16, padding_0x0e_0x0f: hexarr, map_x: i32, map_y: i32,
    },
}

/// A parsed `map:` history field.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MapHistoryField {
    /// `map:<map>:<Kind>:<index>:<field>` — a map table record field.
    Table(usize, MapsTableKind, usize, String),
    /// `map_trailer:<map>:<field>` — an extra-objects trailer header field.
    Trailer(usize, String),
}

/// History field for a map-table edit.
pub fn history_field(map: usize, kind: MapsTableKind, idx: usize, field: &str) -> String {
    format!("map:{map}:{kind:?}:{idx}:{field}")
}

/// History field for an extra-objects trailer header edit.
pub fn trailer_history_field(map: usize, field: &str) -> String {
    format!("map_trailer:{map}:{field}")
}

/// Editable fields of the ground-item trailer header (the give-item offer
/// triple) as `(name, label)`.
/// `tail_size` is derived — the codec validates it against the actual payload
/// on save — so it is displayed read-only and not listed here.
pub static TRAILER_FIELDS: &[(&str, &str)] = &[
    ("give_offer_active", "Give-Item Offer Active"),
    ("pending_target_object_id", "Pending Target Object ID"),
    ("armed_item_global_id", "Armed Item Global ID"),
];

/// Read a trailer header field as a string. `tail_size` is readable too; it
/// is just not editable through `TRAILER_FIELDS`.
pub fn get_trailer_field(map: &MapSectionData, name: &str) -> Option<String> {
    let t = &map.extra_objects_trailer;
    Some(match name {
        "tail_size" => t.tail_size.to_string(),
        "give_offer_active" => t.give_offer_active.to_string(),
        "pending_target_object_id" => t.pending_target_object_id.to_string(),
        "armed_item_global_id" => t.armed_item_global_id.to_string(),
        _ => return None,
    })
}

/// Parse `value` and assign it to the named trailer header field.
pub fn set_trailer_field(map: &mut MapSectionData, name: &str, value: &str) -> Result<(), String> {
    let t = &mut map.extra_objects_trailer;
    macro_rules! num {
        ($f:ident, $t:ty, $label:expr) => {{
            t.$f = value.parse::<$t>().map_err(|_| {
                format!(
                    "{} expects a {} value, got \"{value}\"",
                    $label,
                    stringify!($t)
                )
            })?;
        }};
    }
    match name {
        "tail_size" => num!(tail_size, u32, "Block Size"),
        "give_offer_active" => {
            num!(give_offer_active, u8, "Give-Item Offer Active")
        }
        "pending_target_object_id" => {
            num!(pending_target_object_id, u16, "Pending Target Object ID")
        }
        "armed_item_global_id" => num!(armed_item_global_id, u16, "Armed Item Global ID"),
        _ => return Err(format!("unknown trailer field \"{name}\"")),
    }
    Ok(())
}

/// Parse a `map:` / `map_trailer:` history field back.
pub fn parse_history_field(field: &str) -> Option<MapHistoryField> {
    if let Some(rest) = field.strip_prefix("map_trailer:") {
        let (map, name) = rest.split_once(':')?;
        return Some(MapHistoryField::Trailer(
            map.parse().ok()?,
            name.to_string(),
        ));
    }
    let rest = field.strip_prefix("map:")?;
    let (map, rest) = rest.split_once(':')?;
    let (kind, rest) = rest.split_once(':')?;
    let (idx, field) = rest.split_once(':')?;
    let kind = match kind {
        "Monsters" => MapsTableKind::Monsters,
        "Npcs" => MapsTableKind::Npcs,
        "ExtraObjects" => MapsTableKind::ExtraObjects,
        "Weapon" => MapsTableKind::Weapon,
        "Heal" => MapsTableKind::Heal,
        "Edit" => MapsTableKind::Edit,
        "Misc" => MapsTableKind::Misc,
        "Event" => MapsTableKind::Event,
        "PendingPlacements" => MapsTableKind::PendingPlacements,
        _ => return None,
    };
    Some(MapHistoryField::Table(
        map.parse().ok()?,
        kind,
        idx.parse().ok()?,
        field.to_string(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn map_with_edit_item() -> MapSectionData {
        let mut map = MapSectionData::default();
        map.draw_items_edit.push(DrawItemEditItem {
            name: "Gem".into(),
            base_price: 100,
            edit_item_id: 5,
            defense: 3,
            map_coordinate_x: 7,
            map_coordinate_y: 8,
            ..Default::default()
        });
        map.monsters.push(MonsterRecord {
            hp_current: 42,
            loot_item1: InventoryItem::from(0x0203i32),
            polymorph_form_record: vec![0xDE, 0xAD],
            ..Default::default()
        });
        map.npcs.push(NpcRecord::default());
        map.extra_objects.push(ExtraObjectRecord::default());
        map.draw_items_weapon.push(DrawItemWeaponItem::default());
        map.draw_items_heal.push(DrawItemHealItem::default());
        map.draw_items_misc.push(DrawItemMiscItem::default());
        map.draw_items_event.push(DrawItemEventItem::default());
        map.extra_objects_trailer
            .records
            .push(ExtraObjectTrailerRecord {
                item_category: 2,
                map_x: -5,
                ..Default::default()
            });
        map
    }

    #[test]
    fn test_get_set_round_trip_all_kinds() {
        let mut map = map_with_edit_item();
        for kind in MapsTableKind::all() {
            let count = row_count(&map, *kind);
            assert!(count >= 1, "{kind:?} fixture must have a record");
            for (name, _) in fields(*kind) {
                let before = get_field(&map, *kind, 0, name).unwrap();
                // numeric/loot fields take "3", strings take text, hex takes "0102"
                let probe = match *name {
                    "name" | "description" | "role_description" | "object_name" => "x".to_string(),
                    n if get_field(&map, *kind, 0, n).unwrap().contains(' ') => "01 02".to_string(),
                    _ => "3".to_string(),
                };
                if set_field(&mut map, *kind, 0, name, &probe).is_ok() {
                    assert_eq!(get_field(&map, *kind, 0, name).unwrap(), probe);
                    set_field(&mut map, *kind, 0, name, &before).unwrap();
                }
            }
            assert!(set_field(&mut map, *kind, count, "x", "1").is_err());
        }
    }

    #[test]
    fn test_specific_field_types() {
        let mut map = map_with_edit_item();
        // i16 field rejects out-of-range, accepts negative.
        assert!(set_field(&mut map, MapsTableKind::Edit, 0, "defense", "40000").is_err());
        set_field(&mut map, MapsTableKind::Edit, 0, "defense", "-7").unwrap();
        assert_eq!(map.draw_items_edit[0].defense, -7);
        // string field
        set_field(&mut map, MapsTableKind::Edit, 0, "name", "Stone").unwrap();
        assert_eq!(map.draw_items_edit[0].name, "Stone");
        // loot wire word
        set_field(&mut map, MapsTableKind::Monsters, 0, "loot_item1", "-1").unwrap();
        assert_eq!(map.monsters[0].loot_item1.raw(), -1);
        // hexvec
        set_field(
            &mut map,
            MapsTableKind::Monsters,
            0,
            "polymorph_form_record",
            "DE AD",
        )
        .unwrap();
        assert_eq!(map.monsters[0].polymorph_form_record, vec![0xDE, 0xAD]);
        assert!(
            set_field(
                &mut map,
                MapsTableKind::Monsters,
                0,
                "polymorph_form_record",
                "XYZ"
            )
            .is_err()
        );
        // hexarr keeps its length
        assert!(
            set_field(
                &mut map,
                MapsTableKind::PendingPlacements,
                0,
                "padding_0x06_0x07",
                "01 02"
            )
            .is_ok()
        );
        assert!(
            set_field(
                &mut map,
                MapsTableKind::PendingPlacements,
                0,
                "padding_0x06_0x07",
                "01 02 03"
            )
            .is_err()
        );
        // i32 signed coordinate
        set_field(&mut map, MapsTableKind::PendingPlacements, 0, "map_x", "-5").unwrap();
        assert_eq!(map.extra_objects_trailer.records[0].map_x, -5);
    }

    #[test]
    fn test_history_field_round_trip() {
        let f = history_field(2, MapsTableKind::Edit, 7, "defense");
        assert_eq!(
            parse_history_field(&f),
            Some(MapHistoryField::Table(
                2,
                MapsTableKind::Edit,
                7,
                "defense".into()
            ))
        );
        assert_eq!(parse_history_field("gold"), None);
        assert_eq!(parse_history_field("map:x:Edit:1:f"), None);
    }

    #[test]
    fn test_trailer_field_round_trip_and_history() {
        let mut map = map_with_edit_item();
        assert_eq!(
            get_trailer_field(&map, "tail_size"),
            Some(map.extra_objects_trailer.tail_size.to_string())
        );
        set_trailer_field(&mut map, "give_offer_active", "1").unwrap();
        assert_eq!(map.extra_objects_trailer.give_offer_active, 1);
        set_trailer_field(&mut map, "pending_target_object_id", "300").unwrap();
        assert_eq!(map.extra_objects_trailer.pending_target_object_id, 300);
        set_trailer_field(&mut map, "armed_item_global_id", "77").unwrap();
        assert_eq!(map.extra_objects_trailer.armed_item_global_id, 77);
        assert_eq!(
            get_trailer_field(&map, "pending_target_object_id"),
            Some("300".into())
        );
        assert!(set_trailer_field(&mut map, "give_offer_active", "300").is_err());
        assert!(set_trailer_field(&mut map, "pending_target_object_id", "70000").is_err());
        assert!(set_trailer_field(&mut map, "nope", "1").is_err());
        assert_eq!(get_trailer_field(&map, "nope"), None);

        let f = trailer_history_field(3, "pending_target_object_id");
        assert_eq!(f, "map_trailer:3:pending_target_object_id");
        assert_eq!(
            parse_history_field(&f),
            Some(MapHistoryField::Trailer(
                3,
                "pending_target_object_id".into()
            ))
        );
        // The `map:` table parser must not swallow `map_trailer:` fields.
        assert_eq!(parse_history_field("map_trailer:x:tail_size"), None);
    }
}
