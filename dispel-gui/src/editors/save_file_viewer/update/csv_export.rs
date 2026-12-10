use crate::editors::save_file_viewer::message::TableKey;
use crate::editors::save_file_viewer::state::{
    InventoryCategory, JournalSection, MapsTableKind, SaveFileViewerState, SlotTableKind,
};

/// Fixed CSV header keys, one per entry in the matching `default_columns()` list.
/// Display labels can change without changing exported headers.
fn stable_csv_keys(key: TableKey) -> &'static [&'static str] {
    match key {
        TableKey::Inventory(InventoryCategory::Event) => &[
            "name",
            "description",
            "base_price",
            "event_item_id",
            "item_category",
            "inventory_record_index",
        ],
        TableKey::Inventory(InventoryCategory::Misc) => &[
            "name",
            "description",
            "base_price",
            "unassigned_word",
            "misc_item_id",
            "item_category",
            "inventory_record_index",
            "inventory_instance_id",
        ],
        TableKey::Inventory(InventoryCategory::Edit) => &[
            "name",
            "description",
            "base_price",
            "edit_item_id",
            "health_points",
            "mana_points",
            "strength",
            "agility",
            "wisdom",
            "constitution",
            "to_dodge",
            "to_hit",
            "offense",
            "defense",
            "magical_power",
            "modification_cost",
            "reserved_0x108",
            "modifies_item",
            "additional_effect",
            "item_category",
            "inventory_record_index",
        ],
        TableKey::Inventory(InventoryCategory::Weapon) => &[
            "name",
            "description",
            "base_price",
            "weapon_item_id",
            "health_points",
            "mana_points",
            "strength",
            "agility",
            "wisdom",
            "constitution",
            "to_dodge",
            "to_hit",
            "attack",
            "defense",
            "magical_strength",
            "modification_budget",
            "weapon_proc",
            "req_strength",
            "req_agility",
            "req_wisdom",
            "req_constitution",
            "item_category",
            "inventory_instance_id",
        ],
        TableKey::Inventory(InventoryCategory::Heal) => &[
            "name",
            "description",
            "base_price",
            "heal_item_id",
            "health_points",
            "mana_points",
            "restore_full_health",
            "restore_full_mana",
            "poison_heal",
            "cures_paralysis",
            "polimorph_heal",
            "reserved_0xf9",
            "item_category",
            "inventory_record_index",
            "reserved_runtime_bytes",
        ],
        TableKey::Slot(SlotTableKind::Equipment) => &[
            "panel_slot_marker",
            "weapon_catalog_index",
            "weapon_inventory_instance_id",
        ],
        TableKey::Slot(SlotTableKind::BeltPotions) => {
            &["item_category", "item_catalog_index", "icon_x", "icon_y"]
        }
        TableKey::Slot(SlotTableKind::InventoryPlacement) => &[
            "item_category",
            "item_catalog_index",
            "icon_x",
            "icon_y",
            "item_instance_index",
        ],
        TableKey::Spells => &["spell_id", "learned"],
        TableKey::Events => &[
            "event_id",
            "required_event_id",
            "event_type",
            "script_filename",
            "quest_threshold",
            "quest_progress",
            "quest_satisfied",
        ],
        TableKey::Journal(_) => &[
            "entry_index",
            "cached_quest_title",
            "quest_id",
            "successor_slot_1",
            "successor_slot_2",
            "is_completed",
        ],
        TableKey::Map(_, MapsTableKind::Monsters) => &[
            "ai_action_state",
            "record_index",
            "sprite_frame_id",
            "name",
            "monster_db_id",
            "hp_current",
            "hp_maximum",
            "mp_current",
            "mp_maximum",
            "attack_cooldown_ticks",
            "hit_rate",
            "dodge_rate",
            "offense_rate",
            "defense_rate",
            "magic_rate",
            "is_undead",
            "has_blood",
            "monster_ai_type",
            "experience_on_kill",
            "gold_drop_on_kill",
            "distance_range_size",
            "detection_sight_size",
            "aggression_flag",
            "spell_slot_1",
            "spell_slot_2",
            "spell_slot_3",
            "oversize",
            "magic_level",
            "patrol_countdown",
            "behavior_flag",
            "ai_state",
            "ai_sub_state",
            "movement_direction",
            "target_position_x",
            "target_position_y",
            "status_effect_ticks_remaining",
            "status_effect_type",
            "polymorph_transition_gate",
            "combat_target_entity_index",
            "event_id_on_kill",
            "status_effect_parameter",
            "current_position_x",
            "current_position_y",
            "spawn_position_x",
            "spawn_position_y",
            "path_target_x",
            "path_target_y",
            "render_direction_flag",
            "cell_offset_x",
            "cell_offset_y",
            "own_entity_id",
            "marker_byte",
            "movement_animation_frame",
            "dead_or_removed_flag",
            "sprite_render_override_pending",
            "movement_animation_frame_count",
            "periodic_status_animation_timer",
            "status_effect_animation_frame",
            "status_effect_animation_active",
            "status_effect_animation_ticks_remaining",
            "ground_effect_animation_active",
            "ground_effect_animation_frame",
            "selected_spell_id",
            "path_buffer_length",
            "path_buffer_index",
            "loot_item1",
            "loot_item2",
            "loot_item3",
            "force_ai_update",
            "drop_all_loot",
            "respawn_timer",
            "saved_sprite_frame_id",
            "saved_render_direction",
            "special_attack",
            "special_attack_chance",
            "special_attack_duration",
            "special_attack_effect_ticks_remaining",
            "special_attack_effect_frame",
            "boldness",
            "attack_speed",
            "guard_flag",
            "guard_effect_active",
            "guard_effect_frame",
            "blood_effect_active",
            "blood_effect_frame",
            "blood_effect_direction",
            "timed_overlay_active",
            "timed_overlay_ticks_remaining",
            "flee_throttle",
            "sight_backup",
            "patrol_countdown_backup",
            "hidden_or_delisted_flag",
            "path_waypoint_x",
            "path_waypoint_y",
            "polymorph_form_present",
            "polymorph_form_record",
        ],
        TableKey::Map(_, MapsTableKind::Npcs) => &[
            "name",
            "role_description",
            "movement_state",
            "tile_data_entry",
            "path_progress",
            "current_position_x",
            "current_position_y",
            "last_position_x",
            "last_position_y",
            "target_position_x",
            "target_position_y",
            "path_destination_x",
            "path_destination_y",
            "render_direction_flag",
            "cell_offset_x",
            "cell_offset_y",
            "map_npc_index_plus_500",
            "path_step_direction",
            "path_step_animation_frame",
            "path_handle",
            "path_step_counter",
            "npc_ini_id",
            "patrol_waypoint_count",
            "current_patrol_waypoint_index",
            "world_active",
            "transient_spawn",
            "removed_from_world",
            "event_npc_origin",
            "current_waypoint_index",
            "player_interaction_latched",
            "wait_tick_counter",
            "padding_0x90",
            "footprint_flag",
            "npc_ref_party_member_slot",
            "npc_ref_show_on_event_id",
            "npc_ref_movement_mode",
            "waypoint1_filled",
            "waypoint1_x",
            "waypoint1_y",
            "waypoint1_wait_time",
            "waypoint1_facing_direction",
            "waypoint1_animation_category",
            "waypoint2_filled",
            "waypoint2_x",
            "waypoint2_y",
            "waypoint2_wait_time",
            "waypoint2_facing_direction",
            "waypoint2_animation_category",
            "waypoint3_filled",
            "waypoint3_x",
            "waypoint3_y",
            "waypoint3_wait_time",
            "waypoint3_facing_direction",
            "waypoint3_animation_category",
            "waypoint4_filled",
            "waypoint4_x",
            "waypoint4_y",
            "waypoint4_wait_time",
            "waypoint4_facing_direction",
            "waypoint4_animation_category",
            "activation_rect_x1",
            "activation_rect_y1",
            "activation_rect_x2",
            "activation_rect_y2",
            "npc_ref_interaction_mode",
            "npc_ref_interaction_result",
            "npc_ref_interaction_range",
            "npc_ref_dialog_id",
            "dialogue_face_sprite_id",
            "move_mode",
            "start_dialogue_on_arrival",
            "runtime_target_position_x",
            "runtime_target_position_y",
            "arrival_dialogue_id",
            "freeze_flag",
            "freeze_counter",
        ],
        TableKey::Map(_, MapsTableKind::ExtraObjects) => &[
            "render_state_slot",
            "render_variant_index",
            "current_sprite_frame",
            "map_object_id",
            "extra_definition_id",
            "object_name",
            "object_type",
            "map_x",
            "map_y",
            "direction",
            "interaction_state",
            "requires_key",
            "required_item",
            "required_item2",
            "requirement_range_2_start",
            "requirement_range_2_end",
            "requirement_range_3_start",
            "requirement_range_3_end",
            "gold_amount",
            "loot_item",
            "loot_item_count",
            "additional_loot_1",
            "additional_loot_1_count",
            "additional_loot_2",
            "additional_loot_2_count",
            "loot_delivery_mode",
            "is_trapped",
            "trap_spell_id",
            "padding_0x78",
            "padding_0x7c",
            "use_counter",
            "interaction_event_id",
            "interaction_message_id",
            "footprint_width",
            "footprint_height",
            "footprint_orientation",
            "interaction_range",
            "interaction_range_padding",
            "is_quest_element",
            "post_activation_tile_flag",
            "post_activation_footprint_mode",
            "reset_to_base_sprite_frame",
            "alternate_render_mode",
            "wave_index",
            "active_overlay_enabled",
            "map_object_active",
            "interaction_pending",
        ],
        TableKey::Map(_, MapsTableKind::Weapon) => &[
            "name",
            "description",
            "base_price",
            "weapon_item_id",
            "health_points",
            "mana_points",
            "strength",
            "agility",
            "wisdom",
            "constitution",
            "to_dodge",
            "to_hit",
            "attack",
            "defense",
            "magical_strength",
            "modification_budget",
            "weapon_proc",
            "req_strength",
            "req_agility",
            "req_wisdom",
            "req_constitution",
            "map_coordinate_x",
            "map_coordinate_y",
            "ground_item_object_id",
            "ground_item_object_id_padding",
        ],
        TableKey::Map(_, MapsTableKind::Heal) => &[
            "name",
            "description",
            "base_price",
            "heal_item_id",
            "health_points",
            "mana_points",
            "restore_full_health",
            "restore_full_mana",
            "poison_heal",
            "cures_paralysis",
            "polimorph_heal",
            "reserved_0xf9",
            "stock_instance_count",
            "map_coordinate_x",
            "map_coordinate_y",
            "ground_item_object_id",
            "ground_item_object_id_padding",
        ],
        TableKey::Map(_, MapsTableKind::Edit) => &[
            "name",
            "description",
            "base_price",
            "edit_item_id",
            "health_points",
            "mana_points",
            "strength",
            "agility",
            "wisdom",
            "constitution",
            "to_dodge",
            "to_hit",
            "offense",
            "defense",
            "magical_power",
            "modification_cost",
            "reserved_0x108",
            "modifies_item",
            "additional_effect",
            "map_coordinate_x",
            "map_coordinate_y",
            "ground_item_object_id",
            "ground_item_object_id_padding",
        ],
        TableKey::Map(_, MapsTableKind::Misc) => &[
            "name",
            "description",
            "base_price",
            "rune_mark_x",
            "rune_mark_y",
            "rune_mark_map_id",
            "unassigned_word",
            "misc_item_id",
            "map_coordinate_x",
            "map_coordinate_y",
            "ground_item_object_id",
            "ground_item_object_id_padding",
        ],
        TableKey::Map(_, MapsTableKind::PendingPlacements) => &[
            "item_category",
            "padding_0x01",
            "global_item_id",
            "landing_draw_count",
            "landing_draw_limit",
            "category_table_index",
            "owner_player_id",
            "map_x",
            "map_y",
        ],
        TableKey::Waypoints => &["#", "x", "y", "raw"],
        TableKey::WalkMilestones => &[
            "decal_ttl",
            "footprint_group",
            "mirror_byte",
            "decal_slot",
            "x",
            "y",
        ],
        TableKey::WalkCompletions => &[
            "task_tag",
            "direction",
            "diagonal",
            "character_index",
            "x",
            "y",
        ],
        TableKey::CompanionPresence => &["companion", "in_world"],
        TableKey::DismissedProgression => {
            &["companion", "released", "companion_level", "player_level"]
        }
        TableKey::ViewportCells => &[
            "#",
            "screen_x",
            "screen_y",
            "map_x",
            "map_y",
            "map_tile_index",
        ],
        TableKey::PartyMembers => &["#", "name", "class", "level", "hp", "mp"],
        TableKey::Map(_, MapsTableKind::Event) => &[
            "name",
            "description",
            "base_price",
            "event_item_id",
            "map_coordinate_x",
            "map_coordinate_y",
            "ground_item_object_id",
            "ground_item_object_id_padding",
        ],
    }
}

