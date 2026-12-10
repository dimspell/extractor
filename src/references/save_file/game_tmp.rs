use super::codec::{
    CountWidth, check_map_trailer_size, read_counted_records, write_counted_records,
};
use byteorder::{LittleEndian, ReadBytesExt, WriteBytesExt};
use dispel_macros::BinaryRecord;
use serde::{Deserialize, Serialize};
use std::io::{Read, Write};

pub(super) const MONSTER_RECORD_SIZE: usize = 329;
pub(super) const NPC_RECORD_SIZE: usize = 349;
pub(super) const EXTRA_OBJECT_RECORD_SIZE: usize = 200;
pub(super) const EXTRA_OBJECT_TRAILER_RECORD_SIZE: usize = 24;
pub(super) const DRAW_ITEM_WEAPON_SIZE: usize = 296;
pub(super) const DRAW_ITEM_HEAL_SIZE: usize = 264;
pub(super) const DRAW_ITEM_EDIT_SIZE: usize = 280;
pub(super) const DRAW_ITEM_MISC_SIZE: usize = 268;
pub(super) const DRAW_ITEM_EVENT_SIZE: usize = 252;
pub(super) const EXTRA_OBJECT_TRAILER_FIXED_SIZE: usize = 17;

/// Data for one map section in a save file.
///
/// Each visited map records its monsters, NPCs, extra objects (chests, doors,
/// triggers), and items lying on the ground in five type-specific categories.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MapSectionData {
    /// Map index/ID referenced in AllMap.ini
    pub map_id: u32,
    /// Monsters present on this map
    pub monsters: Vec<MonsterRecord>,
    /// NPCs present on this map
    pub npcs: Vec<NpcRecord>,
    /// Extra objects (chests, triggers, etc.)
    pub extra_objects: Vec<ExtraObjectRecord>,
    /// Opaque data after extra objects and before ground items.
    pub extra_objects_trailer: MapExtraObjectsTrailer,
    /// Ground items — Weapon type (count × 296 bytes each)
    pub draw_items_weapon: Vec<DrawItemWeaponItem>,
    /// Ground items — Heal type (count × 264 bytes each)
    pub draw_items_heal: Vec<DrawItemHealItem>,
    /// Ground items — Edit type (count × 280 bytes each)
    pub draw_items_edit: Vec<DrawItemEditItem>,
    /// Ground items — Misc type (count × 268 bytes each)
    pub draw_items_misc: Vec<DrawItemMiscItem>,
    /// Ground items — Event type (count × 252 bytes each)
    pub draw_items_event: Vec<DrawItemEventItem>,
}

pub(super) fn read_maps<R: Read>(
    reader: &mut R,
    map_count: u32,
) -> std::io::Result<Vec<MapSectionData>> {
    // Do not reserve from the untrusted count: a truncated stream should fail
    // on its first missing record instead of requesting a huge allocation.
    let mut maps = Vec::new();

    for index in 0..map_count {
        let map_id = reader.read_u32::<LittleEndian>()?;
        let monsters = read_counted_records(
            reader,
            CountWidth::U32,
            MONSTER_RECORD_SIZE,
            MonsterRecord::parse,
        )?;
        let npcs =
            read_counted_records(reader, CountWidth::U32, NPC_RECORD_SIZE, NpcRecord::parse)?;

        let _separator = reader.read_u32::<LittleEndian>()?;
        let extra_objects = read_counted_records(
            reader,
            CountWidth::U32,
            EXTRA_OBJECT_RECORD_SIZE,
            ExtraObjectRecord::parse,
        )?;

        let tail_size = reader.read_u32::<LittleEndian>()?;
        let records = read_counted_records(
            reader,
            CountWidth::U16,
            EXTRA_OBJECT_TRAILER_RECORD_SIZE,
            ExtraObjectTrailerRecord::parse,
        )?;
        let extra_objects_trailer = MapExtraObjectsTrailer {
            tail_size,
            records,
            give_offer_active: reader.read_u8()?,
            pending_target_object_id: reader.read_u16::<LittleEndian>()?,
            armed_item_global_id: reader.read_u16::<LittleEndian>()?,
        };

        let draw_items_weapon = read_counted_records(
            reader,
            CountWidth::U16,
            DRAW_ITEM_WEAPON_SIZE,
            DrawItemWeaponItem::parse,
        )?;
        let draw_items_heal = read_counted_records(
            reader,
            CountWidth::U16,
            DRAW_ITEM_HEAL_SIZE,
            DrawItemHealItem::parse,
        )?;
        let draw_items_edit = read_counted_records(
            reader,
            CountWidth::U16,
            DRAW_ITEM_EDIT_SIZE,
            DrawItemEditItem::parse,
        )?;
        let draw_items_misc = read_counted_records(
            reader,
            CountWidth::U16,
            DRAW_ITEM_MISC_SIZE,
            DrawItemMiscItem::parse,
        )?;
        let draw_items_event = read_counted_records(
            reader,
            CountWidth::U16,
            DRAW_ITEM_EVENT_SIZE,
            DrawItemEventItem::parse,
        )?;

        let section = MapSectionData {
            map_id,
            monsters,
            npcs,
            extra_objects,
            extra_objects_trailer,
            draw_items_weapon,
            draw_items_heal,
            draw_items_edit,
            draw_items_misc,
            draw_items_event,
        };
        check_map_trailer_size(&section)?;

        // The final map's trailing word is the world object count. It belongs
        // to the session header after the blob boundary, so leave it unread.
        if index + 1 < map_count {
            let _separator = reader.read_u32::<LittleEndian>()?;
        }
        maps.push(section);
    }

    Ok(maps)
}

