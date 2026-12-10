use super::character::{
    CHARACTER_DATA_SIZE, CharacterData, LEARNED_SPELL_COUNT, LearnedSpells, SPRITE_PATH_COUNT,
    SPRITE_PATH_SIZE, read_sprite_paths, write_sprite_paths,
};
use super::events::{
    DismissedCompanionProgression, EVENT_RECORD_SIZE, PostEventsData, read_events,
};
use super::game_tmp::{
    DRAW_ITEM_EDIT_SIZE, DRAW_ITEM_EVENT_SIZE, DRAW_ITEM_HEAL_SIZE, DRAW_ITEM_MISC_SIZE,
    DRAW_ITEM_WEAPON_SIZE, EXTRA_OBJECT_TRAILER_FIXED_SIZE, EXTRA_OBJECT_TRAILER_RECORD_SIZE,
    read_maps, write_maps,
};
use super::inventory::{INVENTORY_SLOTS_SIZE, InventoryData, InventoryHealItem, InventorySlots};
use super::journal::{JOURNAL_ENTRY_SIZE, JOURNAL_HEADER_SIZE, JournalData};
use super::map_viewport::{MAP_VIEWPORT_STATE_SIZE, MapViewportState, PostMapsData};
use super::party_members::PartyMemberBinaryRecord;
use super::{
    EventRecord, JournalEntry, JournalHeader, MapSectionData, MonsterRecord, PartyMember, SaveFile,
};
use crate::references::extractor::Extractor;
use std::io::{Cursor, Write};

#[test]
fn test_validate_serialized_accepts_synthetic_save_round_trip() {
    let save = synthetic_save();
    let mut bytes = Vec::new();
    save.write_to(&mut bytes).unwrap();

    let reparsed = SaveFile::validate_serialized(&bytes)
        .expect("a freshly serialized synthetic save must validate");
    assert_eq!(reparsed.character.gold, save.character.gold);
    assert_eq!(
        reparsed.inventory.heal_items.len(),
        save.inventory.heal_items.len()
    );
}

#[test]
fn test_validate_serialized_rejects_truncated_bytes() {
    let save = synthetic_save();
    let mut bytes = Vec::new();
    save.write_to(&mut bytes).unwrap();
    let truncated = &bytes[..bytes.len() - 7];

    let err = SaveFile::validate_serialized(truncated)
        .expect_err("truncated serialized bytes must be rejected");
    assert_eq!(err.kind(), std::io::ErrorKind::UnexpectedEof);
}

#[test]
fn test_validate_serialized_accepts_length_changing_inventory_edit() {
    let mut save = synthetic_save();
    save.inventory.heal_items.push(InventoryHealItem::default());
    save.inventory.heal_items[0].health_points += 1;

    let mut bytes = Vec::new();
    save.write_to(&mut bytes).unwrap();
    let original_len = synthetic_save_bytes_len();
    assert_ne!(
        bytes.len(),
        original_len,
        "adding an item record must change the serialized length"
    );

    let reparsed = SaveFile::validate_serialized(&bytes)
        .expect("a length-changing inventory edit must still validate");
    assert_eq!(
        reparsed.inventory.heal_items.len(),
        save.inventory.heal_items.len()
    );
}

fn synthetic_save_bytes_len() -> usize {
    let save = synthetic_save();
    let mut bytes = Vec::new();
    save.write_to(&mut bytes).unwrap();
    bytes.len()
}

#[test]
fn test_save_file_round_trips_synthetic_fixture_without_user_files() {
    // Self-contained: no dependency on the git-ignored `fixtures/` directory.
    let save = synthetic_save();
    let mut original = Vec::new();
    save.write_to(&mut original).unwrap();
    let mut map_bytes = Vec::new();
    super::game_tmp::write_maps(&save.maps, &mut map_bytes).unwrap();

    let parsed = SaveFile::parse(&original).unwrap();
    let mut serialized = Vec::new();
    parsed.write_to(&mut serialized).unwrap();

    assert_eq!(serialized, original);
    assert_eq!(parsed.game_tmp_blob_size as usize, 8 + map_bytes.len());
    assert_eq!(parsed.maps.len(), 1);
    assert_eq!(parsed.maps[0].map_id, 7);
    assert_eq!(parsed.maps[0].monsters[0].hp_current, 42);
    assert_eq!(parsed.maps[0].draw_items_weapon[0].weapon_item_id, 11);
    assert_eq!(parsed.inventory.weapon_items[0].weapon_item_id, 31);
    assert_eq!(parsed.party_members[0].name, "hero");
    assert_eq!(parsed.post_events.walk_milestones[0].decal_ttl, 400);
    assert_eq!(parsed.journal.main[0].cached_quest_title, "main quest");
}

#[test]
fn test_noncanonical_blob_lengths_preserve_stored_size_and_padding() {
    let save = synthetic_save();
    let mut canonical = Vec::new();
    save.write_to(&mut canonical).unwrap();
    let boundary = u32::from_le_bytes(canonical[..4].try_into().unwrap()) as usize;

    for padding in [500usize, 4, 532] {
        let mut bytes = canonical.clone();
        let new_boundary = (boundary + padding) as u32;
        bytes[..4].copy_from_slice(&new_boundary.to_le_bytes());
        let filler: Vec<u8> = (0..padding).map(|index| (0x5a + index) as u8).collect();
        bytes.splice(boundary..boundary, filler.iter().copied());

        let parsed = SaveFile::parse(&bytes).unwrap();
        let mut written = Vec::new();
        parsed.write_to(&mut written).unwrap();

        assert_eq!(parsed.game_tmp_blob_size, new_boundary);
        assert_eq!(written, bytes, "padding {padding} changed save bytes");
    }
}

#[test]
fn test_parse_save_file_rejects_blob_length_before_maps() {
    let save = synthetic_save();
    let mut bytes = Vec::new();
    save.write_to(&mut bytes).unwrap();
    bytes[..4].copy_from_slice(&0u32.to_le_bytes());

    let error = SaveFile::parse(&bytes).unwrap_err();

    assert_eq!(error.kind(), std::io::ErrorKind::InvalidData);
    assert!(error.to_string().contains("before the map data"), "{error}");
}

#[test]
fn test_post_journal_bytes_survive_parse_and_write() {
    let save = synthetic_save();
    let mut bytes = Vec::new();
    save.write_to(&mut bytes).unwrap();
    let tail = [0u8, 0x5a, 0xff, 0x10, 0x00, 0xa5, 0x7f, 0x33];
    bytes.extend_from_slice(&tail);

    let parsed = SaveFile::parse(&bytes).unwrap();
    let mut written = Vec::new();
    parsed.write_to(&mut written).unwrap();

    assert_eq!(written, bytes);
}