/// CSV headers come from the fixed key table, never from display labels.
fn csv_headers(key: TableKey) -> Vec<String> {
    stable_csv_keys(key)
        .iter()
        .map(|key| (*key).to_string())
        .collect()
}

/// Build a default filename for a CSV export based on the table key.
pub fn csv_default_filename(key: TableKey) -> String {
    match key {
        TableKey::Inventory(cat) => format!("inventory-{}.csv", cat.label()),
        TableKey::Slot(kind) => {
            let label = match kind {
                SlotTableKind::Equipment => "equipment",
                SlotTableKind::BeltPotions => "belt",
                SlotTableKind::InventoryPlacement => "inventory",
            };
            format!("slot-{label}.csv")
        }
        TableKey::Events => "events.csv".to_string(),
        TableKey::Spells => "spells.csv".to_string(),
        TableKey::Waypoints => "waypoints.csv".to_string(),
        TableKey::WalkMilestones => "walk-milestones.csv".to_string(),
        TableKey::WalkCompletions => "walk-completions.csv".to_string(),
        TableKey::CompanionPresence => "companion-presence.csv".to_string(),
        TableKey::DismissedProgression => "dismissed-companions.csv".to_string(),
        TableKey::ViewportCells => "viewport-cells.csv".to_string(),
        TableKey::PartyMembers => "party-members.csv".to_string(),
        TableKey::Journal(section) => {
            let label = match section {
                JournalSection::Main => "main",
                JournalSection::Side => "side",
                JournalSection::Trade => "trade",
            };
            format!("journal-{label}.csv")
        }
        TableKey::Map(_, kind) => {
            let label = match kind {
                MapsTableKind::Monsters => "monsters",
                MapsTableKind::Npcs => "npcs",
                MapsTableKind::ExtraObjects => "extra-objects",
                MapsTableKind::Weapon => "weapons",
                MapsTableKind::Heal => "heals",
                MapsTableKind::Edit => "edits",
                MapsTableKind::Misc => "misc",
                MapsTableKind::Event => "events",
                MapsTableKind::PendingPlacements => "pending-placements",
            };
            format!("map-{label}.csv")
        }
    }
}