pub(super) fn write_maps<W: Write>(maps: &[MapSectionData], writer: &mut W) -> std::io::Result<()> {
    for (index, map) in maps.iter().enumerate() {
        writer.write_u32::<LittleEndian>(map.map_id)?;
        write_counted_records(
            writer,
            CountWidth::U32,
            &map.monsters,
            "maps",
            "monster count",
            |monster, writer| monster.write(writer),
        )?;
        write_counted_records(
            writer,
            CountWidth::U32,
            &map.npcs,
            "maps",
            "NPC count",
            |npc, writer| npc.write(writer),
        )?;
        writer.write_u32::<LittleEndian>(0)?;
        write_counted_records(
            writer,
            CountWidth::U32,
            &map.extra_objects,
            "maps",
            "extra-object count",
            |extra, writer| extra.write(writer),
        )?;

        writer.write_u32::<LittleEndian>(map.extra_objects_trailer.tail_size)?;
        write_counted_records(
            writer,
            CountWidth::U16,
            &map.extra_objects_trailer.records,
            "maps",
            "extra-object trailer record count",
            |record, writer| record.write(writer),
        )?;
        writer.write_u8(map.extra_objects_trailer.give_offer_active)?;
        writer.write_u16::<LittleEndian>(map.extra_objects_trailer.pending_target_object_id)?;
        writer.write_u16::<LittleEndian>(map.extra_objects_trailer.armed_item_global_id)?;

        write_counted_records(
            writer,
            CountWidth::U16,
            &map.draw_items_weapon,
            "maps",
            "weapon ground-item count",
            |item, writer| item.write(writer),
        )?;
        write_counted_records(
            writer,
            CountWidth::U16,
            &map.draw_items_heal,
            "maps",
            "heal ground-item count",
            |item, writer| item.write(writer),
        )?;
        write_counted_records(
            writer,
            CountWidth::U16,
            &map.draw_items_edit,
            "maps",
            "edit ground-item count",
            |item, writer| item.write(writer),
        )?;
        write_counted_records(
            writer,
            CountWidth::U16,
            &map.draw_items_misc,
            "maps",
            "misc ground-item count",
            |item, writer| item.write(writer),
        )?;
        write_counted_records(
            writer,
            CountWidth::U16,
            &map.draw_items_event,
            "maps",
            "event ground-item count",
            |item, writer| item.write(writer),
        )?;
        if index + 1 < maps.len() {
            writer.write_u32::<LittleEndian>(0)?;
        }
    }
    Ok(())
}