#[test]
fn test_sprite_path_buffers_keep_bytes_after_first_nul() {
    let mut save = synthetic_save();
    save.sprite_paths[0] = "hero.spr".into();
    let mut bytes = Vec::new();
    save.write_to(&mut bytes).unwrap();
    let boundary = u32::from_le_bytes(bytes[..4].try_into().unwrap()) as usize;
    let sprite_start = boundary + 40 + 4 + MAP_VIEWPORT_STATE_SIZE;
    bytes[sprite_start + 9..sprite_start + 13].copy_from_slice(&[0xde, 0xad, 0xbe, 0xef]);

    let parsed = SaveFile::parse(&bytes).unwrap();
    assert_eq!(parsed.sprite_paths[0], "hero.spr");

    let mut written = Vec::new();
    parsed.write_to(&mut written).unwrap();
    assert_eq!(written, bytes);
}

#[test]
fn test_world_object_count_and_two_records_survive_parse_and_write() {
    let save = synthetic_save();
    let mut bytes = Vec::new();
    save.write_to(&mut bytes).unwrap();
    let boundary = u32::from_le_bytes(bytes[..4].try_into().unwrap()) as usize;
    bytes[boundary..boundary + 4].copy_from_slice(&2u32.to_le_bytes());
    let records = [
        0x11u8, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88, 0x99, 0xaa, 0xbb, 0xcc, 0xdd, 0xee, 0xff,
        0x01,
    ];
    bytes.splice(boundary + 4..boundary + 4, records.iter().copied());

    let parsed = SaveFile::parse(&bytes).unwrap();
    let mut written = Vec::new();
    parsed.write_to(&mut written).unwrap();

    assert_eq!(written, bytes);
}

#[test]
fn test_save_file_counts_match_serialized_records_across_sections() {
    let save = synthetic_save();
    let mut bytes = Vec::new();
    save.write_to(&mut bytes).unwrap();
    let parsed = SaveFile::parse(&bytes).unwrap();

    assert_eq!(
        parsed.post_maps.journal_block_count as usize,
        parsed.maps.len()
    );
    assert_eq!(parsed.post_maps.map_ids.len(), parsed.maps.len());
    assert_eq!(
        parsed.party_members_count as usize,
        parsed.party_members.len()
    );
    let map = &parsed.maps[0];
    assert_eq!(map.extra_objects_trailer.records.len(), 1);
    assert_eq!(map.draw_items_weapon.len(), 1);
    assert_eq!(map.draw_items_heal.len(), 1);
    assert_eq!(map.draw_items_edit.len(), 1);
    assert_eq!(map.draw_items_misc.len(), 1);
    assert_eq!(map.draw_items_event.len(), 1);
    assert_eq!(parsed.inventory.event_items.len(), 1);
    assert_eq!(parsed.inventory.misc_items.len(), 1);
    assert_eq!(parsed.inventory.edit_items.len(), 1);
    assert_eq!(parsed.inventory.weapon_items.len(), 1);
    assert_eq!(parsed.inventory.heal_items.len(), 1);
    assert_eq!(parsed.post_events.walk_completions.len(), 1);
}

#[test]
fn test_parse_save_file_rejects_truncated_input_at_sampled_offsets() {
    let save = synthetic_save();
    let mut bytes = Vec::new();
    save.write_to(&mut bytes).unwrap();

    // Truncating before the final journal byte must be reported as a
    // section-scoped EOF error, never as a successful partial model. The file
    // is ~640 KB, so sample boundaries rather than every single length.
    let mut lengths: Vec<usize> = (0..8).collect();
    let step = bytes.len() / 64;
    lengths.extend((8..bytes.len()).step_by(step));
    for length in lengths {
        let error = match SaveFile::parse(&bytes[..length]) {
            Ok(_) => panic!("truncated input of {length} bytes parsed successfully"),
            Err(error) => error,
        };
        assert_eq!(
            error.kind(),
            std::io::ErrorKind::UnexpectedEof,
            "length {length}: {error}"
        );
        assert!(
            error.to_string().starts_with("failed to read "),
            "length {length}: {error}"
        );
        assert!(error.to_string().contains("byte offset "), "{error}");
    }
}

#[test]
fn test_parse_save_file_accepts_cross_section_count_mismatch() {
    let save = synthetic_save();
    let mut bytes = Vec::new();
    save.write_to(&mut bytes).unwrap();
    // Header map count at byte 4; post-maps repeats its own count later.
    bytes[4..8].copy_from_slice(&0u32.to_le_bytes());

    let parsed = SaveFile::parse(&bytes).unwrap();
    assert_eq!(parsed.maps.len(), 0);
    assert_eq!(parsed.post_maps.journal_block_count, 1);
    assert_eq!(parsed.post_maps.map_ids, vec![7]);

    let mut written = Vec::new();
    parsed.write_to(&mut written).unwrap();
    assert_eq!(written, bytes);
}

#[test]
fn test_parse_and_write_share_the_same_preflight_validation() {
    let invalid = invalid_save(|save| save.party_members_count = 1);
    let read_error = super::codec::validate(&invalid, "read").unwrap_err();
    let write_error = super::codec::validate(&invalid, "write").unwrap_err();

    assert_eq!(read_error.kind(), std::io::ErrorKind::InvalidInput);
    assert_eq!(write_error.kind(), std::io::ErrorKind::InvalidInput);
    assert!(
        read_error
            .to_string()
            .contains("failed to read party members")
    );
    assert!(
        write_error
            .to_string()
            .contains("failed to write party members")
    );
}

#[test]
fn test_parse_save_file_reports_section_and_offset() {
    let error = SaveFile::parse(&0u32.to_le_bytes()).unwrap_err();

    assert_eq!(error.kind(), std::io::ErrorKind::UnexpectedEof);
    assert!(error.to_string().contains("map count"));
    assert!(error.to_string().contains("byte offset 4"));
}

#[test]
fn test_event_record_fields_match_the_284_byte_runtime_layout() {
    let mut data = vec![0u8; EVENT_RECORD_SIZE];
    data[0..4].copy_from_slice(&42u32.to_le_bytes());
    data[4..8].copy_from_slice(&17u32.to_le_bytes());
    data[8..12].copy_from_slice(&7u32.to_le_bytes());
    data[12..21].copy_from_slice(b"quest.scr");
    data[272..276].copy_from_slice(&5u32.to_le_bytes());
    data[276..280].copy_from_slice(&3u32.to_le_bytes());
    data[280..284].copy_from_slice(&1u32.to_le_bytes());

    let event = EventRecord::parse(&data).unwrap();

    assert_eq!(event.event_id, 42);
    assert_eq!(event.required_event_id, 17);
    assert_eq!(event.event_type, 7);
    assert_eq!(event.script_filename, "quest.scr");
    assert_eq!(event.quest_threshold, 5);
    assert_eq!(event.quest_progress, 3);
    assert_eq!(event.quest_satisfied, 1);

    let mut serialized = Vec::new();
    event.write(&mut serialized).unwrap();
    assert_eq!(serialized, data);
}