/// Resolve (column headers, filtered rows) for a table identified by `key`.
/// Returns `None` when the table has no data (empty cache or missing state).
pub fn resolve_csv_export_data(
    state: &SaveFileViewerState,
    key: TableKey,
) -> Option<(Vec<String>, Vec<Vec<String>>)> {
    match key {
        TableKey::Inventory(cat) => {
            let headers = csv_headers(TableKey::Inventory(cat));
            let cache = state.inventory_display_caches.get(&cat)?;
            let indices = state.inventory_filtered_indices.get(&cat)?;
            let rows: Vec<Vec<String>> = indices
                .iter()
                .filter_map(|&i| cache.get(i).cloned())
                .collect();
            Some((headers, rows))
        }
        TableKey::Slot(kind) => {
            let headers = csv_headers(TableKey::Slot(kind));
            let cache = state.slot_display_caches.get(&kind)?;
            let indices = state.slot_filtered_indices.get(&kind)?;
            let rows: Vec<Vec<String>> = indices
                .iter()
                .filter_map(|&i| cache.get(i).cloned())
                .collect();
            Some((headers, rows))
        }
        TableKey::Events => {
            let headers = csv_headers(TableKey::Events);
            let rows: Vec<Vec<String>> = state
                .events_filtered_indices
                .iter()
                .filter_map(|&i| state.events_display_cache.get(i).cloned())
                .collect();
            Some((headers, rows))
        }
        TableKey::Spells => {
            let headers = csv_headers(TableKey::Spells);
            let rows: Vec<Vec<String>> = state
                .spells_indices
                .iter()
                .filter_map(|&i| state.spells_cache.get(i).cloned())
                .collect();
            Some((headers, rows))
        }
        TableKey::Journal(section) => {
            let headers = csv_headers(TableKey::Journal(section));
            let cache = state.journal_display_caches.get(&section)?;
            let indices = state.journal_filtered_indices.get(&section)?;
            let rows: Vec<Vec<String>> = indices
                .iter()
                .filter_map(|&i| cache.get(i).cloned())
                .collect();
            Some((headers, rows))
        }
        TableKey::Waypoints => Some((
            csv_headers(TableKey::Waypoints),
            state
                .waypoint_indices
                .iter()
                .filter_map(|&i| state.waypoint_cache.get(i).cloned())
                .collect(),
        )),
        TableKey::WalkMilestones => Some((
            csv_headers(TableKey::WalkMilestones),
            state
                .walk_milestone_indices
                .iter()
                .filter_map(|&i| state.walk_milestone_cache.get(i).cloned())
                .collect(),
        )),
        TableKey::WalkCompletions => Some((
            csv_headers(TableKey::WalkCompletions),
            state
                .walk_completion_indices
                .iter()
                .filter_map(|&i| state.walk_completion_cache.get(i).cloned())
                .collect(),
        )),
        TableKey::ViewportCells => Some((
            csv_headers(TableKey::ViewportCells),
            state
                .viewport_cell_indices
                .iter()
                .filter_map(|&i| state.viewport_cell_cache.get(i).cloned())
                .collect(),
        )),
        TableKey::PartyMembers => Some((
            csv_headers(TableKey::PartyMembers),
            state
                .party_indices
                .iter()
                .filter_map(|&i| state.party_display_cache.get(i).cloned())
                .collect(),
        )),
        TableKey::CompanionPresence => Some((
            csv_headers(TableKey::CompanionPresence),
            state
                .presence_indices
                .iter()
                .filter_map(|&i| state.presence_cache.get(i).cloned())
                .collect(),
        )),
        TableKey::DismissedProgression => Some((
            csv_headers(TableKey::DismissedProgression),
            state
                .dismissed_indices
                .iter()
                .filter_map(|&i| state.dismissed_cache.get(i).cloned())
                .collect(),
        )),
        TableKey::Map(map_idx, kind) => {
            let headers = csv_headers(TableKey::Map(map_idx, kind));
            let cache = state.maps_display_caches.get(map_idx)?;
            let (rows_data, indices_slice): (&[Vec<String>], &[usize]) = match kind {
                MapsTableKind::Monsters => (&cache.monsters, &cache.monsters_indices),
                MapsTableKind::Npcs => (&cache.npcs, &cache.npcs_indices),
                MapsTableKind::ExtraObjects => (&cache.extra_objects, &cache.extra_objects_indices),
                MapsTableKind::Weapon => {
                    (&cache.draw_items_weapon, &cache.draw_items_weapon_indices)
                }
                MapsTableKind::Heal => (&cache.draw_items_heal, &cache.draw_items_heal_indices),
                MapsTableKind::Edit => (&cache.draw_items_edit, &cache.draw_items_edit_indices),
                MapsTableKind::Misc => (&cache.draw_items_misc, &cache.draw_items_misc_indices),
                MapsTableKind::Event => (&cache.draw_items_event, &cache.draw_items_event_indices),
                MapsTableKind::PendingPlacements => {
                    (&cache.pending_placements, &cache.pending_placements_indices)
                }
            };
            let rows: Vec<Vec<String>> = indices_slice
                .iter()
                .filter_map(|&i| rows_data.get(i).cloned())
                .collect();
            Some((headers, rows))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{
        InventoryCategory, JournalSection, MapsTableKind, SaveFileViewerState, SlotTableKind,
        TableKey, csv_default_filename, csv_headers, resolve_csv_export_data, stable_csv_keys,
    };
    use crate::editors::save_file_viewer::state::events_default_columns;

    #[test]
    fn csv_headers_match_default_column_keys() {
        let mut keys = vec![
            TableKey::Events,
            TableKey::Waypoints,
            TableKey::WalkMilestones,
            TableKey::WalkCompletions,
            TableKey::ViewportCells,
            TableKey::PartyMembers,
        ];
        keys.extend(JournalSection::all().iter().copied().map(TableKey::Journal));
        keys.extend(SlotTableKind::all().iter().copied().map(TableKey::Slot));
        keys.extend(
            [
                InventoryCategory::Event,
                InventoryCategory::Misc,
                InventoryCategory::Edit,
                InventoryCategory::Weapon,
                InventoryCategory::Heal,
            ]
            .into_iter()
            .map(TableKey::Inventory),
        );
        keys.extend(
            MapsTableKind::all()
                .iter()
                .copied()
                .map(|kind| TableKey::Map(0, kind)),
        );

        for key in keys {
            let columns = match key {
                TableKey::Inventory(category) => category.default_columns(),
                TableKey::Slot(kind) => kind.default_columns(),
                TableKey::Events => events_default_columns(),
                TableKey::Spells => crate::editors::save_file_viewer::state::spell_columns(),
                TableKey::Journal(section) => section.default_columns(),
                TableKey::Map(_, kind) => kind.default_columns(),
                TableKey::Waypoints => crate::editors::save_file_viewer::state::waypoint_columns(),
                TableKey::WalkMilestones => {
                    crate::editors::save_file_viewer::state::walk_milestone_columns()
                }
                TableKey::WalkCompletions => {
                    crate::editors::save_file_viewer::state::walk_completion_columns()
                }
                TableKey::ViewportCells => {
                    crate::editors::save_file_viewer::state::viewport_cell_columns()
                }
                TableKey::PartyMembers => crate::editors::save_file_viewer::state::party_columns(),
                TableKey::CompanionPresence => {
                    crate::editors::save_file_viewer::state::PostEventTableKind::CompanionPresence
                        .default_columns()
                }
                TableKey::DismissedProgression => {
                    crate::editors::save_file_viewer::state::PostEventTableKind::DismissedProgression
                        .default_columns()
                }
            };
            let expected: Vec<String> = stable_csv_keys(key)
                .iter()
                .map(|name| (*name).to_string())
                .collect();
            assert_eq!(columns.len(), expected.len(), "{key:?}");
            assert_eq!(csv_headers(key), expected, "{key:?}");
        }
    }

    #[test]
    fn csv_headers_use_conversion_keys() {
        let extra_keys = stable_csv_keys(TableKey::Map(0, MapsTableKind::ExtraObjects));
        assert!(extra_keys.contains(&"wave_index"));
        assert!(!extra_keys.contains(&"open_sfx_id"));

        let misc_keys = stable_csv_keys(TableKey::Map(0, MapsTableKind::Misc));
        assert!(misc_keys.contains(&"rune_mark_x"));
        assert!(misc_keys.contains(&"rune_mark_y"));
        assert!(misc_keys.contains(&"rune_mark_map_id"));
        assert!(misc_keys.contains(&"unassigned_word"));
        assert!(!misc_keys.contains(&"reserved_bytes"));
    }

    #[test]
    fn csv_new_tables_keep_header_and_row_parity() {
        let state = SaveFileViewerState {
            waypoint_cache: vec![vec!["0".into(), "1".into(), "2".into(), "raw".into()]],
            waypoint_indices: vec![0],
            walk_milestone_cache: vec![vec![
                "0".into(),
                "1".into(),
                "2".into(),
                "3".into(),
                "4".into(),
                "5".into(),
            ]],
            walk_milestone_indices: vec![0],
            walk_completion_cache: vec![vec![
                "0".into(),
                "1".into(),
                "2".into(),
                "3".into(),
                "4".into(),
                "5".into(),
            ]],
            walk_completion_indices: vec![0],
            viewport_cell_cache: vec![vec![
                "0".into(),
                "1".into(),
                "2".into(),
                "3".into(),
                "4".into(),
                "5".into(),
            ]],
            viewport_cell_indices: vec![0],
            ..Default::default()
        };
        for key in [
            TableKey::Waypoints,
            TableKey::WalkMilestones,
            TableKey::WalkCompletions,
            TableKey::ViewportCells,
        ] {
            let (headers, rows) = resolve_csv_export_data(&state, key).unwrap();
            assert_eq!(headers.len(), rows[0].len(), "{key:?}");
        }

        let placements = csv_headers(TableKey::Map(0, MapsTableKind::PendingPlacements));
        assert_eq!(placements.len(), 9);
        assert_eq!(placements[0], "item_category");
    }

    #[test]
    fn csv_new_tables_use_fixed_headers_and_cached_rows() {
        assert_eq!(csv_headers(TableKey::Waypoints), ["#", "x", "y", "raw"]);
        assert_eq!(
            csv_headers(TableKey::WalkMilestones),
            [
                "decal_ttl",
                "footprint_group",
                "mirror_byte",
                "decal_slot",
                "x",
                "y"
            ]
        );
        assert_eq!(
            csv_headers(TableKey::WalkCompletions),
            [
                "task_tag",
                "direction",
                "diagonal",
                "character_index",
                "x",
                "y"
            ]
        );

        let state = SaveFileViewerState {
            waypoint_cache: vec![vec![
                "0".to_string(),
                "4660".to_string(),
                "22136".to_string(),
                "34 12 78 56".to_string(),
            ]],
            waypoint_indices: vec![0],
            ..Default::default()
        };
        let (headers, rows) = resolve_csv_export_data(&state, TableKey::Waypoints).unwrap();
        assert_eq!(headers[1], "x");
        assert_eq!(rows[0][1], "4660");
        assert_eq!(rows[0][3], "34 12 78 56");
    }

    #[test]
    fn csv_filename_inventory() {
        let name = csv_default_filename(TableKey::Inventory(
            crate::editors::save_file_viewer::state::InventoryCategory::Weapon,
        ));
        assert!(name.contains("inventory"));
        assert!(name.ends_with(".csv"));
    }

    #[test]
    fn csv_filename_events() {
        assert_eq!(csv_default_filename(TableKey::Events), "events.csv");
    }

    #[test]
    fn csv_filename_journal() {
        let name = csv_default_filename(TableKey::Journal(JournalSection::Main));
        assert_eq!(name, "journal-main.csv");
    }

    #[test]
    fn csv_filename_map_monsters() {
        let name = csv_default_filename(TableKey::Map(0, MapsTableKind::Monsters));
        assert_eq!(name, "map-monsters.csv");
    }

    #[test]
    fn csv_filename_slot_equipment() {
        let name = csv_default_filename(TableKey::Slot(SlotTableKind::Equipment));
        assert_eq!(name, "slot-equipment.csv");
    }

    #[test]
    fn csv_filename_slot_belt() {
        let name = csv_default_filename(TableKey::Slot(SlotTableKind::BeltPotions));
        assert_eq!(name, "slot-belt.csv");
    }

    #[test]
    fn csv_filename_slot_inventory() {
        let name = csv_default_filename(TableKey::Slot(SlotTableKind::InventoryPlacement));
        assert_eq!(name, "slot-inventory.csv");
    }
}