/// Monster record from save file (surface or dungeon)
#[derive(Debug, Clone, Serialize, Deserialize, Default, BinaryRecord)]
pub struct MonsterRecord {
    /// Runtime state. Zero is alive, one appears to be patrolling, and eight is dead.
    pub ai_action_state: u32,
    /// Index of this monster in the map record list.
    pub record_index: u32,
    /// ID of the current sprite frame.
    pub sprite_frame_id: u32,
    /// Monster name in Windows-1250 encoding.
    #[binary_record(string(encoding = "WINDOWS-1250", size = 21))]
    pub name: String,
    /// Zero-based ID of the Monster.db record.
    pub monster_db_id: u32,
    /// Current health points.
    pub hp_current: u16,
    /// Maximum health points.
    pub hp_maximum: u16,
    /// Current mana points.
    pub mp_current: u16,
    /// Maximum mana points.
    pub mp_maximum: u16,
    /// Movement speed.
    pub attack_cooldown_ticks: u8,
    /// Hit rate.
    pub hit_rate: u8,
    /// Dodge rate.
    pub dodge_rate: u8,
    /// Physical offense rate.
    pub offense_rate: u16,
    /// Physical defense rate.
    pub defense_rate: u16,
    /// Magic rate.
    pub magic_rate: u16,
    /// Set for undead monsters.
    pub is_undead: u8,
    /// Set for monsters that have blood.
    pub has_blood: u8,
    /// AI type from Monster.db. MonsterRef can override it for a new monster.
    pub monster_ai_type: u8,
    /// Experience awarded when this monster dies.
    pub experience_on_kill: u16,
    /// Gold awarded when this monster dies.
    pub gold_drop_on_kill: u16,
    /// Chase distance from Monster.db.
    pub distance_range_size: u8,
    /// Detection distance from Monster.db.
    pub detection_sight_size: u8,
    /// Computed aggression flag: zero for AI types 5/6, one otherwise.
    pub aggression_flag: u8,
    pub spell_slot_1: i8,
    pub spell_slot_2: i8,
    pub spell_slot_3: i8,
    pub oversize: u8,
    /// Magic level from Monster.db.
    pub magic_level: u32,
    /// Countdown used while scanning/patrolling.
    pub patrol_countdown: u8,
    /// Behaviour flag; one skips an AI action.
    pub behavior_flag: u8,
    /// Current AI state (`0xff` means not spawned).
    pub ai_state: u8,
    /// Current AI sub-state (`0xfc` is a runtime marker).
    pub ai_sub_state: u8,
    /// Current movement direction.
    pub movement_direction: u8,
    /// Target tile X coordinate.
    pub target_position_x: u32,
    /// Target tile Y coordinate.
    pub target_position_y: u32,
    /// Remaining ticks for the active status effect.
    pub status_effect_ticks_remaining: u32,
    /// Active status-effect type. Known values: `0`=none, `1`, `2`, `3`, `4`, `7`, `12`.
    pub status_effect_type: u32,
    /// Gate for the saved polymorph form.
    pub polymorph_transition_gate: u8,
    /// Runtime entity index of the current combat target.
    pub combat_target_entity_index: u32,
    /// Event ID that runs when this monster dies.
    pub event_id_on_kill: u32,
    /// Status-effect parameter. `-1` means no parameter; type 3 stores a monster ID here.
    pub status_effect_parameter: i32,
    /// Current tile X coordinate.
    pub current_position_x: u16,
    /// Current tile Y coordinate.
    pub current_position_y: u16,
    /// Spawn tile X coordinate.
    pub spawn_position_x: u16,
    /// Spawn tile Y coordinate.
    pub spawn_position_y: u16,
    /// Target tile X coordinate of the current path.
    pub path_target_x: u16,
    /// Target tile Y coordinate of the current path.
    pub path_target_y: u16,
    /// Sprite mirroring flag: 0=normal, 1=mirrored.
    pub render_direction_flag: u8,
    /// Screen-space X offset while moving between cells.
    pub cell_offset_x: u8,
    /// Screen-space Y offset while moving between cells.
    pub cell_offset_y: u8,
    /// This entity's own id.
    pub own_entity_id: u16,
    /// Marker byte; `0xff` in stored records.
    pub marker_byte: u8,
    /// Current frame within the active movement animation.
    pub movement_animation_frame: u8,
    /// Set when the monster is dead or removed.
    pub dead_or_removed_flag: u8,
    /// One-shot sprite-render override: 0=normal rendering, 1=use the override path once.
    pub sprite_render_override_pending: u8,
    /// Number of sprite frames in one directional movement sequence.
    pub movement_animation_frame_count: u32,
    /// Countdown used by status-effect type 1 before its periodic animation repeats.
    pub periodic_status_animation_timer: u32,
    /// Current frame of the active status-effect animation.
    pub status_effect_animation_frame: u32,
    /// Status-effect animation state: 0=inactive, 1=playing.
    pub status_effect_animation_active: u8,
    /// Remaining ticks for the active status-effect animation.
    pub status_effect_animation_ticks_remaining: u32,
    /// Ground-effect animation state: 0=inactive, 1=playing.
    pub ground_effect_animation_active: u8,
    /// Current frame of the ground-effect animation.
    pub ground_effect_animation_frame: u32,
    /// Selected spell id; `-1` means none.
    pub selected_spell_id: i32,
    /// Number of entries in the movement path buffer.
    pub path_buffer_length: u32,
    /// Current entry in the movement path buffer.
    pub path_buffer_index: u32,
    /// First item that this monster can drop.
    #[binary_record(inventory_item(wire_type = "i32"))]
    pub loot_item1: crate::references::enums::InventoryItem,
    /// Second item that this monster can drop.
    #[binary_record(inventory_item(wire_type = "i32"))]
    pub loot_item2: crate::references::enums::InventoryItem,
    /// Third item that this monster can drop.
    #[binary_record(inventory_item(wire_type = "i32"))]
    pub loot_item3: crate::references::enums::InventoryItem,
    /// MonsterRef `force_ai_update`. The save format stores it before `drop_all_loot`.
    pub force_ai_update: u32,
    /// MonsterRef `drop_all_loot`. The save format stores it after `force_ai_update`.
    pub drop_all_loot: u32,
    /// Respawn countdown in ticks; starts at 12,000.
    pub respawn_timer: u32,
    /// Sprite frame saved before a temporary animation replaces it.
    pub saved_sprite_frame_id: u32,
    /// Render direction saved before a temporary animation replaces it.
    pub saved_render_direction: u32,
    /// Special attack ID from Monster.db (attack-rider status type:
    /// 1 = poison, 2 = paralysis; 0 = rider off).
    pub special_attack: u32,
    /// Rider trigger chance in percent (roll: `rand() % 100 <= value`).
    pub special_attack_chance: u32,
    /// Status duration in fixed 55 ms scheduler ticks.
    pub special_attack_duration: u32,
    /// Remaining ticks for the special-attack visual effect (the journalled
    /// rider countdown on the victim).
    pub special_attack_effect_ticks_remaining: u32,
    /// Current frame of the special-attack visual effect.
    pub special_attack_effect_frame: u32,
    /// Boldness value from Monster.db.
    pub boldness: u32,
    /// Attack speed from Monster.db.
    pub attack_speed: u32,
    /// One for guard monsters.
    pub guard_flag: u8,
    /// Guard visual state: 0=inactive, 1=playing.
    pub guard_effect_active: u8,
    /// Current frame of the guard visual effect.
    pub guard_effect_frame: u32,
    /// Blood-hit visual state: 0=inactive, 1=playing.
    pub blood_effect_active: u8,
    /// Current frame of the blood-hit visual effect.
    pub blood_effect_frame: u32,
    /// Direction index used by the blood-hit visual effect (`0..=7`).
    pub blood_effect_direction: u32,
    /// Timed overlay state: 0=inactive, 1=active.
    pub timed_overlay_active: u8,
    /// Remaining ticks for the timed overlay.
    pub timed_overlay_ticks_remaining: u32,
    /// Throttle countdown before the next flee check.
    pub flee_throttle: u32,
    /// Backup of `detection_sight_size`.
    pub sight_backup: u8,
    /// Backup of `patrol_countdown`.
    pub patrol_countdown_backup: u8,
    /// Hides the monster from the active list when set.
    pub hidden_or_delisted_flag: u8,
    /// X coordinate of the one eight-byte path waypoint node.
    pub path_waypoint_x: u32,
    /// Y coordinate of the same path waypoint node. These two words form one
    /// node, not two separate positions.
    pub path_waypoint_y: u32,
    /// A 72-byte polymorph form record follows when this is non-zero.
    pub polymorph_form_present: u8,
    /// Polymorph form record; empty in stored saves.
    #[binary_record(size = 72)]
    pub polymorph_form_record: Vec<u8>,
}