#[test]
fn test_renamed_event_fields_preserve_bytes() {
    let mut data = vec![0u8; EVENT_RECORD_SIZE];
    data[0..4].copy_from_slice(&7u32.to_le_bytes());
    data[4..8].copy_from_slice(&9u32.to_le_bytes());
    data[8..12].copy_from_slice(&6u32.to_le_bytes());
    data[12..20].copy_from_slice(b"invented");
    data[272..276].copy_from_slice(&5u32.to_le_bytes());
    data[276..280].copy_from_slice(&3u32.to_le_bytes());
    data[280..284].copy_from_slice(&1u32.to_le_bytes());

    let renamed: EventRecord = serde_json::from_value(serde_json::json!({
        "event_id": 7,
        "required_event_id": 9,
        "event_type": 6,
        "script_filename": "invented",
        "quest_threshold": 5,
        "quest_progress": 3,
        "quest_satisfied": 1,
    }))
    .unwrap();

    let mut output = Vec::new();
    renamed.write(&mut output).unwrap();
    assert_eq!(output, data);
}

#[test]
fn test_renamed_journal_fields_preserve_bytes() {
    let mut data = vec![0u8; super::journal::JOURNAL_ENTRY_SIZE];
    data[0] = 4;
    data[1..12].copy_from_slice(b"invented\0\0\0");
    data[33] = 42;
    data[34] = 7;
    data[35] = 9;
    data[36] = 1;

    let renamed: super::JournalEntry = serde_json::from_value(serde_json::json!({
        "entry_index": 4,
        "cached_quest_title": "invented",
        "quest_id": 42,
        "successor_slot_1": 7,
        "successor_slot_2": 9,
        "is_completed": 1,
    }))
    .unwrap();

    let mut output = Vec::new();
    renamed.write(&mut output).unwrap();
    assert_eq!(output, data);
}

#[test]
fn test_renamed_post_maps_fields_preserve_bytes() {
    let mut data = vec![0u8; 48];
    data[0..4].copy_from_slice(&0u32.to_le_bytes());
    data[4..8].copy_from_slice(&1.5f32.to_le_bytes());
    data[8..12].copy_from_slice(&11u32.to_le_bytes());
    data[12..16].copy_from_slice(&12u32.to_le_bytes());
    data[16..20].copy_from_slice(&13u32.to_le_bytes());
    data[20..24].copy_from_slice(&329u32.to_le_bytes());
    data[24..28].copy_from_slice(&349u32.to_le_bytes());
    data[28..32].copy_from_slice(&0u32.to_le_bytes());
    data[32..36].copy_from_slice(&200u32.to_le_bytes());
    data[36..40].copy_from_slice(&2u32.to_le_bytes());
    data[40..44].copy_from_slice(&7u32.to_le_bytes());
    data[44..48].copy_from_slice(&9u32.to_le_bytes());

    let renamed: PostMapsData = serde_json::from_value(serde_json::json!({
        "world_object_count": 0,
        "world_object_bytes": [],
        "game_version": 1.5,
        "current_allmap_id": 11,
        "entrance_row_index": 12,
        "avatar_layer_index": 13,
        "monster_record_stride": 329,
        "npc_record_stride": 349,
        "spell_state_stride": 0,
        "extra_record_stride": 200,
        "journal_block_count": 2,
        "map_ids": [7, 9],
    }))
    .unwrap();

    let mut output = Vec::new();
    renamed.write_to(&mut output).unwrap();
    assert_eq!(output, data);
}

#[test]
fn test_journal_header_fields_match_the_42_byte_layout() {
    let data: Vec<u8> = (0..JOURNAL_HEADER_SIZE as u8).collect();

    let header = JournalHeader::parse(&data).unwrap();

    assert_eq!(header.is_world_map_open, 0);
    assert_eq!(header.selected_map_layer, 1);
    assert_eq!(header.map_marker_discovery.layer_0, data[2..12]);
    assert_eq!(header.map_marker_discovery.layer_1, data[12..22]);
    assert_eq!(header.map_marker_discovery.layer_2, data[22..29]);
    assert_eq!(
        header.map_marker_discovery.unused_layer_2_slots,
        data[29..32]
    );
    assert_eq!(header.active_section, 32);
    assert_eq!(header.section_first_visible_entries, [33, 34, 35]);
    assert_eq!(header.section_selected_entries, [36, 37, 38]);
    assert_eq!(header.section_entry_counts, [39, 40, 41]);

    let mut serialized = Vec::new();
    header.write(&mut serialized).unwrap();
    assert_eq!(serialized, data);
}

#[test]
fn test_journal_entry_uses_a_32_byte_title_buffer() {
    let mut data = vec![0u8; JOURNAL_ENTRY_SIZE];
    data[0] = 9;
    data[1..31].copy_from_slice(b"123456789012345678901234567890");
    data[33..37].copy_from_slice(&[42, 43, 44, 1]);

    let entry = JournalEntry::parse(&data).unwrap();

    assert_eq!(entry.entry_index, 9);
    assert_eq!(entry.cached_quest_title, "123456789012345678901234567890");
    assert_eq!(entry.quest_id, 42);
    assert_eq!(entry.successor_slot_1, 43);
    assert_eq!(entry.successor_slot_2, 44);
    assert_eq!(entry.is_completed, 1);

    let mut serialized = Vec::new();
    entry.write(&mut serialized).unwrap();
    assert_eq!(serialized, data);
}

#[test]
fn test_read_sprite_paths_reads_four_fixed_windows_1250_strings() {
    let mut data = vec![0u8; SPRITE_PATH_COUNT * SPRITE_PATH_SIZE];
    data[..8].copy_from_slice(b"one.spr\0");
    data[SPRITE_PATH_SIZE..SPRITE_PATH_SIZE + 8].copy_from_slice(b"two.spr\0");

    let (paths, raw) = read_sprite_paths(&mut Cursor::new(data)).unwrap();

    assert_eq!(paths, ["one.spr", "two.spr", "", ""]);
    assert_eq!(raw.len(), SPRITE_PATH_COUNT);
}

#[test]
fn test_read_maps_accepts_empty_map_section() {
    let mut data = Vec::new();
    data.extend_from_slice(&7u32.to_le_bytes());
    data.extend_from_slice(&0u32.to_le_bytes());
    data.extend_from_slice(&0u32.to_le_bytes());
    data.extend_from_slice(&0u32.to_le_bytes());
    data.extend_from_slice(&0u32.to_le_bytes());
    data.extend_from_slice(&17u32.to_le_bytes());
    data.extend_from_slice(&0u16.to_le_bytes());
    data.push(0);
    data.extend_from_slice(&0u16.to_le_bytes());
    data.extend_from_slice(&0u16.to_le_bytes());
    for _ in 0..5 {
        data.extend_from_slice(&0u16.to_le_bytes());
    }
    data.extend_from_slice(&0u32.to_le_bytes());

    let maps = read_maps(&mut Cursor::new(data), 1).unwrap();

    assert_eq!(maps.len(), 1);
    assert_eq!(maps[0].map_id, 7);
    assert!(maps[0].monsters.is_empty());
    assert!(maps[0].draw_items_weapon.is_empty());
}