/// NPC record from save file (349 bytes)
#[derive(Debug, Clone, Serialize, Deserialize, Default, BinaryRecord)]
pub struct NpcRecord {
    /// NPC name in Windows-1250 encoding.
    #[binary_record(string(encoding = "WINDOWS-1250", size = 64))]
    pub name: String,
    /// NPC role or description in Windows-1250 encoding.
    #[binary_record(string(encoding = "WINDOWS-1250", size = 64))]
    pub role_description: String,
    /// Movement state: 0=idle, 1=following a path, 8=removed from normal movement.
    pub movement_state: u32,
    pub tile_data_entry: u32,
    pub path_progress: u32,
    pub current_position_x: u16,
    pub current_position_y: u16,
    pub last_position_x: u16,
    pub last_position_y: u16,
    pub target_position_x: u16,
    pub target_position_y: u16,
    pub path_destination_x: u16,
    pub path_destination_y: u16,
    /// Runtime render parameter.
    pub render_direction_flag: u8,
    pub cell_offset_x: u8,
    pub cell_offset_y: u8,
    /// Persistent NPC index plus 500.
    pub map_npc_index_plus_500: u16,
    /// Active path-step direction: 0=(0,+32), 1=(-32,+16), 2=(-64,0),
    /// 3=(-32,-16), 4=(0,-32), 5=(+32,-16), 6=(+64,0), 7=(+32,+16),
    /// and 255=no active path-step animation. Coordinates are screen-space offsets.
    pub path_step_direction: u8,
    /// Current animation frame within the active path step. Resets to 0 when the step ends.
    pub path_step_animation_frame: u8,
    pub path_handle: u32,
    pub path_step_counter: u32,
    /// NPC ID from the NpcRef record.
    pub npc_ini_id: u8,
    pub patrol_waypoint_count: u8,
    pub current_patrol_waypoint_index: u8,
    /// Whether the NPC currently occupies and renders in the world: 0=inactive, 1=active.
    pub world_active: u8,
    /// NPC lifetime: 0=map-defined, 1=created dynamically for the current runtime.
    pub transient_spawn: u8,
    /// Persistent removal state: 0=normal, 1=removed from the map.
    pub removed_from_world: u8,
    /// NPC source: 0=regular map NPC, 1=event-created NPC.
    pub event_npc_origin: u8,
    pub current_waypoint_index: u8,
    /// Player-interaction latch: 0=not interacting, 1=interaction already started.
    pub player_interaction_latched: u8,
    pub wait_tick_counter: u32,
    /// Alignment padding word; zero by default.
    pub padding_0x90: u32,
    /// Large-footprint flag: zero means single-tile occupancy, one means a 3×3 footprint.
    pub footprint_flag: u32,
    /// Party-member slot from NpcRef.
    pub npc_ref_party_member_slot: u8,
    /// Event ID that controls NPC visibility.
    pub npc_ref_show_on_event_id: u32,
    /// NpcRef movement mode: static, waypoint, or random-in-rectangle.
    pub npc_ref_movement_mode: u8,
    pub waypoint1_filled: u32,
    pub waypoint1_x: u32,
    pub waypoint1_y: u32,
    pub waypoint1_wait_time: u32,
    pub waypoint1_facing_direction: u32,
    /// Animation category the NPC switches to on waypoint arrival: the value
    /// becomes the entity state word, which indexes the sprite's animation
    /// categories (`0` = idle, `1` = walking). Zero in stored saves.
    pub waypoint1_animation_category: u32,
    pub waypoint2_filled: u32,
    pub waypoint2_x: u32,
    pub waypoint2_y: u32,
    pub waypoint2_wait_time: u32,
    pub waypoint2_facing_direction: u32,
    /// Animation category the NPC switches to on waypoint arrival: the value
    /// becomes the entity state word, which indexes the sprite's animation
    /// categories (`0` = idle, `1` = walking). Zero in stored saves.
    pub waypoint2_animation_category: u32,
    pub waypoint3_filled: u32,
    pub waypoint3_x: u32,
    pub waypoint3_y: u32,
    pub waypoint3_wait_time: u32,
    pub waypoint3_facing_direction: u32,
    /// Animation category the NPC switches to on waypoint arrival: the value
    /// becomes the entity state word, which indexes the sprite's animation
    /// categories (`0` = idle, `1` = walking). Zero in stored saves.
    pub waypoint3_animation_category: u32,
    pub waypoint4_filled: u32,
    pub waypoint4_x: u32,
    pub waypoint4_y: u32,
    pub waypoint4_wait_time: u32,
    pub waypoint4_facing_direction: u32,
    /// Animation category the NPC switches to on waypoint arrival: the value
    /// becomes the entity state word, which indexes the sprite's animation
    /// categories (`0` = idle, `1` = walking). Zero in stored saves.
    pub waypoint4_animation_category: u32,
    /// Activation rectangle, first X coordinate.
    pub activation_rect_x1: u32,
    /// Activation rectangle, first Y coordinate.
    pub activation_rect_y1: u32,
    /// Activation rectangle, second X coordinate.
    pub activation_rect_x2: u32,
    /// Activation rectangle, second Y coordinate.
    pub activation_rect_y2: u32,
    /// NpcRef interaction mode.
    pub npc_ref_interaction_mode: u8,
    /// Packed NpcRef interaction result (`item | parameter << 16`).
    pub npc_ref_interaction_result: u32,
    /// NpcRef interaction range offset plus one.
    pub npc_ref_interaction_range: u8,
    pub npc_ref_dialog_id: u32,
    pub dialogue_face_sprite_id: u8,
    /// Zero is normal movement. One moves to the target.
    pub move_mode: u32,
    /// Arrival action: 0=normal arrival, 1=start the configured dialogue on arrival.
    pub start_dialogue_on_arrival: u32,
    pub runtime_target_position_x: u32,
    pub runtime_target_position_y: u32,
    /// Dialogue ID used when `start_dialogue_on_arrival` is 1.
    pub arrival_dialogue_id: u32,
    pub freeze_flag: u32,
    pub freeze_counter: u32,
}

/// Extra object record (200-byte data per record)
#[derive(Debug, Clone, Serialize, Deserialize, Default, BinaryRecord)]
pub struct ExtraObjectRecord {
    /// Active render-state slot (0–2), selected from the object type and
    /// activation state; indexes the object's render-state table.
    pub render_state_slot: u32,
    /// Render variant selected from [`Self::render_state_slot`].
    ///
    /// This is the table value that chooses the sprite/renderer variant saved
    /// for the active render-state slot.
    pub render_variant_index: u32,
    /// Current frame index in the object's sprite animation.
    pub current_sprite_frame: u32,
    /// Maps to `ExtraRef.map_object_id`.
    pub map_object_id: u16,
    /// Extra.ini ID - Extra.ini stores the canonical `id` field; every named
    /// extra in the save maps to exactly one Extra.ini record via this value
    /// (e.g. extra_definition_id=1 -> chest1.spr, 2 -> door.spr)
    pub extra_definition_id: u8,
    #[binary_record(string(encoding = "WINDOWS-1250", size = 32))]
    pub object_name: String,
    pub object_type: u8,
    /// Tile coordinate X — structural parallel to `ExtraRef.map_x`.
    pub map_x: u32,
    /// Tile coordinate Y — structural parallel to `ExtraRef.map_y`.
    pub map_y: u32,
    /// Structural parallel to `ExtraRef.direction`.
    pub direction: u8,
    // Always 205, 205, 205
    pub direction_padding: [u8; 3],
    /// `ExtraRef.interaction_state`; the object's mutable activation state.
    pub interaction_state: u32,
    /// Key/requirement configuration from `ExtraRef.requires_key`.
    pub requires_key: u32,
    /// Required item, stored as one packed inventory-item word (see
    /// `ExtraRef.required_item` and [`crate::references::enums::InventoryItem`]).
    pub required_item: u32,
    /// Second required item, stored as one packed inventory-item word.
    pub required_item2: u32,
    pub requirement_range_2_start: u32,
    pub requirement_range_2_end: u32,
    pub requirement_range_3_start: u32,
    pub requirement_range_3_end: u32,
    pub gold_amount: u32,
    /// Loot item, stored as one packed inventory-item word (see
    /// `ExtraRef.loot_item`).
    pub loot_item: u32,
    pub loot_item_count: u32,
    pub additional_loot_1: u32,
    pub additional_loot_1_count: u32,
    pub additional_loot_2: u32,
    /// Quantity of the third loot item. See `ExtraRef`.
    pub additional_loot_2_count: u32,
    /// Loot delivery mode. See `ExtraRef`.
    pub loot_delivery_mode: u32,
    /// Trap arming flag (record `+0x70`). See `ExtraRef`.
    pub is_trapped: u32,
    /// Trap spell id (record `+0x74`). See `ExtraRef`.
    pub trap_spell_id: u32,
    /// Padding word at record `+0x78`. Zero in all records; preserve verbatim.
    pub padding_0x78: u32,
    /// Padding word at record `+0x7C`. Zero in all records; preserve verbatim.
    pub padding_0x7c: u32,
    /// Remaining interaction uses (record `+0x80`). See `ExtraRef`.
    pub use_counter: u32,
    pub interaction_event_id: u32,
    pub interaction_message_id: u32,
    pub footprint_width: u32,
    pub footprint_height: u32,
    pub footprint_orientation: u8,
    /// `ExtraRef.interaction_range`.
    pub interaction_range: u8,
    pub interaction_range_padding: [u8; 2],
    pub is_quest_element: u32,
    pub post_activation_tile_flag: u32,
    pub post_activation_footprint_mode: u32,
    pub reset_to_base_sprite_frame: u32,
    pub alternate_render_mode: u32,
    /// Wave.ini open-SFX index (record `+0xAC`). See `ExtraRef`.
    pub wave_index: u32,
    /// Active-object overlay: 0=disabled, non-zero=enabled.
    pub active_overlay_enabled: u32,
    /// Map-grid/update participation: 0=inactive, non-zero=active.
    pub map_object_active: u32,
    /// Pending interaction latch, cleared after the interaction runs.
    /// Values: 0=no request, 1=activation requested.
    pub interaction_pending: u32,
}