#[test]
fn test_write_maps_round_trips_empty_map_section() {
    let map = MapSectionData {
        map_id: 7,
        extra_objects_trailer: super::MapExtraObjectsTrailer {
            tail_size: 17,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut output = Vec::new();

    write_maps(&[map], &mut output).unwrap();
    let parsed = read_maps(&mut Cursor::new(output), 1).unwrap();

    assert_eq!(parsed.len(), 1);
    assert_eq!(parsed[0].map_id, 7);
}

#[test]
fn test_parse_monster_record_rejects_truncated_input() {
    let error = MonsterRecord::parse(&[0; 328]).unwrap_err();
    assert_eq!(error.kind(), std::io::ErrorKind::InvalidData);
}

#[test]
fn test_monster_record_decodes_runtime_subsystems_at_exact_offsets() {
    let mut bytes = vec![0u8; 329];
    bytes[85..89].copy_from_slice(&30u32.to_le_bytes());
    bytes[89..93].copy_from_slice(&3u32.to_le_bytes());
    bytes[94..98].copy_from_slice(&42u32.to_le_bytes());
    bytes[102..106].copy_from_slice(&7i32.to_le_bytes());
    bytes[118..121].copy_from_slice(&[1, 0x20, 0x10]);
    bytes[124] = 4;
    bytes[126] = 1;
    bytes[127..131].copy_from_slice(&8u32.to_le_bytes());
    bytes[153..157].copy_from_slice(&5u32.to_le_bytes());
    bytes[157..161].copy_from_slice(&2u32.to_le_bytes());
    bytes[205..209].copy_from_slice(&45u32.to_le_bytes());
    bytes[209..213].copy_from_slice(&6u32.to_le_bytes());
    bytes[222] = 1;
    bytes[223..227].copy_from_slice(&3u32.to_le_bytes());
    bytes[227] = 1;
    bytes[228..232].copy_from_slice(&2u32.to_le_bytes());
    bytes[232..236].copy_from_slice(&7u32.to_le_bytes());

    let parsed = MonsterRecord::parse(&bytes).unwrap();

    assert_eq!(parsed.status_effect_ticks_remaining, 30);
    assert_eq!(parsed.status_effect_type, 3);
    assert_eq!(parsed.combat_target_entity_index, 42);
    assert_eq!(parsed.status_effect_parameter, 7);
    assert_eq!(parsed.render_direction_flag, 1);
    assert_eq!(parsed.cell_offset_x, 0x20);
    assert_eq!(parsed.cell_offset_y, 0x10);
    assert_eq!(parsed.movement_animation_frame, 4);
    assert_eq!(parsed.sprite_render_override_pending, 1);
    assert_eq!(parsed.movement_animation_frame_count, 8);
    assert_eq!(parsed.path_buffer_length, 5);
    assert_eq!(parsed.path_buffer_index, 2);
    assert_eq!(parsed.special_attack_effect_ticks_remaining, 45);
    assert_eq!(parsed.special_attack_effect_frame, 6);
    assert_eq!(parsed.guard_effect_active, 1);
    assert_eq!(parsed.guard_effect_frame, 3);
    assert_eq!(parsed.blood_effect_active, 1);
    assert_eq!(parsed.blood_effect_frame, 2);
    assert_eq!(parsed.blood_effect_direction, 7);
    let mut output = Vec::new();
    parsed.write(&mut output).unwrap();
    assert_eq!(output, bytes);
}

#[test]
fn test_monster_renamed_fields_keep_bytes() {
    let mut record = MonsterRecord::parse(&[0u8; super::game_tmp::MONSTER_RECORD_SIZE]).unwrap();
    record.ai_action_state = 7;
    record.polymorph_transition_gate = 1;
    record.path_target_x = 11;
    record.path_target_y = 12;
    record.polymorph_form_present = 1;
    record.path_waypoint_x = 13;
    record.path_waypoint_y = 14;
    record.flee_throttle = 9;

    let mut encoded = Vec::new();
    record.write(&mut encoded).unwrap();
    assert_eq!(encoded.len(), super::game_tmp::MONSTER_RECORD_SIZE);

    let parsed = MonsterRecord::parse(&encoded).unwrap();
    assert_eq!(parsed.ai_action_state, 7);
    assert_eq!(parsed.polymorph_transition_gate, 1);
    assert_eq!(parsed.path_target_y, 12);
    assert_eq!(parsed.polymorph_form_present, 1);
    assert_eq!(parsed.path_waypoint_x, 13);
    assert_eq!(parsed.path_waypoint_y, 14);
    assert_eq!(parsed.flee_throttle, 9);
    assert_eq!(parsed.polymorph_form_record.len(), 72);

    let mut again = Vec::new();
    parsed.write(&mut again).unwrap();
    assert_eq!(again, encoded);
}

#[test]
fn test_ground_item_records_decode_trailing_object_id_and_padding() {
    macro_rules! assert_trailing_id {
        ($record:ty, $size:expr) => {{
            let mut bytes = vec![0u8; $size];
            bytes[$size - 4..].copy_from_slice(&[0x34, 0x12, 0xaa, 0xbb]);

            let parsed = <$record>::parse(&bytes).unwrap();

            assert_eq!(parsed.ground_item_object_id, 0x1234);
            assert_eq!(parsed.ground_item_object_id_padding, [0xaa, 0xbb]);
            let mut output = Vec::new();
            parsed.write(&mut output).unwrap();
            assert_eq!(output, bytes);
        }};
    }

    assert_trailing_id!(super::DrawItemWeaponItem, 296);
    assert_trailing_id!(super::DrawItemHealItem, 264);
    assert_trailing_id!(super::DrawItemEditItem, 280);
    assert_trailing_id!(super::DrawItemMiscItem, 268);
    assert_trailing_id!(super::DrawItemEventItem, 252);
}

#[test]
fn test_npc_record_decodes_path_step_animation_state_at_exact_offsets() {
    let mut bytes = vec![0u8; 349];
    bytes[161] = 7;
    bytes[162] = 3;
    bytes[174..180].copy_from_slice(&[1, 1, 1, 1, 2, 1]);
    bytes[184..188].copy_from_slice(&0x1122_3344u32.to_le_bytes());
    bytes[188..192].copy_from_slice(&0x5566_7788u32.to_le_bytes());
    bytes[325..329].copy_from_slice(&1u32.to_le_bytes());
    bytes[337..341].copy_from_slice(&4321u32.to_le_bytes());

    let parsed = super::NpcRecord::parse(&bytes).unwrap();

    assert_eq!(parsed.path_step_direction, 7);
    assert_eq!(parsed.path_step_animation_frame, 3);
    assert_eq!(parsed.world_active, 1);
    assert_eq!(parsed.transient_spawn, 1);
    assert_eq!(parsed.removed_from_world, 1);
    assert_eq!(parsed.event_npc_origin, 1);
    assert_eq!(parsed.current_waypoint_index, 2);
    assert_eq!(parsed.player_interaction_latched, 1);
    assert_eq!(parsed.padding_0x90, 0x1122_3344);
    assert_eq!(parsed.footprint_flag, 0x5566_7788);
    assert_eq!(parsed.start_dialogue_on_arrival, 1);
    assert_eq!(parsed.arrival_dialogue_id, 4321);
    let mut output = Vec::new();
    parsed.write(&mut output).unwrap();
    assert_eq!(output, bytes);
}

#[test]
fn test_extra_object_decodes_runtime_tail_at_exact_offsets() {
    let mut bytes = vec![0u8; 200];
    bytes[184..188].copy_from_slice(&0x6164u32.to_le_bytes());
    bytes[188..192].copy_from_slice(&1u32.to_le_bytes());
    bytes[192..196].copy_from_slice(&1u32.to_le_bytes());
    bytes[196..200].copy_from_slice(&1u32.to_le_bytes());

    let parsed = super::ExtraObjectRecord::parse(&bytes).unwrap();

    assert_eq!(parsed.wave_index, 0x6164);
    assert_eq!(parsed.active_overlay_enabled, 1);
    assert_eq!(parsed.map_object_active, 1);
    assert_eq!(parsed.interaction_pending, 1);
    let mut output = Vec::new();
    parsed.write(&mut output).unwrap();
    assert_eq!(output, bytes);
}

#[test]
fn test_character_data_renamed_fields_keep_bytes() {
    let mut data = CharacterData::parse(&[0u8; CHARACTER_DATA_SIZE]).unwrap();
    data.karma = -36;
    data.swords_experience = 4321;
    data.axes_experience = 3210;
    data.archery_experience = 2109;
    data.polearm_experience = 1908;
    data.magic_experience = 1807;
    data.holy_magic_experience = 1706;
    data.dark_magic_experience = 1605;
    data.swords_proficiency_seed = 9;
    data.axes_proficiency_seed = 8;
    data.bows_proficiency_seed = 7;
    data.polearms_proficiency_seed = 6;
    data.wizardry_proficiency_seed = 5;

    let mut encoded = Vec::new();
    data.write(&mut encoded).unwrap();
    assert_eq!(encoded.len(), CHARACTER_DATA_SIZE);

    let parsed = CharacterData::parse(&encoded).unwrap();
    assert_eq!(parsed.karma, -36);
    assert_eq!(parsed.swords_experience, 4321);
    assert_eq!(parsed.swords_proficiency_seed, 9);
    assert_eq!(parsed.wizardry_proficiency_seed, 5);
    let mut again = Vec::new();
    parsed.write(&mut again).unwrap();
    assert_eq!(again, encoded);
}

#[test]
fn test_legacy_unsigned_karma_deserializes_as_signed() {
    let mut value = serde_json::to_value(CharacterData::default()).unwrap();
    value["karma"] = serde_json::json!(65500);

    let parsed: CharacterData = serde_json::from_value(value).unwrap();

    assert_eq!(parsed.karma, -36);
}

#[test]
fn test_character_state_renamed_fields_keep_bytes() {
    let mut data =
        super::character::CharacterState::read_from(&mut Cursor::new(vec![0u8; 96])).unwrap();
    data.animation_mode = 3;
    data.entity_action_state = 4;
    data.animation_step_index = 5;
    data.animation_step_limit = 6;
    data.click_target_x = 7;
    data.click_target_y = 8;
    data.store_ui_input_gate = 1;
    data.spell_targeting_latch = 2;
    data.warp_armed = 3;
    data.warp_execute = 4;
    data.status_form_sprite_id = 9;
    data.destination_map_id = 10;
    data.scripted_move_halt_at_arrival = 1;
    data.scripted_move_mode = 2;
    data.title_tier = 3;
    data.self_target_latch = 1;
    data.ceremony_lock = 4;
    data.freeze_latch = 5;
    data.inventory_instance_id_next = 11;
    data.screen_anchor_x = 12;
    data.screen_anchor_y = 13;
    data.title_attack_bonus = 14;
    data.title_defense_bonus = 15;
    data.title_accuracy_bonus = 16;
    data.title_dodge_bonus = 17;
    data.title_magic_bonus = 18;

    let mut encoded = Vec::new();
    data.write_to(&mut encoded).unwrap();
    let parsed = super::character::CharacterState::read_from(&mut Cursor::new(&encoded)).unwrap();
    assert_eq!(parsed.animation_mode, 3);
    assert_eq!(parsed.title_magic_bonus, 18);
    assert_eq!(parsed.screen_anchor_y, 13);
    let mut again = Vec::new();
    parsed.write_to(&mut again).unwrap();
    assert_eq!(again, encoded);
}

#[test]
fn test_character_state_huge_waypoint_count_errors_instead_of_preallocating() {
    // waypoint_count sits at offset 18 (5 u16 serials + 3 u32 words). A
    // truncated save claiming u32::MAX waypoints must fail on the first
    // missing record, not allocate count * 8 bytes up front.
    let mut data = vec![0u8; 22];
    data[18..22].copy_from_slice(&u32::MAX.to_le_bytes());
    let err = super::character::CharacterState::read_from(&mut Cursor::new(data))
        .expect_err("truncated waypoint data must be an error, not a huge allocation");
    assert_eq!(err.kind(), std::io::ErrorKind::UnexpectedEof);
}

#[test]
fn test_character_state_waypoints_round_trip_byte_exact() {
    // 96-byte fixed layout plus two 8-byte waypoint records.
    let mut data = vec![0u8; 96 + 2 * 8];
    data[18..22].copy_from_slice(&2u32.to_le_bytes());
    data[22..38].copy_from_slice(&[0x11u8; 16]);

    let parsed = super::character::CharacterState::read_from(&mut Cursor::new(&data)).unwrap();
    assert_eq!(parsed.waypoint_count, 2);
    assert_eq!(parsed.waypoint_data, vec![0x11u8; 16]);

    let mut encoded = Vec::new();
    parsed.write_to(&mut encoded).unwrap();
    assert_eq!(encoded, data);
}

#[test]
fn test_character_identity_renamed_fields_keep_bytes() {
    let mut data = super::character::CharacterIdentity::parse(&[0u8; 35]).unwrap();
    data.base_class_id = 2;
    data.rank_title = "invented rank".into();

    let mut encoded = Vec::new();
    data.write(&mut encoded).unwrap();
    let parsed = super::character::CharacterIdentity::parse(&encoded).unwrap();
    assert_eq!(parsed.base_class_id, 2);
    assert_eq!(parsed.rank_title, "invented rank");
    let mut again = Vec::new();
    parsed.write(&mut again).unwrap();
    assert_eq!(again, encoded);
}

#[test]
fn test_read_character_data_rejects_truncated_input() {
    let error =
        CharacterData::read_from(&mut Cursor::new(vec![0; CHARACTER_DATA_SIZE - 1])).unwrap_err();

    assert_eq!(error.kind(), std::io::ErrorKind::UnexpectedEof);
}

#[test]
fn test_read_learned_spells_preserves_all_flags() {
    let flags: Vec<u8> = (0..LEARNED_SPELL_COUNT as u8).collect();

    let spells = LearnedSpells::read_from(&mut Cursor::new(&flags)).unwrap();

    assert_eq!(spells.spells, flags);
}

#[test]
fn test_write_sprite_paths_round_trips_fixed_width_strings() {
    let paths = vec![
        "one.spr".into(),
        "two.spr".into(),
        String::new(),
        String::new(),
    ];
    let mut output = Vec::new();

    let raw = vec![vec![0u8; SPRITE_PATH_SIZE]; paths.len()];
    write_sprite_paths(&paths, &raw, &mut output).unwrap();
    let (parsed, _) = read_sprite_paths(&mut Cursor::new(output)).unwrap();

    assert_eq!(parsed, paths);
}

#[test]
fn test_read_inventory_accepts_zero_items_in_each_category() {
    let inventory = InventoryData::read_from(&mut Cursor::new([0u8; 10])).unwrap();

    assert!(inventory.event_items.is_empty());
    assert!(inventory.misc_items.is_empty());
    assert!(inventory.edit_items.is_empty());
    assert!(inventory.weapon_items.is_empty());
    assert!(inventory.heal_items.is_empty());
}

#[test]
fn test_read_inventory_reads_one_count_prefixed_event_item() {
    let mut data = Vec::new();
    data.extend_from_slice(&1u16.to_le_bytes());
    data.extend_from_slice(&[0u8; 244]);
    for _ in 0..4 {
        data.extend_from_slice(&0u16.to_le_bytes());
    }

    let inventory = InventoryData::read_from(&mut Cursor::new(data)).unwrap();

    assert_eq!(inventory.event_items.len(), 1);
    assert!(inventory.misc_items.is_empty());
}

#[test]
fn test_write_inventory_round_trips_one_count_prefixed_event_item() {
    let inventory = InventoryData {
        event_items: vec![super::InventoryEventItem::default()],
        ..Default::default()
    };
    let mut output = Vec::new();

    inventory.write_to(&mut output).unwrap();
    let parsed = InventoryData::read_from(&mut Cursor::new(output)).unwrap();

    assert_eq!(parsed.event_items.len(), 1);
    assert!(parsed.misc_items.is_empty());
}

#[test]
fn test_read_inventory_slots_rejects_truncated_input() {
    let error =
        InventorySlots::read_from(&mut Cursor::new(vec![0; INVENTORY_SLOTS_SIZE - 1])).unwrap_err();

    assert_eq!(error.kind(), std::io::ErrorKind::UnexpectedEof);
}

#[test]
fn test_read_party_member_rejects_truncated_base_record() {
    let error = PartyMember::read_from(&mut Cursor::new(vec![0; 320])).unwrap_err();

    assert_eq!(error.kind(), std::io::ErrorKind::UnexpectedEof);
}

#[test]
fn test_party_member_snapshot_presence_uses_first_marker_byte() {
    let mut data = vec![0u8; PartyMember::NAME_SIZE + PartyMember::RUNTIME_STATE_SIZE];
    let marker_offset = data.len() - 4;
    data[marker_offset..].copy_from_slice(&0x0000_0100u32.to_le_bytes());
    let mut reader = Cursor::new(data);

    let member = PartyMember::read_from(&mut reader).unwrap();

    assert!(member.combat_snapshot.is_none());
    assert_eq!(reader.position(), 321);
}

#[test]
fn test_party_member_write_rejects_snapshot_presence_mismatch() {
    let mut member = PartyMember::default();
    member.record.combat_snapshot_presence = 1;

    let error = member.write(&mut Vec::new()).unwrap_err();

    assert_eq!(error.kind(), std::io::ErrorKind::InvalidData);
    assert!(error.to_string().contains("presence byte"));
}

#[test]
fn test_party_member_overlapping_snapshot_ranges_keep_exact_offsets() {
    let mut runtime = vec![0u8; PartyMember::RUNTIME_STATE_SIZE];
    for (index, byte) in runtime[..296].iter_mut().enumerate() {
        *byte = index as u8;
    }
    let parsed = PartyMemberBinaryRecord::parse(&runtime).unwrap();

    assert_eq!(parsed.maximum_mana_points_overlap, runtime[4..6]);
    assert_eq!(parsed.class_and_level_overlap, runtime[8..10]);
    assert_eq!(parsed.class_ai_snapshot_overlaps, runtime[12..24]);
    assert_eq!(parsed.agility_attack_snapshot_tails, runtime[42..48]);
    assert_eq!(parsed.magic_spell_snapshot_tails, runtime[51..60]);
    assert_eq!(parsed.party_character_index_snapshot_tail, runtime[61..64]);
    assert_eq!(parsed.current_health_snapshot_tail, runtime[82..84]);
    assert_eq!(parsed.current_mana_snapshot_tail, runtime[86..88]);
    assert_eq!(parsed.selected_map_object_snapshot_tail, runtime[118..120]);
    assert_eq!(parsed.rejoin_level_up_snapshot_overlaps, runtime[215..220]);
    assert_eq!(parsed.current_position_snapshot_overlap, runtime[252..256]);
    assert_eq!(parsed.previous_position_snapshot_overlap, runtime[260..264]);
    assert_eq!(
        parsed.sprite_horizontal_flip_snapshot_tail,
        runtime[265..268]
    );

    let mut output = Vec::new();
    parsed.write(&mut output).unwrap();
    assert_eq!(output, runtime);
}

#[test]
fn test_read_events_rejects_truncated_record() {
    let error = read_events(&mut Cursor::new(vec![0; EVENT_RECORD_SIZE - 1])).unwrap_err();

    assert_eq!(error.kind(), std::io::ErrorKind::UnexpectedEof);
}

#[test]
fn test_read_post_events_accepts_empty_record_collection() {
    // Layout: shake_active (4) + shake_frames_remaining (4) + collA count (4) + collB count (4)
    // + 8 party-member flags (32) + status block (24).
    let mut data = Vec::new();
    data.extend_from_slice(&1u32.to_le_bytes());
    data.extend_from_slice(&2u32.to_le_bytes());
    data.extend_from_slice(&0u32.to_le_bytes()); // walk milestones count
    data.extend_from_slice(&0u32.to_le_bytes()); // walk completions count
    data.extend_from_slice(&[3u8; 32]); // party-member flags
    data.extend_from_slice(&[4u8; 24]); // status block

    let post_events = PostEventsData::read_from(&mut Cursor::new(data)).unwrap();

    assert_eq!(post_events.shake_active, 1);
    assert_eq!(post_events.shake_frames_remaining, 2);
    assert!(post_events.walk_milestones.is_empty());
    assert!(post_events.walk_completions.is_empty());
    assert_eq!(
        post_events.recruitable_companion_world_presence,
        [0x03030303; 8]
    );
    assert_eq!(
        post_events.dismissed_companion_progression,
        [DismissedCompanionProgression {
            released: 4,
            companion_level: 4,
            player_level: 4,
        }; 8]
    );
}

#[test]
fn test_write_post_events_round_trips_empty_record_collection() {
    let post_events = PostEventsData {
        shake_active: 1,
        shake_frames_remaining: 2,
        walk_milestones: Vec::new(),
        walk_completions: Vec::new(),
        recruitable_companion_world_presence: [3; 8],
        dismissed_companion_progression: [DismissedCompanionProgression {
            released: 4,
            companion_level: 5,
            player_level: 6,
        }; 8],
    };
    let mut output = Vec::new();

    post_events.write_to(&mut output).unwrap();
    let parsed = PostEventsData::read_from(&mut Cursor::new(output)).unwrap();

    assert_eq!(parsed.shake_active, post_events.shake_active);
    assert_eq!(
        parsed.shake_frames_remaining,
        post_events.shake_frames_remaining
    );
    assert_eq!(parsed.walk_milestones, post_events.walk_milestones);
    assert_eq!(parsed.walk_completions, post_events.walk_completions);
    assert_eq!(
        parsed.recruitable_companion_world_presence,
        post_events.recruitable_companion_world_presence
    );
    assert_eq!(
        parsed.dismissed_companion_progression,
        post_events.dismissed_companion_progression
    );
}

#[test]
fn test_read_journal_rejects_truncated_main_section() {
    let error = JournalData::read_from(&mut Cursor::new(vec![0; JOURNAL_HEADER_SIZE])).unwrap_err();

    assert_eq!(error.kind(), std::io::ErrorKind::UnexpectedEof);
}

#[test]
fn test_read_map_viewport_rejects_truncated_input() {
    let error = MapViewportState::read_from(&mut Cursor::new(vec![0; MAP_VIEWPORT_STATE_SIZE - 1]))
        .unwrap_err();

    assert_eq!(error.kind(), std::io::ErrorKind::UnexpectedEof);
}

#[test]
fn test_map_viewport_named_fields_preserve_the_binary_layout() {
    let mut bytes = vec![0u8; MAP_VIEWPORT_STATE_SIZE];
    for (index, chunk) in bytes.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        chunk.copy_from_slice(&(index as u32).to_le_bytes());
    }
    bytes[10_128..10_132].copy_from_slice(&(-1i32).to_le_bytes());

    let viewport = MapViewportState::read_from(&mut Cursor::new(&bytes)).unwrap();

    assert_eq!(viewport.viewport_clip_rect.left, 0);
    assert_eq!(viewport.viewport_clip_rect.bottom, 3);
    assert_eq!(viewport.map_projection_rect.left, 4);
    assert_eq!(viewport.camera_boundary_tiles[0].map_x, 8);
    assert_eq!(viewport.camera_boundary_tiles[7].map_tile_index, 31);
    assert_eq!(viewport.cells[0].screen_x, 32);
    assert_eq!(viewport.scroll_direction, -1);
    assert_eq!(viewport.smooth_scroll_offset_x, 2533);
    assert_eq!(viewport.scroll_animation_frame_count, 2536);

    let mut encoded = Vec::new();
    viewport.write_to(&mut encoded).unwrap();
    assert_eq!(encoded, bytes);
    assert_eq!(viewport.raw_bytes(), bytes);
}

#[test]
fn test_read_post_maps_accepts_mismatched_duplicate_count() {
    let mut data = vec![0u8; 36];
    data.extend_from_slice(&2u32.to_le_bytes());
    data.extend_from_slice(&7u32.to_le_bytes());
    data.extend_from_slice(&9u32.to_le_bytes());

    let parsed = PostMapsData::read_from(&mut Cursor::new(data), 1).unwrap();

    assert_eq!(parsed.journal_block_count, 2);
    assert_eq!(parsed.map_ids, vec![7, 9]);
}

#[test]
fn test_post_maps_huge_journal_count_errors_instead_of_preallocating() {
    // journal_block_count sits right after the 36-byte fixed header. A
    // truncated save claiming u32::MAX map ids must fail on the first
    // missing id, not allocate count * 4 bytes up front.
    let mut data = vec![0u8; 36];
    data.extend_from_slice(&u32::MAX.to_le_bytes());
    let err = PostMapsData::read_from(&mut Cursor::new(data), 1)
        .expect_err("truncated journal map ids must be an error, not a huge allocation");
    assert_eq!(err.kind(), std::io::ErrorKind::UnexpectedEof);
}

#[test]
fn test_write_post_maps_round_trips_header_and_map_ids() {
    let post_maps = PostMapsData {
        game_version: 1.45,
        journal_block_count: 2,
        map_ids: vec![7, 9],
        ..Default::default()
    };
    let mut output = Vec::new();

    post_maps.write_to(&mut output).unwrap();
    let parsed = PostMapsData::read_from(&mut Cursor::new(output), 2).unwrap();

    assert_eq!(parsed.game_version, post_maps.game_version);
    assert_eq!(parsed.map_ids, post_maps.map_ids);
}

#[test]
fn test_layout_constants_keep_verified_trailer_record_size() {
    assert_eq!(EXTRA_OBJECT_TRAILER_RECORD_SIZE, 24);
}

#[test]
fn test_write_save_file_invalid_model_emits_no_bytes() {
    let mut output = Vec::new();

    let error = SaveFile::default().write_to(&mut output).unwrap_err();

    assert_eq!(error.kind(), std::io::ErrorKind::InvalidInput);
    assert!(error.to_string().contains("sprite paths"));
    assert!(output.is_empty());
}

#[test]
fn test_write_save_file_and_extractor_emit_identical_bytes() {
    let save = valid_save();
    let mut direct = Vec::new();
    let mut through_trait = Vec::new();

    save.write_to(&mut direct).unwrap();
    SaveFile::to_writer(&[save], &mut through_trait).unwrap();

    assert_eq!(direct, through_trait);
}

#[test]
fn test_write_save_file_validates_fixed_collection_lengths_before_output() {
    let cases = [
        (
            "sprite paths",
            invalid_save(|save| {
                save.sprite_paths.pop();
            }),
        ),
        (
            "map viewport",
            invalid_save(|save| {
                save.map_viewport_state.cells.pop();
            }),
        ),
        (
            "learned spells",
            invalid_save(|save| {
                save.learned_spells.spells.pop();
            }),
        ),
        (
            "events",
            invalid_save(|save| {
                save.events.pop();
            }),
        ),
        (
            "journal",
            invalid_save(|save| {
                save.journal.main.pop();
            }),
        ),
    ];

    for (section, save) in cases {
        assert_preflight_rejection(save, section);
    }
}

#[test]
fn test_write_save_file_validates_fixed_collection_counts_before_output() {
    let cases = [
        (
            "party members",
            invalid_save(|save| save.party_members_count = 1),
        ),
        (
            "maps",
            invalid_save(|save| save.maps.push(MapSectionData::default())),
        ),
    ];

    for (section, save) in cases {
        assert_preflight_rejection(save, section);
    }
}

#[test]
fn test_write_save_file_accepts_mismatched_visited_counts() {
    let mut save = synthetic_save();
    save.post_maps.journal_block_count = 0;
    save.post_maps.map_ids.clear();
    let mut bytes = Vec::new();

    save.write_to(&mut bytes).unwrap();
    let parsed = SaveFile::parse(&bytes).unwrap();

    assert_eq!(parsed.post_maps.journal_block_count, 0);
    assert_eq!(parsed.maps.len(), 1);
    let mut written = Vec::new();
    parsed.write_to(&mut written).unwrap();
    assert_eq!(written, bytes);
}

#[test]
fn test_write_save_file_reports_section_and_output_offset() {
    let save = valid_save();
    let mut writer = FailAfter::new(10);

    let error = save.write_to(&mut writer).unwrap_err();

    assert_eq!(error.kind(), std::io::ErrorKind::Other);
    assert!(error.to_string().contains("post-maps"));
    assert!(error.to_string().contains("byte offset 10"));
}

/// A complete, writer-canonical save built entirely in memory. Every counted
/// section has one record so count prefixes and offsets are exercised.
pub(crate) fn synthetic_save() -> SaveFile {
    let mut save = valid_save();

    // These two structs hold fixed-length vectors; `Default` leaves them empty
    // and would write a short section. Seed them from zero-filled wire data.
    save.map_viewport_state =
        MapViewportState::read_from(&mut Cursor::new(vec![0u8; MAP_VIEWPORT_STATE_SIZE])).unwrap();
    save.inventory_slots =
        InventorySlots::read_from(&mut Cursor::new(vec![0u8; INVENTORY_SLOTS_SIZE])).unwrap();

    let trailer_records = vec![super::ExtraObjectTrailerRecord {
        item_category: 1,
        global_item_id: 5,
        ..Default::default()
    }];
    let draw_items_weapon = vec![super::DrawItemWeaponItem {
        weapon_item_id: 11,
        ..Default::default()
    }];
    let draw_items_heal = vec![super::DrawItemHealItem {
        heal_item_id: 12,
        ..Default::default()
    }];
    let draw_items_edit = vec![super::DrawItemEditItem {
        edit_item_id: 13,
        ..Default::default()
    }];
    // Records with fixed-size Vec<u8> fields must be built through `parse` so
    // their buffers have the wire length (`Default` leaves them empty).
    let draw_items_misc = vec![super::DrawItemMiscItem {
        misc_item_id: 14,
        ..super::DrawItemMiscItem::parse(&[0u8; DRAW_ITEM_MISC_SIZE]).unwrap()
    }];
    let draw_items_event = vec![super::DrawItemEventItem {
        event_item_id: 15,
        ..Default::default()
    }];
    let tail_size = EXTRA_OBJECT_TRAILER_FIXED_SIZE
        + trailer_records.len() * EXTRA_OBJECT_TRAILER_RECORD_SIZE
        + draw_items_weapon.len() * DRAW_ITEM_WEAPON_SIZE
        + draw_items_heal.len() * DRAW_ITEM_HEAL_SIZE
        + draw_items_edit.len() * DRAW_ITEM_EDIT_SIZE
        + draw_items_misc.len() * DRAW_ITEM_MISC_SIZE
        + draw_items_event.len() * DRAW_ITEM_EVENT_SIZE;

    save.maps = vec![MapSectionData {
        map_id: 7,
        monsters: vec![MonsterRecord {
            hp_current: 42,
            ..MonsterRecord::parse(&[0u8; super::game_tmp::MONSTER_RECORD_SIZE]).unwrap()
        }],
        npcs: vec![super::NpcRecord {
            npc_ini_id: 3,
            ..Default::default()
        }],
        extra_objects: vec![super::ExtraObjectRecord {
            map_object_id: 9,
            ..Default::default()
        }],
        extra_objects_trailer: super::MapExtraObjectsTrailer {
            tail_size: tail_size as u32,
            records: trailer_records,
            give_offer_active: 1,
            pending_target_object_id: 2,
            armed_item_global_id: 3,
        },
        draw_items_weapon,
        draw_items_heal,
        draw_items_edit,
        draw_items_misc,
        draw_items_event,
    }];
    save.post_maps.journal_block_count = 1;
    save.post_maps.map_ids = vec![7];
    let mut map_bytes = Vec::new();
    super::game_tmp::write_maps(&save.maps, &mut map_bytes).unwrap();
    save.game_tmp_blob_size = (8 + map_bytes.len()) as u32;

    save.inventory.event_items = vec![super::InventoryEventItem {
        name: "event".into(),
        event_item_id: 21,
        ..Default::default()
    }];
    save.inventory.misc_items = vec![super::InventoryMiscItem {
        name: "misc".into(),
        misc_item_id: 22,
        ..super::InventoryMiscItem::parse(&[0u8; super::inventory::INVENTORY_MISC_ITEM_SIZE])
            .unwrap()
    }];
    save.inventory.edit_items = vec![super::InventoryEditItem {
        name: "edit".into(),
        edit_item_id: 23,
        ..Default::default()
    }];
    save.inventory.weapon_items = vec![super::InventoryWeaponItem {
        name: "weapon".into(),
        weapon_item_id: 31,
        ..Default::default()
    }];
    save.inventory.heal_items = vec![super::InventoryHealItem {
        name: "heal".into(),
        heal_item_id: 24,
        ..Default::default()
    }];

    save.party_members_count = 1;
    save.party_members = vec![PartyMember {
        name: "hero".into(),
        record: PartyMemberBinaryRecord::parse(&vec![0u8; PartyMember::RUNTIME_STATE_SIZE])
            .unwrap(),
        ..Default::default()
    }];
    save.post_events.walk_milestones = vec![super::WalkMilestoneRecord {
        decal_ttl: 400,
        x: 3,
        y: 4,
        ..Default::default()
    }];
    save.post_events.walk_completions = vec![super::WalkCompletionRecord {
        task_tag: 2000,
        ..Default::default()
    }];
    save.journal.main[0].cached_quest_title = "main quest".into();
    save
}

fn valid_save() -> SaveFile {
    SaveFile {
        game_tmp_blob_size: 8,
        sprite_paths: vec![String::new(); 4],
        learned_spells: super::LearnedSpells {
            spells: vec![0; 41],
        },
        events: vec![EventRecord::default(); 2_251],
        post_events: PostEventsData {
            shake_active: 0,
            shake_frames_remaining: 0,
            walk_milestones: Vec::new(),
            walk_completions: Vec::new(),
            recruitable_companion_world_presence: [0; 8],
            dismissed_companion_progression: [DismissedCompanionProgression::default(); 8],
        },
        journal: JournalData {
            main: vec![JournalEntry::default(); 100],
            side: vec![JournalEntry::default(); 100],
            trade: vec![JournalEntry::default(); 100],
            ..Default::default()
        },
        ..Default::default()
    }
}

fn invalid_save(change: impl FnOnce(&mut SaveFile)) -> SaveFile {
    let mut save = valid_save();
    change(&mut save);
    save
}

fn assert_preflight_rejection(save: SaveFile, section: &str) {
    let mut output = Vec::new();
    let error = save.write_to(&mut output).unwrap_err();
    assert_eq!(error.kind(), std::io::ErrorKind::InvalidInput);
    assert!(error.to_string().contains(section), "{error}");
    assert!(output.is_empty());
}

struct FailAfter {
    remaining: usize,
}

impl FailAfter {
    fn new(remaining: usize) -> Self {
        Self { remaining }
    }
}

impl Write for FailAfter {
    fn write(&mut self, buffer: &[u8]) -> std::io::Result<usize> {
        if self.remaining == 0 {
            return Err(std::io::Error::other("injected write failure"));
        }
        let written = buffer.len().min(self.remaining);
        self.remaining -= written;
        Ok(written)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}