/// A pending ground-item drop (24 bytes, `0x18`).
///
/// Written when an item is dropped. It is removed once `landing_draw_count`
/// reaches `landing_draw_limit` (the fourth draw visit by default), when the
/// drop is committed into the tile word.
#[derive(Debug, Clone, Serialize, Deserialize, Default, BinaryRecord)]
pub struct ExtraObjectTrailerRecord {
    /// Ground-item category: 1 weapon, 2 heal, 3 edit, 4 misc/gold, 5 event.
    pub item_category: u8,
    /// Padding byte at offset `0x01`.
    pub padding_0x01: u8,
    /// Global cross-category item id: category base (`0x000`/`0x100`/
    /// `0x200`/`0x300`/`0x400`) plus the per-category definition id.
    pub global_item_id: u16,
    /// Draw visits already spent on the landing (bobbing) animation; starts
    /// at 0.
    pub landing_draw_count: u8,
    /// Draw-visit limit of the landing animation; 3 by default. The commit
    /// into the tile happens on the visit where count reaches the limit.
    pub landing_draw_limit: u8,
    /// Padding bytes at offsets `0x06`-`0x07`.
    pub padding_0x06_0x07: [u8; 2],
    /// Index of the placed definition copy in the per-category ground-item
    /// instance table; identifies the entry that carries the tile x/y.
    pub category_table_index: u32,
    /// Id of the owning player.
    pub owner_player_id: u16,
    /// Padding bytes at offsets `0x0e`-`0x0f`.
    pub padding_0x0e_0x0f: [u8; 2],
    /// Drop position X (map tile coordinate).
    pub map_x: i32,
    /// Drop position Y (map tile coordinate).
    pub map_y: i32,
}

/// The per-map ground-item journal block ("extra-objects trailer").
///
/// On disk this is a byte-length-framed block: `tail_size` (u32) is the exact
/// byte length of everything that follows — the pending-drop array, the
/// give-item offer triple and the five ground-item section tables.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MapExtraObjectsTrailer {
    /// Byte size of the whole block after this field: u16 pending count +
    /// records + 3 offer words + the five u16-counted item sections.
    /// Validated against the actual payload on save.
    pub tail_size: u32,
    /// Pending mid-flight ground-item drops (u16 count + `0x18`-byte records).
    pub records: Vec<ExtraObjectTrailerRecord>,
    /// Give-item offer active flag: set when a scripted drop targets an extra
    /// object, cleared once the interaction runs.
    pub give_offer_active: u8,
    /// Pending target extra-object id, stored as the object id plus 700.
    pub pending_target_object_id: u16,
    /// Armed or used item global id, matched against keyhole ranges.
    pub armed_item_global_id: u16,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, BinaryRecord)]
pub struct DrawItemMiscItem {
    #[binary_record(string(encoding = "WINDOWS-1250", size = 30))]
    pub name: String, // 30
    #[binary_record(string(encoding = "WINDOWS-1250", size = 202))]
    pub description: String, // 232
    pub base_price: u32,       // 236
    pub rune_mark_x: u32,      // 240
    pub rune_mark_y: u32,      // 244
    pub rune_mark_map_id: u32, // 248
    pub unassigned_word: u32,  // 252
    pub misc_item_id: u32,     // 256
    pub map_coordinate_x: u32, // 260 coord-X
    pub map_coordinate_y: u32, // 264 coord-Y
    /// One-based encoded object ID used by the map's ground-item grid.
    pub ground_item_object_id: u16,
    /// Preserved bytes following the ground-item object ID.
    pub ground_item_object_id_padding: [u8; 2],
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, BinaryRecord)]
pub struct DrawItemEventItem {
    #[binary_record(string(encoding = "WINDOWS-1250", size = 30))]
    pub name: String, // 30
    #[binary_record(string(encoding = "WINDOWS-1250", size = 202))]
    pub description: String, // 232
    pub base_price: u32,       // 236
    pub event_item_id: u32,    // 240
    pub map_coordinate_x: u32, // 244
    pub map_coordinate_y: u32, // 248
    /// One-based encoded object ID used by the map's ground-item grid.
    pub ground_item_object_id: u16,
    /// Preserved bytes following the ground-item object ID.
    pub ground_item_object_id_padding: [u8; 2],
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, BinaryRecord)]
pub struct DrawItemEditItem {
    // 280
    #[binary_record(string(encoding = "WINDOWS-1250", size = 30))]
    pub name: String, // 30
    #[binary_record(string(encoding = "WINDOWS-1250", size = 202))]
    pub description: String, // 232
    pub base_price: u32,        // 236
    pub edit_item_id: u32,      // 240
    pub health_points: i16,     // 242
    pub mana_points: i16,       // 244
    pub strength: i16,          // 246
    pub agility: i16,           // 248
    pub wisdom: i16,            // 250
    pub constitution: i16,      // 252
    pub to_dodge: i16,          // 254
    pub to_hit: i16,            // 256
    pub offense: i16,           // 258
    pub defense: i16,           // 260
    pub magical_power: i16,     // 262
    pub modification_cost: i16, // 264
    /// Padding byte at offset `0x108`; zero by default.
    pub reserved_0x108: u8, // 265
    pub modifies_item: u8,      // 266
    pub additional_effect: i16, // 268
    pub map_coordinate_x: u32,  // 272
    pub map_coordinate_y: u32,  // 276
    /// One-based encoded object ID used by the map's ground-item grid.
    pub ground_item_object_id: u16,
    /// Preserved bytes following the ground-item object ID.
    pub ground_item_object_id_padding: [u8; 2],
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, BinaryRecord)]
pub struct DrawItemHealItem {
    // 264
    #[binary_record(string(encoding = "WINDOWS-1250", size = 30))]
    pub name: String,
    #[binary_record(string(encoding = "WINDOWS-1250", size = 202))]
    pub description: String, // 232
    pub base_price: u32,         // 236
    pub heal_item_id: u32,       // 240
    pub health_points: i16,      // 242
    pub mana_points: i16,        // 244
    pub restore_full_health: u8, // 245
    pub restore_full_mana: u8,   // 246
    pub poison_heal: u8,         // 247
    pub cures_paralysis: u8,     // 248
    pub polimorph_heal: u8,      // 249
    /// Padding byte at offset `0xf9` of the item definition.
    pub reserved_0xf9: u8, // 252
    /// Stock instance count from the item definition's `0xfa` word; zero by default.
    pub stock_instance_count: u16,
    pub map_coordinate_x: u32, // 256
    pub map_coordinate_y: u32, // 260
    /// One-based encoded object ID used by the map's ground-item grid.
    pub ground_item_object_id: u16,
    /// Preserved bytes following the ground-item object ID.
    pub ground_item_object_id_padding: [u8; 2],
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, BinaryRecord)]
pub struct DrawItemWeaponItem {
    // 296
    #[binary_record(string(encoding = "WINDOWS-1250", size = 30))]
    pub name: String,
    #[binary_record(string(encoding = "WINDOWS-1250", size = 202))]
    pub description: String, // 232
    pub base_price: u32,          // 236
    pub weapon_item_id: u32,      // 240
    pub health_points: i16,       // 242
    pub mana_points: i16,         // 244
    pub strength: i16,            // 246
    pub agility: i16,             // 248
    pub wisdom: i16,              // 250
    pub constitution: i16,        // 252
    pub to_dodge: i16,            // 254
    pub to_hit: i16,              // 256
    pub attack: i16,              // 258
    pub defense: i16,             // 260
    pub magical_strength: i16,    // 262
    pub modification_budget: i16, // 264
    /// Proc carried by the weapon, stored as the 32-bit word at offset `266`;
    /// the proc id is its low byte. See [`crate::references::enums::WeaponProc`].
    pub weapon_proc: i32, // 266
    /// Strength requirement, stored as the 32-bit word at offset `270`.
    pub req_strength: i32, // 270
    /// Agility requirement, 32-bit word at offset `274`.
    pub req_agility: i32, // 274
    /// Wisdom requirement, 32-bit word at offset `278`.
    pub req_wisdom: i32, // 278
    /// Constitution requirement, 32-bit word at offset `282`.
    pub req_constitution: i32, // 282
    pub map_coordinate_x: u32,    // 286
    pub map_coordinate_y: u32,    // 290
    /// One-based encoded object ID used by the map's ground-item grid.
    pub ground_item_object_id: u16,
    /// Preserved bytes following the ground-item object ID.
    pub ground_item_object_id_padding: [u8; 2],
}
