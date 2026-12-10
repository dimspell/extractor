use iced::Task;

use crate::app::App;
use crate::components::edit_history::EditAction;
use crate::editors::save_file_viewer::edit_fields;
use crate::editors::save_file_viewer::field_labels;
use crate::editors::save_file_viewer::inventory_fields;
use crate::editors::save_file_viewer::map_preview::state::EntityKind;
use crate::editors::save_file_viewer::message::{SaveFileViewerMessage, TableKey};
use crate::editors::save_file_viewer::party_fields;
use crate::editors::save_file_viewer::post_event_fields;
use crate::editors::save_file_viewer::row_edit;
use crate::editors::save_file_viewer::spell_fields;
use crate::editors::save_file_viewer::state::{
    PostEventTableKind, ResizeDrag, SaveFileSection, SaveFileViewerState, SlotTableKind,
    ViewportSubView,
};
use crate::message::{Message, MessageExt};

pub(crate) mod csv_export;
pub(crate) mod filter;
pub(crate) mod preview;
pub(crate) mod table;

use self::csv_export::{csv_default_filename, resolve_csv_export_data};
use self::filter::{
    compare_cells, filtered_indices_for, handle_table_filter, table_rows_indices_mut,
    table_state_mut, table_state_ref,
};
use self::preview::load_preview_sprites;
use self::table::{apply_resize_cursor, auto_size_column, hex_bytes};

/// Outcome of a per-keystroke field edit: `None` when the value did not
/// change, `Some(Ok(old))` when applied (old value kept for undo), and
/// `Some(Err(msg))` when the input was rejected.
type EditOutcome = Option<Result<String, String>>;

/// Row prefix for the status line of row-scoped edits, derived from the
/// history-field prefix (`waypoint:2:x` → `waypoint[2].`).
fn row_context(history_field: &str, record_idx: usize) -> String {
    for (prefix, name) in [
        ("waypoint:", "waypoint"),
        ("viewport_cell:", "cell"),
        ("viewport_boundary:", "boundary"),
        ("map_trailer:", "map"),
    ] {
        if history_field.starts_with(prefix) {
            return format!("{name}[{record_idx}].");
        }
    }
    if history_field.starts_with("party:") && history_field != party_fields::COUNT_FIELD {
        return format!("member[{record_idx}].");
    }
    String::new()
}

/// Shared tail for the per-keystroke field-edit handlers: push the undo
/// entry, rebuild the display caches via `after`, show a human-readable
/// status line (label resolved through `field_labels`, prefixed with the
/// row context for row-scoped edits), and flag the tab as modified.
fn finish_field_edit(
    state: &mut SaveFileViewerState,
    outcome: EditOutcome,
    record_idx: usize,
    history_field: String,
    new_value: String,
    mark_dirty: &mut bool,
    after: Option<fn(&mut SaveFileViewerState)>,
) {
    match outcome {
        Some(Ok(old)) => {
            let label = field_labels::field_label(&history_field).unwrap_or(&history_field);
            let context = row_context(&history_field, record_idx);
            state.status_msg = Some(format!("Set {context}{label} = {new_value}."));
            state.edit_history.push(EditAction::FieldChange {
                record_idx,
                field: history_field,
                old_value: old,
                new_value,
            });
            if let Some(after) = after {
                after(state);
            }
            *mark_dirty = true;
        }
        Some(Err(e)) => {
            state.status_msg = Some(e);
        }
        None => {}
    }
}

/// Handle a `*StartResize` press for any table. Returns `None` when the press
/// is recognised as a double-press (same table + column within 400 ms) — the
/// column is auto-sized and no drag should start. Returns `Some(drag)` for a
/// normal single press, which the caller should set as `state.resizing`.
///
/// We detect double-press here at the app level rather than relying on the
/// widget's built-in double-click detection because the first press makes
/// `state.resizing = Some(…)` which causes the view to wrap the table in a
/// `mouse_area`; that outer layer intercepts the second click before it can
/// reach the widget's internal handler.
pub fn try_begin_column_resize(
    state: &mut SaveFileViewerState,
    key: TableKey,
    col: usize,
) -> Option<ResizeDrag> {
    const DOUBLE_PRESS_MS: u128 = 400;
    let now = std::time::Instant::now();

    // Check for double-press
    if let Some((last_key, last_col, last_time)) = state.last_resize_press
        && last_key == key
        && last_col == col
        && now.duration_since(last_time).as_millis() < DOUBLE_PRESS_MS
    {
        state.last_resize_press = None;
        // Auto-size the column
        auto_size_column_by_key(state, key, col);
        return None; // Don't start a drag
    }

    state.last_resize_press = Some((key, col, now));

    let anchor_width = column_width_by_key(state, key, col);
    Some(ResizeDrag {
        key,
        col,
        anchor_width,
        anchor_cursor_x: None,
    })
}

/// Get the current width of a column for a given table key.
fn column_width_by_key(state: &SaveFileViewerState, key: TableKey, col: usize) -> f32 {
    table_state_ref(state, key)
        .and_then(|ts| ts.column_widths.get(col).copied())
        .unwrap_or_else(|| default_column_width_by_key(key, col))
}

/// Compute and apply an auto-size width for a column identified by `key`.
/// Falls back to the column's declared default width when a display cache is
/// not available yet, so the width is still reset to a usable value.
fn auto_size_column_by_key(state: &mut SaveFileViewerState, key: TableKey, col: usize) {
    let header = column_label_by_key(key, col);
    let width = match table_rows_indices_mut(state, key) {
        Some((rows, indices)) => auto_size_column(rows, indices, col, &header),
        None => default_column_width_by_key(key, col),
    };
    apply_column_width(state, key, col, width);
}

/// Declared pixel width of a column, used when its display cache is missing.
fn default_column_width_by_key(key: TableKey, col: usize) -> f32 {
    crate::editors::save_file_viewer::state::columns_for_key(key)
        .into_iter()
        .nth(col)
        .map(|c| c.width_px)
        .unwrap_or(80.0)
}

/// Get the column header label for a table key.
fn column_label_by_key(key: TableKey, col: usize) -> String {
    crate::editors::save_file_viewer::state::columns_for_key(key)
        .into_iter()
        .nth(col)
        .map(|c| c.label)
        .unwrap_or_default()
}

/// Set the width of a column for a given table key.
fn apply_column_width(state: &mut SaveFileViewerState, key: TableKey, col: usize, width: f32) {
    if let Some(ts) = table_state_mut(state, key)
        && let Some(w) = ts.column_widths.get_mut(col)
    {
        *w = width;
    }
}

/// Row height used by the viewer's tables (matches the `TableWidget` call).
const TABLE_ROW_HEIGHT: f32 = 22.0;

/// Record the active post-event table kind in the field of its home section.
fn set_active_post_event_kind(state: &mut SaveFileViewerState, kind: PostEventTableKind) {
    match kind.home() {
        SaveFileSection::Runtime => state.active_walk_kind = kind,
        SaveFileSection::PartyMembers => state.active_companion_kind = kind,
        _ => {}
    }
}

/// The table currently targeted by arrow-key navigation, derived from the
/// active section and sub-view.
fn active_table_key(state: &SaveFileViewerState) -> Option<TableKey> {
    use crate::editors::save_file_viewer::state::{
        InventorySubView, PartySubView, RuntimeSubView, ViewportSubView,
    };
    Some(match state.active_section {
        SaveFileSection::Inventory => match state.inventory_sub_view {
            InventorySubView::Slots => TableKey::Slot(state.slot_kind?),
            _ => TableKey::Inventory(state.inventory_category?),
        },
        SaveFileSection::SavedViewport => match state.viewport_sub_view {
            ViewportSubView::Cells => TableKey::ViewportCells,
            _ => return None,
        },
        SaveFileSection::Runtime => match state.runtime_sub_view {
            RuntimeSubView::WalkDecals => state.active_walk_kind.table_key(),
            RuntimeSubView::Waypoints => TableKey::Waypoints,
            RuntimeSubView::Overview | RuntimeSubView::CameraShake => return None,
        },
        SaveFileSection::Maps if state.show_map_trailer => return None,
        SaveFileSection::Maps => TableKey::Map(state.selected_map?, state.selected_entity_kind),
        SaveFileSection::Spells => TableKey::Spells,
        SaveFileSection::Events => TableKey::Events,
        SaveFileSection::Journal if state.journal_show_header => return None,
        SaveFileSection::Journal => TableKey::Journal(state.journal_section),
        SaveFileSection::PartyMembers => match state.party_sub_view {
            PartySubView::Members => TableKey::PartyMembers,
            _ => state.active_companion_kind.table_key(),
        },
        _ => return None,
    })
}

/// Move the selection of the table currently on screen by `delta` visible
/// rows; `isize::MIN` / `isize::MAX` jump to the first / last row. Scrolls
/// the newly selected row into view. Mirrors the spreadsheet editors'
/// arrow-key navigation.
fn navigate_table_selection(state: &mut SaveFileViewerState, delta: isize) {
    let Some(key) = active_table_key(state) else {
        return;
    };
    let Some(filtered) = filtered_indices_for(state, key).map(<[usize]>::to_vec) else {
        return;
    };
    let Some(ts) = table_state_mut(state, key) else {
        return;
    };
    let (filtered, ts) = (filtered, ts);
    if filtered.is_empty() {
        return;
    }
    let len = filtered.len();
    let cur_pos = ts
        .selected_orig
        .and_then(|orig| filtered.iter().position(|&i| i == orig));
    let new_pos = match cur_pos {
        Some(p) => {
            if delta == isize::MIN {
                0
            } else if delta == isize::MAX {
                len - 1
            } else {
                (p as isize + delta).clamp(0, (len - 1) as isize) as usize
            }
        }
        None => {
            if delta < 0 {
                len - 1
            } else {
                0
            }
        }
    };
    ts.selected_orig = filtered.get(new_pos).copied();

    // Keep the selected row inside the viewport (same math as the
    // spreadsheet's `ensure_row_visible_y`).
    let row_top = new_pos as f32 * TABLE_ROW_HEIGHT;
    let row_bottom = row_top + TABLE_ROW_HEIGHT;
    let cur_y = ts.table_state.scroll_offset.y;
    let viewport = ts.table_state.viewport_height;
    ts.table_state.scroll_offset.y = if row_top < cur_y {
        row_top
    } else if row_bottom > cur_y + viewport {
        (row_bottom - viewport).max(0.0)
    } else {
        cur_y
    };
    // Keyboard navigation selects a row, so the inspector follows it
    // (same as the spreadsheet's navigate_* → select_row).
    state.open_inspector();
}

/// Build display rows for the learned-spells table. Slot `i` holds the
/// learned flag of spell id `i + 1`.
pub(crate) fn spell_rows(
    spells: &dispel_core::references::save_file::LearnedSpells,
) -> Vec<Vec<String>> {
    spells
        .spells
        .iter()
        .enumerate()
        .map(|(i, flag)| vec![(i + 1).to_string(), flag.to_string()])
        .collect()
}

/// Build display rows for the events (script) table.
pub(crate) fn events_rows(
    events: &[dispel_core::references::save_file::EventRecord],
) -> Vec<Vec<String>> {
    events
        .iter()
        .map(|ev| {
            vec![
                ev.event_id.to_string(),
                ev.required_event_id.to_string(),
                ev.event_type.to_string(),
                ev.script_filename.clone(),
                ev.quest_threshold.to_string(),
                ev.quest_progress.to_string(),
                ev.quest_satisfied.to_string(),
            ]
        })
        .collect()
}

/// Build display rows for one journal sub-section.
pub(crate) fn journal_rows(
    entries: &[dispel_core::references::save_file::JournalEntry],
) -> Vec<Vec<String>> {
    entries
        .iter()
        .map(|entry| {
            vec![
                entry.entry_index.to_string(),
                entry.cached_quest_title.clone(),
                entry.quest_id.to_string(),
                entry.successor_slot_1.to_string(),
                entry.successor_slot_2.to_string(),
                entry.is_completed.to_string(),
            ]
        })
        .collect()
}

/// Build display rows for pending ground-item placements.
fn pending_placement_rows(
    records: &[dispel_core::references::save_file::ExtraObjectTrailerRecord],
) -> Vec<Vec<String>> {
    records
        .iter()
        .map(|record| {
            vec![
                record.item_category.to_string(),
                record.padding_0x01.to_string(),
                record.global_item_id.to_string(),
                record.landing_draw_count.to_string(),
                record.landing_draw_limit.to_string(),
                record.category_table_index.to_string(),
                record.owner_player_id.to_string(),
                record.map_x.to_string(),
                record.map_y.to_string(),
            ]
        })
        .collect()
}

/// Build display rows for the party members table.
pub(crate) fn party_rows(
    members: &[dispel_core::references::save_file::PartyMember],
) -> Vec<Vec<String>> {
    members
        .iter()
        .enumerate()
        .map(|(index, m)| {
            vec![
                index.to_string(),
                m.name.clone(),
                m.record.class_id.to_string(),
                m.record.level.to_string(),
                format!(
                    "{} / {}",
                    m.record.current_health_points, m.record.maximum_health_points
                ),
                format!(
                    "{} / {}",
                    m.record.current_mana_points, m.record.maximum_mana_points
                ),
            ]
        })
        .collect()
}

/// Build display rows for the waypoint table.
pub(crate) fn waypoint_rows(data: &[u8]) -> Vec<Vec<String>> {
    data.as_chunks::<8>()
        .0
        .iter()
        .enumerate()
        .map(|(index, chunk)| {
            vec![
                index.to_string(),
                u32::from_le_bytes(chunk[0..4].try_into().unwrap()).to_string(),
                u32::from_le_bytes(chunk[4..8].try_into().unwrap()).to_string(),
                crate::editors::save_file_viewer::update::table::hex_bytes(chunk),
            ]
        })
        .collect()
}

/// Build display rows for decoded walk milestones.
pub(crate) fn walk_milestone_rows(
    records: &[dispel_core::references::save_file::WalkMilestoneRecord],
) -> Vec<Vec<String>> {
    records
        .iter()
        .map(|record| {
            vec![
                record.decal_ttl.to_string(),
                record.footprint_group.to_string(),
                record.mirror_byte.to_string(),
                record.decal_slot.to_string(),
                record.x.to_string(),
                record.y.to_string(),
            ]
        })
        .collect()
}

/// Build display rows for the saved viewport cells.
pub(crate) fn viewport_cell_rows(
    cells: &[dispel_core::references::save_file::MapViewportCell],
) -> Vec<Vec<String>> {
    cells
        .iter()
        .enumerate()
        .map(|(index, cell)| {
            vec![
                index.to_string(),
                cell.screen_x.to_string(),
                cell.screen_y.to_string(),
                cell.map_x.to_string(),
                cell.map_y.to_string(),
                cell.map_tile_index.to_string(),
            ]
        })
        .collect()
}

/// Build display rows for decoded walk completions.
pub(crate) fn walk_completion_rows(
    records: &[dispel_core::references::save_file::WalkCompletionRecord],
) -> Vec<Vec<String>> {
    records
        .iter()
        .map(|record| {
            vec![
                record.task_tag.to_string(),
                record.direction.to_string(),
                record.diagonal.to_string(),
                record.character_index.to_string(),
                record.x.to_string(),
                record.y.to_string(),
            ]
        })
        .collect()
}

/// Build display rows for the companion world-presence flags.
pub(crate) fn presence_rows(presence: &[u32]) -> Vec<Vec<String>> {
    presence
        .iter()
        .enumerate()
        .map(|(i, p)| vec![(i + 1).to_string(), p.to_string()])
        .collect()
}

/// Build display rows for the dismissed-companion progression records.
pub(crate) fn dismissed_rows(
    records: &[dispel_core::references::save_file::DismissedCompanionProgression],
) -> Vec<Vec<String>> {
    records
        .iter()
        .enumerate()
        .map(|(i, r)| {
            vec![
                (i + 1).to_string(),
                r.released.to_string(),
                r.companion_level.to_string(),
                r.player_level.to_string(),
            ]
        })
        .collect()
}

/// Build the display rows of one post-event table.
pub(crate) fn post_event_rows(
    kind: crate::editors::save_file_viewer::state::PostEventTableKind,
    post: &dispel_core::references::save_file::PostEventsData,
) -> Vec<Vec<String>> {
    use crate::editors::save_file_viewer::state::PostEventTableKind as K;
    match kind {
        K::WalkMilestones => walk_milestone_rows(&post.walk_milestones),
        K::WalkCompletions => walk_completion_rows(&post.walk_completions),
        K::CompanionPresence => presence_rows(&post.recruitable_companion_world_presence),
        K::DismissedProgression => dismissed_rows(&post.dismissed_companion_progression),
    }
}

/// Build the display caches of every entity table of one map.
pub(crate) fn build_maps_cache(
    map: &dispel_core::references::save_file::MapSectionData,
) -> crate::editors::save_file_viewer::state::MapsDisplayCaches {
    let n_monsters = map.monsters.len();
    let n_npcs = map.npcs.len();
    let n_extras = map.extra_objects.len();
    let n_dw = map.draw_items_weapon.len();
    let n_dh = map.draw_items_heal.len();
    let n_de = map.draw_items_edit.len();
    let n_dm = map.draw_items_misc.len();
    let n_dev = map.draw_items_event.len();
    use crate::editors::save_file_viewer::state::MapsDisplayCaches;
    MapsDisplayCaches {
        monsters: map
            .monsters
            .iter()
            .map(|m| {
                vec![
                    m.ai_action_state.to_string(),
                    m.record_index.to_string(),
                    m.sprite_frame_id.to_string(),
                    m.name.clone(),
                    m.monster_db_id.to_string(),
                    m.hp_current.to_string(),
                    m.hp_maximum.to_string(),
                    m.mp_current.to_string(),
                    m.mp_maximum.to_string(),
                    m.attack_cooldown_ticks.to_string(),
                    m.hit_rate.to_string(),
                    m.dodge_rate.to_string(),
                    m.offense_rate.to_string(),
                    m.defense_rate.to_string(),
                    m.magic_rate.to_string(),
                    m.is_undead.to_string(),
                    m.has_blood.to_string(),
                    m.monster_ai_type.to_string(),
                    m.experience_on_kill.to_string(),
                    m.gold_drop_on_kill.to_string(),
                    m.distance_range_size.to_string(),
                    m.detection_sight_size.to_string(),
                    m.aggression_flag.to_string(),
                    m.spell_slot_1.to_string(),
                    m.spell_slot_2.to_string(),
                    m.spell_slot_3.to_string(),
                    m.oversize.to_string(),
                    m.magic_level.to_string(),
                    m.patrol_countdown.to_string(),
                    m.behavior_flag.to_string(),
                    m.ai_state.to_string(),
                    m.ai_sub_state.to_string(),
                    m.movement_direction.to_string(),
                    m.target_position_x.to_string(),
                    m.target_position_y.to_string(),
                    m.status_effect_ticks_remaining.to_string(),
                    m.status_effect_type.to_string(),
                    m.polymorph_transition_gate.to_string(),
                    m.combat_target_entity_index.to_string(),
                    m.event_id_on_kill.to_string(),
                    m.status_effect_parameter.to_string(),
                    m.current_position_x.to_string(),
                    m.current_position_y.to_string(),
                    m.spawn_position_x.to_string(),
                    m.spawn_position_y.to_string(),
                    m.path_target_x.to_string(),
                    m.path_target_y.to_string(),
                    m.render_direction_flag.to_string(),
                    m.cell_offset_x.to_string(),
                    m.cell_offset_y.to_string(),
                    m.own_entity_id.to_string(),
                    m.marker_byte.to_string(),
                    m.movement_animation_frame.to_string(),
                    m.dead_or_removed_flag.to_string(),
                    m.sprite_render_override_pending.to_string(),
                    m.movement_animation_frame_count.to_string(),
                    m.periodic_status_animation_timer.to_string(),
                    m.status_effect_animation_frame.to_string(),
                    m.status_effect_animation_active.to_string(),
                    m.status_effect_animation_ticks_remaining.to_string(),
                    m.ground_effect_animation_active.to_string(),
                    m.ground_effect_animation_frame.to_string(),
                    m.selected_spell_id.to_string(),
                    m.path_buffer_length.to_string(),
                    m.path_buffer_index.to_string(),
                    m.loot_item1.raw().to_string(),
                    m.loot_item2.raw().to_string(),
                    m.loot_item3.raw().to_string(),
                    m.force_ai_update.to_string(),
                    m.drop_all_loot.to_string(),
                    m.respawn_timer.to_string(),
                    m.saved_sprite_frame_id.to_string(),
                    m.saved_render_direction.to_string(),
                    m.special_attack.to_string(),
                    m.special_attack_chance.to_string(),
                    m.special_attack_duration.to_string(),
                    m.special_attack_effect_ticks_remaining.to_string(),
                    m.special_attack_effect_frame.to_string(),
                    m.boldness.to_string(),
                    m.attack_speed.to_string(),
                    m.guard_flag.to_string(),
                    m.guard_effect_active.to_string(),
                    m.guard_effect_frame.to_string(),
                    m.blood_effect_active.to_string(),
                    m.blood_effect_frame.to_string(),
                    m.blood_effect_direction.to_string(),
                    m.timed_overlay_active.to_string(),
                    m.timed_overlay_ticks_remaining.to_string(),
                    m.flee_throttle.to_string(),
                    m.sight_backup.to_string(),
                    m.patrol_countdown_backup.to_string(),
                    m.hidden_or_delisted_flag.to_string(),
                    m.path_waypoint_x.to_string(),
                    m.path_waypoint_y.to_string(),
                    m.polymorph_form_present.to_string(),
                    hex_bytes(&m.polymorph_form_record),
                ]
            })
            .collect(),
        monsters_indices: (0..n_monsters).collect(),
        npcs: map
            .npcs
            .iter()
            .map(|n| {
                vec![
                    n.name.clone(),
                    n.role_description.clone(),
                    n.movement_state.to_string(),
                    n.tile_data_entry.to_string(),
                    n.path_progress.to_string(),
                    n.current_position_x.to_string(),
                    n.current_position_y.to_string(),
                    n.last_position_x.to_string(),
                    n.last_position_y.to_string(),
                    n.target_position_x.to_string(),
                    n.target_position_y.to_string(),
                    n.path_destination_x.to_string(),
                    n.path_destination_y.to_string(),
                    n.render_direction_flag.to_string(),
                    n.cell_offset_x.to_string(),
                    n.cell_offset_y.to_string(),
                    n.map_npc_index_plus_500.to_string(),
                    n.path_step_direction.to_string(),
                    n.path_step_animation_frame.to_string(),
                    n.path_handle.to_string(),
                    n.path_step_counter.to_string(),
                    n.npc_ini_id.to_string(),
                    n.patrol_waypoint_count.to_string(),
                    n.current_patrol_waypoint_index.to_string(),
                    n.world_active.to_string(),
                    n.transient_spawn.to_string(),
                    n.removed_from_world.to_string(),
                    n.event_npc_origin.to_string(),
                    n.current_waypoint_index.to_string(),
                    n.player_interaction_latched.to_string(),
                    n.wait_tick_counter.to_string(),
                    n.padding_0x90.to_string(),
                    n.footprint_flag.to_string(),
                    n.npc_ref_party_member_slot.to_string(),
                    n.npc_ref_show_on_event_id.to_string(),
                    n.npc_ref_movement_mode.to_string(),
                    n.waypoint1_filled.to_string(),
                    n.waypoint1_x.to_string(),
                    n.waypoint1_y.to_string(),
                    n.waypoint1_wait_time.to_string(),
                    n.waypoint1_facing_direction.to_string(),
                    n.waypoint1_animation_category.to_string(),
                    n.waypoint2_filled.to_string(),
                    n.waypoint2_x.to_string(),
                    n.waypoint2_y.to_string(),
                    n.waypoint2_wait_time.to_string(),
                    n.waypoint2_facing_direction.to_string(),
                    n.waypoint2_animation_category.to_string(),
                    n.waypoint3_filled.to_string(),
                    n.waypoint3_x.to_string(),
                    n.waypoint3_y.to_string(),
                    n.waypoint3_wait_time.to_string(),
                    n.waypoint3_facing_direction.to_string(),
                    n.waypoint3_animation_category.to_string(),
                    n.waypoint4_filled.to_string(),
                    n.waypoint4_x.to_string(),
                    n.waypoint4_y.to_string(),
                    n.waypoint4_wait_time.to_string(),
                    n.waypoint4_facing_direction.to_string(),
                    n.waypoint4_animation_category.to_string(),
                    n.activation_rect_x1.to_string(),
                    n.activation_rect_y1.to_string(),
                    n.activation_rect_x2.to_string(),
                    n.activation_rect_y2.to_string(),
                    n.npc_ref_interaction_mode.to_string(),
                    n.npc_ref_interaction_result.to_string(),
                    n.npc_ref_interaction_range.to_string(),
                    n.npc_ref_dialog_id.to_string(),
                    n.dialogue_face_sprite_id.to_string(),
                    n.move_mode.to_string(),
                    n.start_dialogue_on_arrival.to_string(),
                    n.runtime_target_position_x.to_string(),
                    n.runtime_target_position_y.to_string(),
                    n.arrival_dialogue_id.to_string(),
                    n.freeze_flag.to_string(),
                    n.freeze_counter.to_string(),
                ]
            })
            .collect(),
        npcs_indices: (0..n_npcs).collect(),
        extra_objects: map
            .extra_objects
            .iter()
            .map(|e| {
                vec![
                    e.render_state_slot.to_string(),
                    e.render_variant_index.to_string(),
                    e.current_sprite_frame.to_string(),
                    e.map_object_id.to_string(),
                    e.extra_definition_id.to_string(),
                    e.object_name.clone(),
                    e.object_type.to_string(),
                    e.map_x.to_string(),
                    e.map_y.to_string(),
                    e.direction.to_string(),
                    e.interaction_state.to_string(),
                    e.requires_key.to_string(),
                    e.required_item.to_string(),
                    e.required_item2.to_string(),
                    e.requirement_range_2_start.to_string(),
                    e.requirement_range_2_end.to_string(),
                    e.requirement_range_3_start.to_string(),
                    e.requirement_range_3_end.to_string(),
                    e.gold_amount.to_string(),
                    e.loot_item.to_string(),
                    e.loot_item_count.to_string(),
                    e.additional_loot_1.to_string(),
                    e.additional_loot_1_count.to_string(),
                    e.additional_loot_2.to_string(),
                    e.additional_loot_2_count.to_string(),
                    e.loot_delivery_mode.to_string(),
                    e.is_trapped.to_string(),
                    e.trap_spell_id.to_string(),
                    e.padding_0x78.to_string(),
                    e.padding_0x7c.to_string(),
                    e.use_counter.to_string(),
                    e.interaction_event_id.to_string(),
                    e.interaction_message_id.to_string(),
                    e.footprint_width.to_string(),
                    e.footprint_height.to_string(),
                    e.footprint_orientation.to_string(),
                    e.interaction_range.to_string(),
                    hex_bytes(&e.interaction_range_padding),
                    e.is_quest_element.to_string(),
                    e.post_activation_tile_flag.to_string(),
                    e.post_activation_footprint_mode.to_string(),
                    e.reset_to_base_sprite_frame.to_string(),
                    e.alternate_render_mode.to_string(),
                    e.wave_index.to_string(),
                    e.active_overlay_enabled.to_string(),
                    e.map_object_active.to_string(),
                    e.interaction_pending.to_string(),
                ]
            })
            .collect(),
        extra_objects_indices: (0..n_extras).collect(),
        draw_items_weapon: map
            .draw_items_weapon
            .iter()
            .map(|d| {
                vec![
                    d.name.clone(),
                    d.description.clone(),
                    d.base_price.to_string(),
                    d.weapon_item_id.to_string(),
                    d.health_points.to_string(),
                    d.mana_points.to_string(),
                    d.strength.to_string(),
                    d.agility.to_string(),
                    d.wisdom.to_string(),
                    d.constitution.to_string(),
                    d.to_dodge.to_string(),
                    d.to_hit.to_string(),
                    d.attack.to_string(),
                    d.defense.to_string(),
                    d.magical_strength.to_string(),
                    d.modification_budget.to_string(),
                    d.weapon_proc.to_string(),
                    d.req_strength.to_string(),
                    d.req_agility.to_string(),
                    d.req_wisdom.to_string(),
                    d.req_constitution.to_string(),
                    d.map_coordinate_x.to_string(),
                    d.map_coordinate_y.to_string(),
                    d.ground_item_object_id.to_string(),
                    hex_bytes(&d.ground_item_object_id_padding),
                ]
            })
            .collect(),
        draw_items_weapon_indices: (0..n_dw).collect(),
        draw_items_heal: map
            .draw_items_heal
            .iter()
            .map(|d| {
                vec![
                    d.name.clone(),
                    d.description.clone(),
                    d.base_price.to_string(),
                    d.heal_item_id.to_string(),
                    d.health_points.to_string(),
                    d.mana_points.to_string(),
                    d.restore_full_health.to_string(),
                    d.restore_full_mana.to_string(),
                    d.poison_heal.to_string(),
                    d.cures_paralysis.to_string(),
                    d.polimorph_heal.to_string(),
                    d.reserved_0xf9.to_string(),
                    d.stock_instance_count.to_string(),
                    d.map_coordinate_x.to_string(),
                    d.map_coordinate_y.to_string(),
                    d.ground_item_object_id.to_string(),
                    hex_bytes(&d.ground_item_object_id_padding),
                ]
            })
            .collect(),
        draw_items_heal_indices: (0..n_dh).collect(),
        draw_items_edit: map
            .draw_items_edit
            .iter()
            .map(|d| {
                vec![
                    d.name.clone(),
                    d.description.clone(),
                    d.base_price.to_string(),
                    d.edit_item_id.to_string(),
                    d.health_points.to_string(),
                    d.mana_points.to_string(),
                    d.strength.to_string(),
                    d.agility.to_string(),
                    d.wisdom.to_string(),
                    d.constitution.to_string(),
                    d.to_dodge.to_string(),
                    d.to_hit.to_string(),
                    d.offense.to_string(),
                    d.defense.to_string(),
                    d.magical_power.to_string(),
                    d.modification_cost.to_string(),
                    d.reserved_0x108.to_string(),
                    d.modifies_item.to_string(),
                    d.additional_effect.to_string(),
                    d.map_coordinate_x.to_string(),
                    d.map_coordinate_y.to_string(),
                    d.ground_item_object_id.to_string(),
                    hex_bytes(&d.ground_item_object_id_padding),
                ]
            })
            .collect(),
        draw_items_edit_indices: (0..n_de).collect(),
        draw_items_misc: map
            .draw_items_misc
            .iter()
            .map(|d| {
                vec![
                    d.name.clone(),
                    d.description.clone(),
                    d.base_price.to_string(),
                    d.rune_mark_x.to_string(),
                    d.rune_mark_y.to_string(),
                    d.rune_mark_map_id.to_string(),
                    d.unassigned_word.to_string(),
                    d.misc_item_id.to_string(),
                    d.map_coordinate_x.to_string(),
                    d.map_coordinate_y.to_string(),
                    d.ground_item_object_id.to_string(),
                    hex_bytes(&d.ground_item_object_id_padding),
                ]
            })
            .collect(),
        draw_items_misc_indices: (0..n_dm).collect(),
        draw_items_event: map
            .draw_items_event
            .iter()
            .map(|d| {
                vec![
                    d.name.clone(),
                    d.description.clone(),
                    d.base_price.to_string(),
                    d.event_item_id.to_string(),
                    d.map_coordinate_x.to_string(),
                    d.map_coordinate_y.to_string(),
                    d.ground_item_object_id.to_string(),
                    hex_bytes(&d.ground_item_object_id_padding),
                ]
            })
            .collect(),
        draw_items_event_indices: (0..n_dev).collect(),
        pending_placements: pending_placement_rows(&map.extra_objects_trailer.records),
        pending_placements_indices: (0..map.extra_objects_trailer.records.len()).collect(),
    }
}

/// Turn the map preview on and kick off the async map/tileset load for the
/// selected map. Shared by the Maps section's `TogglePreview` and the Saved
/// Viewport section's Map sub-tab.
fn start_map_preview(
    state: &mut SaveFileViewerState,
    game_path: Option<std::path::PathBuf>,
) -> Task<Message> {
    state.show_preview = true;

    state.show_preview = true;
    let map_idx = match state.selected_map {
        Some(i) => i,
        None => return Task::none(),
    };
    let map = match state.save_file.as_ref() {
        Some(sf) => sf.maps.get(map_idx),
        None => return Task::none(),
    };
    let map = match map {
        Some(m) => m,
        None => return Task::none(),
    };
    let map_id = map.map_id;

    // Try to get game path from workspace
    let Some(ref gp) = game_path else {
        // No game path set — can't load maps; leave preview in loading state
        return Task::none();
    };

    // Kick off async map file loading
    let gp = gp.clone();

    iced::Task::perform(
        async move {
            let stem = crate::editors::map_editor::resolve_map_filename(map_id as i32, &gp);
            let stem = match stem {
                Some(s) => s,
                None => return Err(format!("No map filename for map_id {}", map_id)),
            };
            let map_path = gp.join("Map").join(&stem).with_extension("map");
            let file = std::fs::File::open(&map_path)
                .map_err(|e| format!("Failed to open {:?}: {}", map_path, e))?;
            let mut reader = std::io::BufReader::new(file);
            let map_data = dispel_core::map::read_map_data(&mut reader)
                .map_err(|e| format!("Failed to parse map: {}", e))?;
            let diagonal = map_data.model.tiled_map_width + map_data.model.tiled_map_height;

            Ok(
                crate::editors::save_file_viewer::message::MapPreviewLoaded {
                    map_data: std::sync::Arc::new(map_data),
                    diagonal,
                    map_stem: stem,
                },
            )
        },
        move |result| {
            Message::save_file_viewer(
                crate::editors::save_file_viewer::message::SaveFileViewerMessage::MapPreviewLoaded(
                    map_idx, result,
                ),
            )
        },
    )
}

pub fn handle(msg: SaveFileViewerMessage, app: &mut App) -> Task<Message> {
    // A load result carries its tab id so it still reaches the originating
    // viewer if another tab became active while the async read was running.
    let tab_id = match &msg {
        SaveFileViewerMessage::Loaded(id, _) => *id,
        _ => match app.state.workspace.active() {
            Some(t) => t.id,
            None => return Task::none(),
        },
    };

    let state = match app.state.editors.save_file_viewers.get_mut(&tab_id) {
        Some(s) => s,
        None => return Task::none(),
    };

    let mut mark_dirty = false;
    let mut clear_dirty = false;
    let task = match msg {
        SaveFileViewerMessage::SelectViewportSubView(sub_view) => {
            state.viewport_sub_view = sub_view;
            if sub_view == ViewportSubView::Map {
                if state.show_preview {
                    Task::none()
                } else {
                    start_map_preview(state, app.state.workspace.game_path.clone())
                }
            } else {
                state.show_preview = false;
                state.map_preview = None;
                Task::none()
            }
        }
        SaveFileViewerMessage::SelectSection(section) => {
            if state.active_section == SaveFileSection::SavedViewport
                && section != SaveFileSection::SavedViewport
            {
                state.show_preview = false;
                state.map_preview = None;
                state.viewport_sub_view = ViewportSubView::Detail;
            }
            state.active_section = section;
            if section == SaveFileSection::SavedViewport {
                let active_map_index = state.save_file.as_ref().and_then(|save| {
                    save.maps
                        .iter()
                        .position(|map| map.map_id == save.post_maps.current_allmap_id)
                });
                let Some(map_idx) = active_map_index else {
                    return Task::done(Message::System(crate::message::SystemMessage::ShowError(
                        "The active map is not present in this save file.".to_string(),
                    )));
                };
                state.selected_map = Some(map_idx);
                state.show_preview = false;
                state.map_preview = None;
                state.viewport_sub_view = ViewportSubView::Map;
                return Task::done(Message::save_file_viewer(
                    SaveFileViewerMessage::TogglePreview,
                ));
            }
            Task::none()
        }
        SaveFileViewerMessage::SelectCategory(cat) => {
            state.inventory_category = Some(cat);
            Task::none()
        }
        SaveFileViewerMessage::SelectSlotKind(kind) => {
            state.slot_kind = Some(kind);
            Task::none()
        }
        SaveFileViewerMessage::ToggleSlotGrid(kind) => {
            if !state.slot_grid_expanded.remove(&kind) {
                state.slot_grid_expanded.insert(kind);
            }
            Task::none()
        }
        SaveFileViewerMessage::SelectPostEventKind(kind) => {
            set_active_post_event_kind(state, kind);
            Task::none()
        }
        SaveFileViewerMessage::SelectInventorySubView(sub) => {
            state.inventory_sub_view = sub;
            Task::none()
        }
        SaveFileViewerMessage::SelectRuntimeSubView(sub) => {
            state.runtime_sub_view = sub;
            Task::none()
        }
        // Per-keystroke runtime scalar edit, applied immediately (same idiom
        // as `StatFieldChanged`).
        SaveFileViewerMessage::RuntimeFieldChanged { field, value } => {
            let outcome = match state.save_file.as_mut() {
                Some(save) => {
                    let old = crate::editors::save_file_viewer::runtime_fields::get_runtime_field(
                        &save.character_state,
                        &field,
                    )
                    .unwrap_or_default();
                    if old == value {
                        None
                    } else {
                        Some(
                            crate::editors::save_file_viewer::runtime_fields::set_runtime_field(
                                &mut save.character_state,
                                &field,
                                &value,
                            )
                            .map(|_| old),
                        )
                    }
                }
                None => {
                    state.status_msg = Some("Nothing loaded.".into());
                    return Task::none();
                }
            };
            finish_field_edit(
                state,
                outcome,
                0,
                field.clone(),
                value.clone(),
                &mut mark_dirty,
                None,
            );
            Task::none()
        }
        // Per-keystroke overview field edit, applied immediately (same idiom
        // as `StatFieldChanged`).
        SaveFileViewerMessage::OverviewFieldChanged { field, value } => {
            let outcome = match state.save_file.as_mut() {
                Some(save) => {
                    let old = crate::editors::save_file_viewer::overview_fields::get(save, &field)
                        .unwrap_or_default();
                    if old == value {
                        None
                    } else {
                        Some(
                            crate::editors::save_file_viewer::overview_fields::set(
                                save, &field, &value,
                            )
                            .map(|_| old),
                        )
                    }
                }
                None => {
                    state.status_msg = Some("Nothing loaded.".into());
                    return Task::none();
                }
            };
            finish_field_edit(
                state,
                outcome,
                0,
                field.clone(),
                value.clone(),
                &mut mark_dirty,
                None,
            );
            Task::none()
        }
        // Per-keystroke viewport scalar edit (same idiom as `StatFieldChanged`).
        SaveFileViewerMessage::ViewportScalarChanged { field, value } => {
            let outcome = match state.save_file.as_mut() {
                Some(save) => {
                    let old = crate::editors::save_file_viewer::viewport_fields::get(
                        &save.map_viewport_state,
                        &field,
                    )
                    .unwrap_or_default();
                    if old == value {
                        None
                    } else {
                        Some(
                            crate::editors::save_file_viewer::viewport_fields::set(
                                &mut save.map_viewport_state,
                                &field,
                                &value,
                            )
                            .map(|_| old),
                        )
                    }
                }
                None => {
                    state.status_msg = Some("Nothing loaded.".into());
                    return Task::none();
                }
            };
            finish_field_edit(
                state,
                outcome,
                0,
                field.clone(),
                value.clone(),
                &mut mark_dirty,
                None,
            );
            Task::none()
        }
        // Per-keystroke boundary-tile edit (same idiom as `SlotFieldChanged`).
        SaveFileViewerMessage::ViewportBoundaryChanged {
            index,
            field,
            value,
        } => {
            let outcome = match state.save_file.as_mut() {
                Some(save) => {
                    let old = save
                        .map_viewport_state
                        .camera_boundary_tiles
                        .get(index)
                        .and_then(|t| {
                            crate::editors::save_file_viewer::viewport_fields::get_boundary(
                                t, &field,
                            )
                        })
                        .unwrap_or_default();
                    if old == value {
                        None
                    } else {
                        Some(
                            crate::editors::save_file_viewer::viewport_fields::set_boundary(
                                &mut save.map_viewport_state,
                                index,
                                &field,
                                &value,
                            )
                            .map(|_| old),
                        )
                    }
                }
                None => {
                    state.status_msg = Some("Nothing loaded.".into());
                    return Task::none();
                }
            };
            finish_field_edit(
                state,
                outcome,
                index,
                crate::editors::save_file_viewer::viewport_fields::boundary_history_field(
                    index, &field,
                ),
                value.clone(),
                &mut mark_dirty,
                None,
            );
            Task::none()
        }
        // Per-keystroke party-member field edit (same idiom as `SlotFieldChanged`).
        // Per-keystroke waypoint field edit, applied immediately (same idiom
        // as `SlotFieldChanged`).
        SaveFileViewerMessage::SelectPartySubView(sub) => {
            state.party_sub_view = sub;
            Task::none()
        }
        SaveFileViewerMessage::SelectJournalSection(section) => {
            state.journal_section = section;
            state.journal_show_header = false;
            state.selected_journal_entry = None;
            Task::none()
        }
        SaveFileViewerMessage::ShowJournalHeader => {
            state.journal_show_header = true;
            Task::none()
        }
        // Per-keystroke journal-header edit (same idiom as `ViewportScalarChanged`).
        SaveFileViewerMessage::JournalHeaderFieldChanged { field, value } => {
            let outcome = match state.save_file.as_mut() {
                Some(save) => {
                    let old = crate::editors::save_file_viewer::journal_header_fields::get(
                        &save.journal.header,
                        &field,
                    )
                    .unwrap_or_default();
                    if old == value {
                        None
                    } else {
                        Some(
                            crate::editors::save_file_viewer::journal_header_fields::set(
                                &mut save.journal.header,
                                &field,
                                &value,
                            )
                            .map(|_| old),
                        )
                    }
                }
                None => {
                    state.status_msg = Some("Nothing loaded.".into());
                    return Task::none();
                }
            };
            finish_field_edit(
                state,
                outcome,
                0,
                field.clone(),
                value.clone(),
                &mut mark_dirty,
                None,
            );
            Task::none()
        }
        SaveFileViewerMessage::SelectMap(index) => {
            use crate::editors::save_file_viewer::state::MapsTableKind;
            // Clear preview if switching to a different map while preview is open
            if state.selected_map != Some(index) {
                state.show_preview = false;
                state.map_preview = None;
                state.show_map_trailer = false;
            }
            state.selected_map = Some(index);
            state.selected_entity_kind = MapsTableKind::Monsters;
            Task::none()
        }
        SaveFileViewerMessage::SelectEntityKind(kind) => {
            state.selected_entity_kind = kind;
            state.show_map_trailer = false;
            state.resizing = None;
            Task::none()
        }
        SaveFileViewerMessage::ShowMapTrailer => {
            state.show_map_trailer = true;
            state.show_preview = false;
            state.map_preview = None;
            Task::none()
        }
        // Per-keystroke trailer-header edit (same idiom as `ViewportScalarChanged`).
        SaveFileViewerMessage::MapTrailerFieldChanged { field, value } => {
            let Some(map_idx) = state.selected_map else {
                state.status_msg = Some("Select a map first.".into());
                return Task::none();
            };
            let history = crate::editors::save_file_viewer::map_fields::trailer_history_field(
                map_idx, &field,
            );
            let outcome = match state.save_file.as_mut() {
                Some(save) => match save.maps.get_mut(map_idx) {
                    Some(map) => {
                        let old = crate::editors::save_file_viewer::map_fields::get_trailer_field(
                            map, &field,
                        )
                        .unwrap_or_default();
                        if old == value {
                            None
                        } else {
                            Some(
                                crate::editors::save_file_viewer::map_fields::set_trailer_field(
                                    map, &field, &value,
                                )
                                .map(|_| old),
                            )
                        }
                    }
                    None => {
                        state.status_msg = Some(format!("No map at index {map_idx}."));
                        return Task::none();
                    }
                },
                None => {
                    state.status_msg = Some("Nothing loaded.".into());
                    return Task::none();
                }
            };
            finish_field_edit(
                state,
                outcome,
                map_idx,
                history,
                value.clone(),
                &mut mark_dirty,
                None,
            );
            Task::none()
        }
        SaveFileViewerMessage::TogglePreview => {
            state.show_map_trailer = false;
            if state.show_preview {
                // Switching back to tables: drop preview state
                state.show_preview = false;
                state.map_preview = None;
                Task::none()
            } else {
                start_map_preview(state, app.state.workspace.game_path.clone())
            }
        }
        SaveFileViewerMessage::MapPreviewLoaded(map_idx, result) => {
            if state.selected_map != Some(map_idx) {
                // Map was switched while loading — discard
                return Task::none();
            }
            let loaded = match result {
                Ok(l) => l,
                Err(e) => {
                    state.show_preview = false;
                    state.map_preview = None;
                    return Task::done(Message::System(crate::message::SystemMessage::ShowError(
                        format!("Failed to load map preview: {}", e),
                    )));
                }
            };

            let game_path = app.state.workspace.game_path.clone();

            // The 500-cell cache is the active map's viewport. Other map
            // sections remain renderable, but do not receive this overlay.
            let saved_viewport_cells = state
                .save_file
                .as_ref()
                .filter(|save| {
                    save.maps
                        .get(map_idx)
                        .is_some_and(|map| map.map_id == save.post_maps.current_allmap_id)
                })
                .map(|save| save.map_viewport_state.cells.clone())
                .unwrap_or_default();

            use crate::components::map_render::MapViewState;
            use crate::editors::map_editor::message::MapDataHandle;
            use crate::editors::save_file_viewer::map_preview::state::{
                MapPreviewLoading, MapPreviewState, PreviewEntity,
            };
            let mut preview_state = MapPreviewState {
                map_data: Some(MapDataHandle(loaded.map_data.clone())),
                diagonal: loaded.diagonal,
                game_path: game_path.clone(),
                view: MapViewState::default(),
                loading: MapPreviewLoading::Loaded,
                entity_markers: Vec::new(),
                saved_viewport_cells,
                show_saved_viewport: true,
                gtl_handles: std::collections::HashMap::new(),
                btl_handles: std::collections::HashMap::new(),
                tiles_ready: false,
                map_stem: Some(loaded.map_stem.clone()),
                entity_sprites: Vec::new(),
                sprites_ready: false,
                internal_sprites: Vec::new(),
                selected_marker: None,
            };

            // Centre the map at 100% zoom, mirroring the map editor's load
            // behaviour. Uses the last known canvas size (defaults to 1200×800
            // until the cursor moves over the canvas).
            if let Some(map_handle) = &preview_state.map_data {
                let model = &map_handle.0.model;
                let diagonal = model.tiled_map_width + model.tiled_map_height;
                let (cx, cy) = dispel_core::map::types::convert_map_coords_to_image_coords(
                    model.tiled_map_width / 2,
                    model.tiled_map_height / 2,
                    diagonal,
                );
                let vp_w = preview_state.view.last_canvas_w;
                let vp_h = preview_state.view.last_canvas_h;
                preview_state.view.zoom = 1.0;
                preview_state.view.pan_x = vp_w / 2.0 - cx as f32;
                preview_state.view.pan_y = vp_h / 2.0 - cy as f32;
                preview_state.view.tile_layer_cache.clear();
            }

            state.map_preview = Some(preview_state);

            // Build entity markers from save file data (synchronous)
            if let Some(sf) = state.save_file.as_ref()
                && let Some(map_data) = &sf.maps.get(map_idx)
            {
                let mut entities = Vec::new();
                /// Safe cast: u32 → i32, clamps to i32 range and warns on overflow.
                fn to_tile(v: u32) -> i32 {
                    if v > i32::MAX as u32 {
                        eprintln!("WARN: tile coordinate {} exceeds i32 range", v);
                        0
                    } else {
                        v as i32
                    }
                }

                // Monsters
                for m in &map_data.monsters {
                    let x = to_tile(m.current_position_x as u32);
                    let y = to_tile(m.current_position_y as u32);
                    if x != 0 || y != 0 {
                        entities.push(PreviewEntity {
                            kind: EntityKind::Monster,
                            label: m.name.clone(),
                            tile_x: x,
                            tile_y: y,
                            confirmed: false,
                            db_id: Some(m.monster_db_id as i32),
                            is_dead: m.hp_current == 0,
                            look_direction: 0,
                        });
                    }
                }
                // NPCs — the save record stores the current map-cell position.
                for n in &map_data.npcs {
                    let nx = to_tile(n.current_position_x as u32);
                    let ny = to_tile(n.current_position_y as u32);
                    if nx != 0 || ny != 0 {
                        entities.push(PreviewEntity {
                            kind: EntityKind::Npc,
                            label: n.name.clone(),
                            tile_x: nx,
                            tile_y: ny,
                            confirmed: true,
                            db_id: Some(n.npc_ini_id as i32),
                            is_dead: false,
                            look_direction: n.waypoint1_facing_direction as u8,
                        });
                    }
                }
                // Extra objects — use map_x/map_y, which structurally map to
                // ExtraRef.map_x/map_y (both appear right after name + type byte
                // in their respective struct layouts).  Keep confirmed:false
                // pending empirical verification against real save files.
                for e in &map_data.extra_objects {
                    let x = to_tile(e.map_x);
                    let y = to_tile(e.map_y);
                    if x != 0 || y != 0 {
                        entities.push(PreviewEntity {
                            kind: EntityKind::Extra,
                            label: e.object_name.clone(),
                            tile_x: x,
                            tile_y: y,
                            confirmed: false,
                            db_id: Some(e.extra_definition_id as i32),
                            is_dead: false,
                            look_direction: 0,
                        });
                    }
                }
                // Draw items — map_coordinate_x/y per type (HIGH confidence)
                for d in &map_data.draw_items_weapon {
                    let x = to_tile(d.map_coordinate_x);
                    let y = to_tile(d.map_coordinate_y);
                    if x != 0 || y != 0 {
                        entities.push(PreviewEntity {
                            kind: EntityKind::DrawItem,
                            label: d.name.clone(),
                            tile_x: x,
                            tile_y: y,
                            confirmed: true,
                            db_id: None,
                            is_dead: false,
                            look_direction: 0,
                        });
                    }
                }
                for d in &map_data.draw_items_heal {
                    let x = to_tile(d.map_coordinate_x);
                    let y = to_tile(d.map_coordinate_y);
                    if x != 0 || y != 0 {
                        entities.push(PreviewEntity {
                            kind: EntityKind::DrawItem,
                            label: d.name.clone(),
                            tile_x: x,
                            tile_y: y,
                            confirmed: true,
                            db_id: None,
                            is_dead: false,
                            look_direction: 0,
                        });
                    }
                }
                for d in &map_data.draw_items_edit {
                    let x = to_tile(d.map_coordinate_x);
                    let y = to_tile(d.map_coordinate_y);
                    if x != 0 || y != 0 {
                        entities.push(PreviewEntity {
                            kind: EntityKind::DrawItem,
                            label: d.name.clone(),
                            tile_x: x,
                            tile_y: y,
                            confirmed: true,
                            db_id: None,
                            is_dead: false,
                            look_direction: 0,
                        });
                    }
                }
                for d in &map_data.draw_items_misc {
                    let x = to_tile(d.map_coordinate_x);
                    let y = to_tile(d.map_coordinate_y);
                    if x != 0 || y != 0 {
                        entities.push(PreviewEntity {
                            kind: EntityKind::DrawItem,
                            label: d.name.clone(),
                            tile_x: x,
                            tile_y: y,
                            confirmed: true,
                            db_id: None,
                            is_dead: false,
                            look_direction: 0,
                        });
                    }
                }
                for d in &map_data.draw_items_event {
                    let x = to_tile(d.map_coordinate_x);
                    let y = to_tile(d.map_coordinate_y);
                    if x != 0 || y != 0 {
                        entities.push(PreviewEntity {
                            kind: EntityKind::DrawItem,
                            label: d.name.clone(),
                            tile_x: x,
                            tile_y: y,
                            confirmed: true,
                            db_id: None,
                            is_dead: false,
                            look_direction: 0,
                        });
                    }
                }
                if let Some(preview) = state.map_preview.as_mut() {
                    preview.entity_markers = entities;
                }
            }

            // Derive gtl/btl paths and kick off async tileset decoding
            let map_path = match game_path {
                Some(ref gp) => gp.join("Map").join(&loaded.map_stem).with_extension("map"),
                None => return Task::none(),
            };
            let gtl_path = map_path.with_extension("gtl");
            let btl_path = map_path.with_extension("btl");

            use std::collections::HashMap;
            use std::collections::HashSet;

            // Include building tile IDs (from tiled_infos) in btl decode set.
            // Without this, buildings in the interlaced pass have no textures.
            let gtl_ids: HashSet<i32> = loaded.map_data.gtl_tiles.values().copied().collect();
            let btl_ids: HashSet<i32> = loaded
                .map_data
                .btl_tiles
                .values()
                .copied()
                .chain(
                    loaded
                        .map_data
                        .tiled_infos
                        .iter()
                        .flat_map(|t| t.ids.iter().map(|&id| id.unsigned_abs() as i32)),
                )
                .filter(|&id| id > 0)
                .collect();

            let tile_task = iced::Task::perform(
                async move {
                    use crate::components::map_render::decode_tileset_file;
                    use iced::widget::image::Handle;

                    let gtl_raw = decode_tileset_file(&gtl_path, &gtl_ids).unwrap_or_default();
                    let btl_raw = decode_tileset_file(&btl_path, &btl_ids).unwrap_or_default();

                    let gtl: HashMap<i32, Handle> = gtl_raw
                        .into_iter()
                        .map(|(id, px)| (id, Handle::from_rgba(62, 32, px)))
                        .collect();
                    let btl: HashMap<i32, Handle> = btl_raw
                        .into_iter()
                        .map(|(id, px)| (id, Handle::from_rgba(62, 32, px)))
                        .collect();

                    // Decode internal sprites from the .map file (thrones, decor, etc.)
                    let internal_sprites = match std::fs::File::open(&map_path) {
                        Ok(file) => {
                            let mut reader = std::io::BufReader::new(file);
                            crate::components::map_render::decode::decode_internal_sprites(
                                &mut reader,
                                &loaded.map_data,
                            )
                        }
                        Err(_) => Vec::new(),
                    };

                    crate::editors::save_file_viewer::message::MapPreviewTiles {
                        gtl,
                        btl,
                        internal_sprites,
                    }
                },
                move |tiles| {
                    Message::save_file_viewer(
                        crate::editors::save_file_viewer::message::SaveFileViewerMessage::MapPreviewTilesReady(map_idx, Ok(tiles)),
                    )
                },
            );

            // Start async entity sprite loading (parallel to tile decoding)
            let gp_for_sprites = match &game_path {
                Some(gp) => gp.clone(),
                None => return tile_task,
            };
            let entity_markers = state
                .map_preview
                .as_ref()
                .map(|p| p.entity_markers.clone())
                .unwrap_or_default();
            let sprite_task = iced::Task::perform(
                async move { load_preview_sprites(gp_for_sprites, entity_markers).await },
                move |result| {
                    Message::save_file_viewer(
                        crate::editors::save_file_viewer::message::SaveFileViewerMessage::PreviewSpritesReady(map_idx, result),
                    )
                },
            );

            Task::batch([tile_task, sprite_task])
        }
        SaveFileViewerMessage::MapPreviewTilesReady(map_idx, result) => {
            if state.selected_map != Some(map_idx) {
                return Task::none();
            }
            let tiles = match result {
                Ok(t) => t,
                Err(_) => return Task::none(),
            };
            if let Some(preview) = state.map_preview.as_mut() {
                preview.gtl_handles = tiles.gtl;
                preview.btl_handles = tiles.btl;
                preview.internal_sprites = tiles.internal_sprites;
                preview.tiles_ready = true;
                // Force re-cache — tile cache was populated while tiles_ready was false
                preview.view.tile_layer_cache.clear();
            }
            Task::none()
        }
        SaveFileViewerMessage::PreviewSpritesReady(map_idx, result) => {
            if state.selected_map != Some(map_idx) {
                return Task::none();
            }
            let loaded = match result {
                Ok(l) => l,
                Err(_) => return Task::none(),
            };
            if let Some(preview) = state.map_preview.as_mut() {
                preview.entity_sprites = loaded.sprites;
                preview.sprites_ready = true;
                // Force tile layer to re-cache with sprites
                preview.view.tile_layer_cache.clear();
            }
            Task::none()
        }
        // Per-keystroke field edit of the selected map-table row (same idiom
        // as `InventoryFieldChanged`).
        // Per-keystroke edit of a field on the selected row of any viewer
        // table, applied immediately (same idiom as `StatFieldChanged`).
        SaveFileViewerMessage::TableFieldChanged { key, field, value } => {
            let Some(idx) = table_state_ref(state, key).and_then(|ts| ts.selected_orig) else {
                return Task::none();
            };
            let outcome = match state.save_file.as_mut() {
                Some(save) => {
                    let old = row_edit::row_get(save, key, idx, &field);
                    if old == value {
                        None
                    } else {
                        Some(row_edit::row_set(save, key, idx, &field, &value).map(|_| old))
                    }
                }
                None => {
                    state.status_msg = Some("Nothing loaded.".into());
                    return Task::none();
                }
            };
            let applied = matches!(outcome, Some(Ok(_)));
            finish_field_edit(
                state,
                outcome,
                idx,
                row_edit::row_history_field(key, idx, &field),
                value.clone(),
                &mut mark_dirty,
                None,
            );
            if applied {
                row_edit::row_rebuild(state, key);
            }
            Task::none()
        }
        SaveFileViewerMessage::TableSelect { key, visible_idx } => {
            let orig = filtered_indices_for(state, key).and_then(|i| i.get(visible_idx).copied());
            if let Some(ts) = table_state_mut(state, key) {
                ts.selected_orig = orig;
            }
            if let Some(kind) = PostEventTableKind::from_table_key(key) {
                set_active_post_event_kind(state, kind);
            }
            // Row select opens the inspector aside, like `select_row` in the
            // standard spreadsheet editors.
            state.open_inspector();
            Task::none()
        }
        SaveFileViewerMessage::TableSort { key, col } => {
            let Some(ts) = table_state_mut(state, key) else {
                return Task::none();
            };
            if ts.sort_column == Some(col) {
                ts.sort_ascending = !ts.sort_ascending;
            } else {
                ts.sort_column = Some(col);
                ts.sort_ascending = true;
            }
            let ascending = ts.sort_ascending;
            if let Some((rows, indices)) = table_rows_indices_mut(state, key) {
                indices.sort_by(|&a, &b| compare_cells(rows, a, b, col, ascending));
            }
            Task::none()
        }
        SaveFileViewerMessage::TableStartResize { key, col } => {
            let drag = try_begin_column_resize(state, key, col);
            state.resizing = drag;
            Task::none()
        }
        SaveFileViewerMessage::TableResetColumnWidth { key, col } => {
            auto_size_column_by_key(state, key, col);
            Task::none()
        }
        SaveFileViewerMessage::TableScroll { key, x, y, .. } => {
            if let Some(ts) = table_state_mut(state, key) {
                ts.table_state.scroll_offset = iced::Vector::new(x, y);
            }
            Task::none()
        }
        SaveFileViewerMessage::TableResizeCursor(x) => {
            apply_resize_cursor(state, x);
            Task::none()
        }
        SaveFileViewerMessage::TableEndResize => {
            state.resizing = None;
            Task::none()
        }
        // Per-keystroke field edit of the selected event row.
        // Per-keystroke edit of the selected-spell UI index (spell-bar
        // position), like the post-event shake scalars.
        SaveFileViewerMessage::SelectedSpellUiIndexChanged { value } => {
            let outcome = match state.save_file.as_mut() {
                Some(save) => {
                    let old = spell_fields::get_ui_index(&save.character_identity);
                    if old == value {
                        None
                    } else {
                        Some(
                            spell_fields::set_ui_index(&mut save.character_identity, &value)
                                .map(|_| old),
                        )
                    }
                }
                None => {
                    state.status_msg = Some("Nothing loaded.".into());
                    return Task::none();
                }
            };
            finish_field_edit(
                state,
                outcome,
                0,
                spell_fields::ui_history_field(),
                value.clone(),
                &mut mark_dirty,
                None,
            );
            Task::none()
        }
        // Per-keystroke edit of the selected spell slot's learned flag.
        // Per-keystroke field edit of the selected journal-entry row.
        SaveFileViewerMessage::ExportCsv(key) => {
            let Some((headers, rows)) = resolve_csv_export_data(state, key) else {
                return Task::none();
            };
            let default_name = csv_default_filename(key);
            iced::Task::perform(
                async move {
                    let mut wtr = csv::Writer::from_writer(Vec::new());
                    wtr.write_record(&headers).map_err(|e| e.to_string())?;
                    for row in &rows {
                        wtr.write_record(row).map_err(|e| e.to_string())?;
                    }
                    let bytes = wtr.into_inner().map_err(|e| e.to_string())?;

                    let handle = rfd::AsyncFileDialog::new()
                        .set_file_name(&default_name)
                        .add_filter("CSV", &["csv"])
                        .save_file()
                        .await;
                    match handle {
                        Some(h) => {
                            let path = h.path().to_path_buf();
                            tokio::fs::write(&path, &bytes)
                                .await
                                .map(|_| path)
                                .map_err(|e| e.to_string())
                        }
                        None => Err("cancelled".to_string()),
                    }
                },
                move |result| Message::save_file_viewer(SaveFileViewerMessage::CsvExported(result)),
            )
        }
        SaveFileViewerMessage::Load(path) => {
            // Load is handled by app.rs::open_file_in_workspace via Task::perform
            state.file_path = Some(path);
            state.loading = true;
            Task::none()
        }
        SaveFileViewerMessage::Save => {
            if state.loading {
                state.status_msg = Some("Load already in progress.".into());
                return Task::none();
            }
            let Some(save) = state.save_file.clone() else {
                state.status_msg = Some("Nothing loaded to save.".into());
                return Task::none();
            };
            let Some(path) = state.file_path.clone() else {
                state.status_msg = Some("No file path for this save.".into());
                return Task::none();
            };
            state.status_msg = Some(format!("Saving {}…", path.display()));
            Task::perform(
                async move { dispel_core::references::save_file::save_to_disk(&path, &save) },
                |result| {
                    Message::save_file_viewer(SaveFileViewerMessage::Saved(
                        result.map_err(|e| e.to_string()),
                    ))
                },
            )
        }
        SaveFileViewerMessage::Saved(result) => {
            state.status_msg = Some(match &result {
                Ok(()) => "Save written (previous file kept as <name>.sav.bak).".to_string(),
                Err(e) => format!("Save failed: {e}"),
            });
            if result.is_ok() {
                clear_dirty = true;
            }
            Task::none()
        }
        // Spreadsheet idiom (same as the standard editors' `FieldChanged`):
        // the input applies per keystroke — validate, apply, record history.
        // Invalid input leaves the model unchanged, so the controlled
        // `text_input` snaps back to the stored value.
        SaveFileViewerMessage::StatFieldChanged { field, value } => {
            let outcome = match state.save_file.as_mut() {
                Some(save) => {
                    let old =
                        edit_fields::get_stat_field(&save.character, &field).unwrap_or_default();
                    if old == value {
                        None
                    } else {
                        Some(
                            edit_fields::set_stat_field(&mut save.character, &field, &value)
                                .map(|_| old),
                        )
                    }
                }
                None => {
                    state.status_msg = Some("Nothing loaded.".into());
                    return Task::none();
                }
            };
            finish_field_edit(
                state,
                outcome,
                0,
                field.clone(),
                value.clone(),
                &mut mark_dirty,
                None,
            );
            Task::none()
        }
        // Per-keystroke field edit of the selected inventory item, applying
        // immediately like the standard editors (see `StatFieldChanged`).
        SaveFileViewerMessage::InventoryAddItem(cat) => {
            let envelope = state.save_file.as_mut().and_then(|save| {
                let idx = inventory_fields::push_default_item(&mut save.inventory, cat);
                inventory_fields::item_envelope(&save.inventory, cat, idx)
            });
            let Some(data) = envelope else {
                state.status_msg = Some("Nothing loaded.".into());
                return Task::none();
            };
            let idx =
                inventory_fields::item_count(&state.save_file.as_ref().unwrap().inventory, cat) - 1;
            state.edit_history.push(EditAction::RecordAdd {
                record_idx: idx,
                data,
            });
            state.rebuild_inventory_caches();
            state.status_msg = Some(format!("Added {cat:?} item #{idx}."));
            mark_dirty = true;
            Task::none()
        }
        SaveFileViewerMessage::InventoryRemoveSelected(cat) => {
            let selected = state
                .inventory_table_states
                .get(&cat)
                .and_then(|t| t.selected_orig);
            let Some(idx) = selected else {
                state.status_msg = Some("Select a row in the table first.".into());
                return Task::none();
            };
            let removed = state
                .save_file
                .as_mut()
                .and_then(|s| inventory_fields::remove_item(&mut s.inventory, cat, idx));
            match removed {
                Some(data) => {
                    state.edit_history.push(EditAction::RecordRemove {
                        record_idx: idx,
                        data,
                    });
                    state.rebuild_inventory_caches();
                    if let Some(ts) = state.inventory_table_states.get_mut(&cat) {
                        ts.selected_orig = None;
                    }
                    state.status_msg = Some(format!("Removed {cat:?} item #{idx}."));
                    mark_dirty = true;
                }
                None => {
                    state.status_msg = Some(format!("No {cat:?} item at index {idx}."));
                }
            }
            Task::none()
        }
        // Per-keystroke field edit of the selected placement grid cell
        // (same idiom as `StatFieldChanged`).
        // Post-event scalars (screen shake) apply per keystroke, like
        // `StatFieldChanged`.
        SaveFileViewerMessage::PostEventScalarChanged { field, value } => {
            let outcome = match state.save_file.as_mut() {
                Some(save) => {
                    let old = post_event_fields::get_scalar(&save.post_events, &field)
                        .unwrap_or_default();
                    if old == value {
                        None
                    } else {
                        Some(
                            post_event_fields::set_scalar(&mut save.post_events, &field, &value)
                                .map(|_| old),
                        )
                    }
                }
                None => {
                    state.status_msg = Some("Nothing loaded.".into());
                    return Task::none();
                }
            };
            finish_field_edit(
                state,
                outcome,
                0,
                post_event_fields::scalar_history_field(&field),
                value.clone(),
                &mut mark_dirty,
                None,
            );
            Task::none()
        }
        // Per-keystroke field edit of the selected post-event table row
        // (same idiom as `StatFieldChanged`).
        // Arrow / Home / End row navigation, routed from the global keyboard
        // subscription through the catalog's `sheet` entry (same mechanism as
        // the standard spreadsheet editors).
        SaveFileViewerMessage::Spreadsheet(sm) => {
            use crate::view::editor::SpreadsheetMessage as SM;
            match sm {
                SM::NavigateUp => navigate_table_selection(state, -1),
                SM::NavigateDown => navigate_table_selection(state, 1),
                SM::NavigateTop => navigate_table_selection(state, isize::MIN),
                SM::NavigateBottom => navigate_table_selection(state, isize::MAX),
                _ => {}
            }
            Task::none()
        }
        SaveFileViewerMessage::ViewerPaneResized(event) => {
            if let Some(ps) = state.viewer_pane_state.as_mut() {
                ps.resize(event.split, event.ratio);
            }
            Task::none()
        }
        SaveFileViewerMessage::ViewerPaneClicked(_pane) => Task::none(),
        SaveFileViewerMessage::CloseInspector => {
            state.show_inspector = false;
            state.ensure_inspector_pane();
            Task::none()
        }
        SaveFileViewerMessage::TableFilter { key, action } => {
            handle_table_filter(state, key, action)
        }
        SaveFileViewerMessage::Loaded(_, result) => {
            state.loading = false;
            match result {
                Ok(loaded) => {
                    state.save_file = Some(loaded.save_file.clone());
                    state.map_name_lookup = loaded.map_names;
                    // A fresh file invalidates the undo/redo history of the
                    // previously loaded file.
                    state.edit_history.clear();
                    // Fresh editor pane grid; the inspector opens on row select.
                    state.show_inspector = false;
                    state.init_viewer_pane_state();
                    // Build events display cache
                    let display_cache = events_rows(&loaded.save_file.events);
                    let n = display_cache.len();
                    state.events_display_cache = display_cache;
                    state.events_filtered_indices = (0..n).collect();

                    // Build learned-spells display cache
                    let spell_cache = spell_rows(&loaded.save_file.learned_spells);
                    let n_spells = spell_cache.len();
                    state.spells_cache = spell_cache;
                    state.spells_indices = (0..n_spells).collect();
                    state.spells_table_state = TableInteractionState {
                        column_widths: crate::editors::save_file_viewer::state::spell_columns()
                            .iter()
                            .map(|c| c.width_px)
                            .collect(),
                        ..Default::default()
                    };

                    // Runtime waypoint table (editable in Runtime -> Overview).
                    state.waypoint_table_state = TableInteractionState {
                        column_widths: crate::editors::save_file_viewer::state::waypoint_columns()
                            .iter()
                            .map(|c| c.width_px)
                            .collect(),
                        ..Default::default()
                    };
                    state.rebuild_waypoint_cache();

                    state.walk_milestone_cache =
                        walk_milestone_rows(&loaded.save_file.post_events.walk_milestones);
                    state.walk_milestone_indices = (0..state.walk_milestone_cache.len()).collect();

                    state.walk_completion_cache =
                        walk_completion_rows(&loaded.save_file.post_events.walk_completions);
                    state.walk_completion_indices =
                        (0..state.walk_completion_cache.len()).collect();

                    // Companion presence / dismissed progression tables, plus
                    // per-kind interaction state for every post-event table.
                    {
                        use crate::editors::save_file_viewer::state::PostEventTableKind;
                        let post = &loaded.save_file.post_events;
                        state.presence_cache =
                            presence_rows(&post.recruitable_companion_world_presence);
                        state.presence_indices = (0..state.presence_cache.len()).collect();
                        state.dismissed_cache =
                            dismissed_rows(&post.dismissed_companion_progression);
                        state.dismissed_indices = (0..state.dismissed_cache.len()).collect();
                        let mut table_states = std::collections::HashMap::new();
                        for kind in PostEventTableKind::all() {
                            table_states.insert(
                                *kind,
                                TableInteractionState {
                                    column_widths: kind
                                        .default_columns()
                                        .iter()
                                        .map(|c| c.width_px)
                                        .collect(),
                                    ..Default::default()
                                },
                            );
                        }
                        state.post_event_table_states = table_states;
                        state.active_walk_kind = PostEventTableKind::WalkMilestones;
                        state.active_companion_kind = PostEventTableKind::CompanionPresence;
                    }

                    state.rebuild_viewport_cell_cache();

                    state.viewport_cell_table_state =
                        crate::editors::save_file_viewer::state::TableInteractionState {
                            column_widths:
                                crate::editors::save_file_viewer::state::viewport_cell_columns()
                                    .iter()
                                    .map(|c| c.width_px)
                                    .collect(),
                            ..Default::default()
                        };

                    // Party members table (Party Members -> Members).
                    state.party_table_state =
                        crate::editors::save_file_viewer::state::TableInteractionState {
                            column_widths: crate::editors::save_file_viewer::state::party_columns()
                                .iter()
                                .map(|c| c.width_px)
                                .collect(),
                            ..Default::default()
                        };
                    state.rebuild_party_caches();

                    // Build inventory display caches
                    use crate::editors::save_file_viewer::state::InventoryCategory;
                    let inv = &loaded.save_file.inventory;
                    let mut inv_caches = std::collections::HashMap::new();
                    for cat in [
                        InventoryCategory::Weapon,
                        InventoryCategory::Heal,
                        InventoryCategory::Edit,
                        InventoryCategory::Event,
                        InventoryCategory::Misc,
                    ] {
                        inv_caches.insert(cat, table::inventory_rows(cat, inv));
                    }
                    state.inventory_display_caches = inv_caches;
                    state.inventory_filtered_indices = state
                        .inventory_display_caches
                        .iter()
                        .map(|(cat, rows)| {
                            let indices: Vec<usize> = (0..rows.len()).collect();
                            (*cat, indices)
                        })
                        .collect();
                    // Build per-category inventory table interaction state.
                    // Column widths are initialised from each category's
                    // default column layout.
                    use crate::editors::save_file_viewer::state::TableInteractionState;
                    let mut inv_states: std::collections::HashMap<
                        InventoryCategory,
                        TableInteractionState,
                    > = std::collections::HashMap::new();
                    for cat in state.inventory_display_caches.keys() {
                        let widths: Vec<f32> =
                            cat.default_columns().iter().map(|c| c.width_px).collect();
                        inv_states.insert(
                            *cat,
                            TableInteractionState {
                                column_widths: widths,
                                ..Default::default()
                            },
                        );
                    }
                    state.inventory_table_states = inv_states;

                    // Build character display caches (equipment / belt potions /
                    // inventory placement) from the character identity.
                    let slots = &loaded.save_file.inventory_slots;
                    let mut char_caches: std::collections::HashMap<
                        SlotTableKind,
                        Vec<Vec<String>>,
                    > = std::collections::HashMap::new();
                    for kind in SlotTableKind::all() {
                        char_caches.insert(*kind, table::character_rows(*kind, slots));
                    }
                    state.slot_display_caches = char_caches;
                    state.slot_filtered_indices = state
                        .slot_display_caches
                        .iter()
                        .map(|(kind, rows)| {
                            let indices: Vec<usize> = (0..rows.len()).collect();
                            (*kind, indices)
                        })
                        .collect();
                    // Build per-kind character table interaction state.
                    // Column widths are initialised from each kind's default layout.
                    let mut char_states: std::collections::HashMap<
                        SlotTableKind,
                        TableInteractionState,
                    > = std::collections::HashMap::new();
                    for kind in SlotTableKind::all() {
                        let widths: Vec<f32> =
                            kind.default_columns().iter().map(|c| c.width_px).collect();
                        char_states.insert(
                            *kind,
                            TableInteractionState {
                                column_widths: widths,
                                ..Default::default()
                            },
                        );
                    }
                    state.slot_table_states = char_states;

                    // Build events table interaction state (single table).
                    {
                        use crate::editors::save_file_viewer::state::events_default_columns;
                        let widths: Vec<f32> = events_default_columns()
                            .iter()
                            .map(|c| c.width_px)
                            .collect();
                        state.events_table_state = TableInteractionState {
                            column_widths: widths,
                            ..Default::default()
                        };
                    }

                    // Build journal table interaction state, keyed by section.
                    {
                        use crate::editors::save_file_viewer::state::JournalSection;
                        let mut journal_states: std::collections::HashMap<
                            JournalSection,
                            TableInteractionState,
                        > = std::collections::HashMap::new();
                        for section in JournalSection::all() {
                            let widths: Vec<f32> = section
                                .default_columns()
                                .iter()
                                .map(|c| c.width_px)
                                .collect();
                            journal_states.insert(
                                *section,
                                TableInteractionState {
                                    column_widths: widths,
                                    ..Default::default()
                                },
                            );
                        }
                        state.journal_table_states = journal_states;
                    }
                    // Build maps display caches
                    // Build maps display caches
                    let maps_caches: Vec<
                        crate::editors::save_file_viewer::state::MapsDisplayCaches,
                    > = loaded.save_file.maps.iter().map(build_maps_cache).collect();
                    state.maps_display_caches = maps_caches;
                    // Build per-map, per-table interaction state. Column widths
                    // are initialised from each table kind's default layout.
                    use crate::editors::save_file_viewer::state::MapsTableKind;
                    let mut table_states: Vec<
                        std::collections::HashMap<MapsTableKind, TableInteractionState>,
                    > = Vec::with_capacity(state.maps_display_caches.len());
                    for _ in &state.maps_display_caches {
                        let mut per_map = std::collections::HashMap::new();
                        for kind in MapsTableKind::all() {
                            let widths: Vec<f32> =
                                kind.default_columns().iter().map(|c| c.width_px).collect();
                            per_map.insert(
                                *kind,
                                TableInteractionState {
                                    column_widths: widths,
                                    ..Default::default()
                                },
                            );
                        }
                        table_states.push(per_map);
                    }
                    state.maps_table_states = table_states;
                    // Build journal display caches
                    use crate::editors::save_file_viewer::state::JournalSection;
                    let mut journal_caches =
                        std::collections::HashMap::<JournalSection, Vec<Vec<String>>>::new();
                    let mut journal_indices =
                        std::collections::HashMap::<JournalSection, Vec<usize>>::new();
                    for (section, entries) in [
                        (JournalSection::Main, &loaded.save_file.journal.main),
                        (JournalSection::Side, &loaded.save_file.journal.side),
                        (JournalSection::Trade, &loaded.save_file.journal.trade),
                    ] {
                        let cache: Vec<Vec<String>> = journal_rows(entries);
                        let indices: Vec<usize> = (0..cache.len()).collect();
                        journal_caches.insert(section, cache);
                        journal_indices.insert(section, indices);
                    }
                    state.journal_display_caches = journal_caches;
                    state.journal_filtered_indices = journal_indices;
                    state.error = None;
                }
                Err(e) => {
                    state.error = Some(e);
                }
            }
            Task::none()
        }
        SaveFileViewerMessage::MapPreview(msg) => {
            let Some(preview) = state.map_preview.as_mut() else {
                return Task::none();
            };
            crate::editors::save_file_viewer::map_preview::handle(msg, preview)
        }
        SaveFileViewerMessage::CsvExported(result) => {
            match result {
                Ok(path) => {
                    state.status_msg = Some(format!("Exported CSV to {}", path.display()));
                }
                Err(e) if e == "cancelled" => {}
                Err(e) => {
                    state.status_msg = Some(format!("CSV export failed: {}", e));
                }
            }
            Task::none()
        }
    };

    if mark_dirty && let Some(tab) = app.state.workspace.tabs.iter_mut().find(|t| t.id == tab_id) {
        tab.modified = true;
    }
    if clear_dirty {
        app.state.workspace.clear_modified_for(tab_id);
    }
    task
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::App;
    use crate::editors::save_file_viewer::message::TableFilterAction;
    use crate::editors::save_file_viewer::state::{
        InventoryCategory, InventorySubView, JournalSection, MapsTableKind, PartySubView,
        PostEventTableKind, RuntimeSubView, SlotTableKind, TableInteractionState,
    };
    use crate::workspace::{EditorType, Workspace, WorkspaceTab};

    fn viewer_app(state: SaveFileViewerState) -> App {
        let mut app = App::test_new(Workspace::new());
        let tab_id = 0;
        app.state.workspace.tabs.push(WorkspaceTab {
            id: tab_id,
            label: "test.sav".into(),
            path: None,
            editor_type: EditorType::SaveFileViewer,
            modified: false,
            pinned: false,
        });
        app.state.workspace.active_tab = Some(tab_id);
        app.state.editors.save_file_viewers.insert(tab_id, state);
        app
    }

    #[test]
    fn test_load_message_records_file_path() {
        let mut app = viewer_app(SaveFileViewerState::default());
        let _ = handle(
            SaveFileViewerMessage::Load(std::path::PathBuf::from("/tmp/x.sav")),
            &mut app,
        );
        let state = app.state.editors.save_file_viewers.get(&0).unwrap();
        assert_eq!(
            state.file_path.as_deref(),
            Some(std::path::Path::new("/tmp/x.sav"))
        );
        assert!(state.loading);
    }

    #[test]
    fn test_save_without_loaded_save_sets_status() {
        let mut app = viewer_app(SaveFileViewerState::default());
        let _ = handle(SaveFileViewerMessage::Save, &mut app);
        let state = app.state.editors.save_file_viewers.get(&0).unwrap();
        assert_eq!(state.status_msg.as_deref(), Some("Nothing loaded to save."));
    }

    #[test]
    fn test_save_with_model_but_no_path_sets_status() {
        let state = SaveFileViewerState {
            save_file: Some(dispel_core::SaveFile::default()),
            ..Default::default()
        };
        let mut app = viewer_app(state);
        let _ = handle(SaveFileViewerMessage::Save, &mut app);
        let state = app.state.editors.save_file_viewers.get(&0).unwrap();
        assert_eq!(
            state.status_msg.as_deref(),
            Some("No file path for this save.")
        );
    }

    #[test]
    fn test_save_with_model_and_path_starts_save_task() {
        let state = SaveFileViewerState {
            save_file: Some(dispel_core::SaveFile::default()),
            file_path: Some(std::path::PathBuf::from("/tmp/x.sav")),
            ..Default::default()
        };
        let mut app = viewer_app(state);
        let _task = handle(SaveFileViewerMessage::Save, &mut app);
        let state = app.state.editors.save_file_viewers.get(&0).unwrap();
        assert!(
            state.status_msg.as_deref().unwrap().starts_with("Saving "),
            "a model + path must start the async save task"
        );
    }

    #[test]
    fn test_saved_result_sets_status_message() {
        let mut app = viewer_app(SaveFileViewerState::default());
        let _ = handle(SaveFileViewerMessage::Saved(Ok(())), &mut app);
        let state = app.state.editors.save_file_viewers.get(&0).unwrap();
        assert!(state.status_msg.as_deref().unwrap().contains("written"));

        let _ = handle(
            SaveFileViewerMessage::Saved(Err("validation failed".into())),
            &mut app,
        );
        let state = app.state.editors.save_file_viewers.get(&0).unwrap();
        assert!(
            state
                .status_msg
                .as_deref()
                .unwrap()
                .contains("Save failed: validation failed")
        );
    }

    #[test]
    fn test_save_file_viewer_catalog_declares_save_action() {
        let task = crate::editor_catalog::save_task_for_editor(EditorType::SaveFileViewer, 0);
        assert!(task.is_some(), "SaveFileViewer must declare a save action");
    }

    fn viewer_app_with_save() -> App {
        let state = SaveFileViewerState {
            save_file: Some(dispel_core::SaveFile::default()),
            ..Default::default()
        };
        viewer_app(state)
    }

    #[test]
    fn test_stat_edit_applies_per_keystroke_updates_history_and_dirty() {
        let mut app = viewer_app_with_save();
        let _ = handle(
            SaveFileViewerMessage::StatFieldChanged {
                field: "gold".into(),
                value: "999".into(),
            },
            &mut app,
        );

        let state = app.state.editors.save_file_viewers.get(&0).unwrap();
        assert_eq!(state.save_file.as_ref().unwrap().character.gold, 999);
        assert!(state.edit_history.can_undo());
        assert!(
            app.state.workspace.tabs[0].modified,
            "an applied edit marks the tab dirty"
        );
    }

    #[test]
    fn test_stat_edit_invalid_value_rejected_without_history() {
        let mut app = viewer_app_with_save();
        let _ = handle(
            SaveFileViewerMessage::StatFieldChanged {
                field: "level".into(),
                value: "300".into(),
            },
            &mut app,
        );

        let state = app.state.editors.save_file_viewers.get(&0).unwrap();
        assert_eq!(state.save_file.as_ref().unwrap().character.level, 0);
        assert!(
            !state.edit_history.can_undo(),
            "invalid input must not be recorded"
        );
        assert!(state.status_msg.as_deref().unwrap().contains("expects"));
        assert!(!app.state.workspace.tabs[0].modified);
    }

    #[test]
    fn test_status_message_uses_human_readable_field_label() {
        let mut app = viewer_app_with_save();
        let _ = handle(
            SaveFileViewerMessage::StatFieldChanged {
                field: "gold".into(),
                value: "999".into(),
            },
            &mut app,
        );

        let state = app.state.editors.save_file_viewers.get(&0).unwrap();
        assert_eq!(state.status_msg.as_deref(), Some("Set Gold = 999."));
    }

    #[test]
    fn test_table_sort_by_key_reorders_waypoint_indices() {
        let mut app = viewer_app_with_save();
        {
            let state = app.state.editors.save_file_viewers.get_mut(&0).unwrap();
            let data = &mut state
                .save_file
                .as_mut()
                .unwrap()
                .character_state
                .waypoint_data;
            *data = vec![0u8; 16];
            data[0..4].copy_from_slice(&200u32.to_le_bytes());
            data[8..12].copy_from_slice(&50u32.to_le_bytes());
            state.rebuild_waypoint_cache();
        }

        let _ = handle(
            SaveFileViewerMessage::TableSort {
                key: TableKey::Waypoints,
                col: 1,
            },
            &mut app,
        );

        let state = app.state.editors.save_file_viewers.get(&0).unwrap();
        assert_eq!(state.waypoint_table_state.sort_column, Some(1));
        assert!(state.waypoint_table_state.sort_ascending);
        assert_eq!(
            state.waypoint_indices,
            vec![1, 0],
            "x column sorts ascending"
        );
    }

    #[test]
    fn test_table_filter_by_key_filters_party_members() {
        let mut app = viewer_app_with_save();
        {
            let state = app.state.editors.save_file_viewers.get_mut(&0).unwrap();
            state.save_file.as_mut().unwrap().party_members =
                vec![dispel_core::references::save_file::PartyMember::default(); 2];
            state.rebuild_party_caches();
        }

        let _ = handle(
            SaveFileViewerMessage::TableFilter {
                key: TableKey::PartyMembers,
                action: TableFilterAction::QueryChanged("no-such-member".into()),
            },
            &mut app,
        );

        let state = app.state.editors.save_file_viewers.get(&0).unwrap();
        assert!(
            state.party_indices.is_empty(),
            "a non-matching query filters every party row out"
        );

        let _ = handle(
            SaveFileViewerMessage::TableFilter {
                key: TableKey::PartyMembers,
                action: TableFilterAction::ClearAllFilters,
            },
            &mut app,
        );
        let state = app.state.editors.save_file_viewers.get(&0).unwrap();
        assert_eq!(
            state.party_indices,
            vec![0, 1],
            "clearing restores all rows"
        );
    }

    #[test]
    fn test_table_scroll_messages_persist_scroll_offset() {
        let mut app = viewer_app_loaded();
        let _ = handle(
            SaveFileViewerMessage::TableScroll {
                key: TableKey::Waypoints,
                x: 0.0,
                y: 42.0,
                viewport_height: 220.0,
            },
            &mut app,
        );
        let _ = handle(
            SaveFileViewerMessage::TableScroll {
                key: TableKey::ViewportCells,
                x: 0.0,
                y: 7.0,
                viewport_height: 100.0,
            },
            &mut app,
        );
        let _ = handle(
            SaveFileViewerMessage::TableScroll {
                key: TableKey::PartyMembers,
                x: 0.0,
                y: 13.0,
                viewport_height: 100.0,
            },
            &mut app,
        );

        let state = app.state.editors.save_file_viewers.get(&0).unwrap();
        assert_eq!(
            state.waypoint_table_state.table_state.scroll_offset,
            iced::Vector::new(0.0, 42.0)
        );
        assert_eq!(
            state.viewport_cell_table_state.table_state.scroll_offset,
            iced::Vector::new(0.0, 7.0)
        );
        assert_eq!(
            state.party_table_state.table_state.scroll_offset,
            iced::Vector::new(0.0, 13.0)
        );
    }

    #[test]
    fn test_runtime_field_edit_applies_per_keystroke_updates_history_and_dirty() {
        let mut app = viewer_app_with_save();
        let _ = handle(
            SaveFileViewerMessage::RuntimeFieldChanged {
                field: "waypoint_index".into(),
                value: "5".into(),
            },
            &mut app,
        );

        let state = app.state.editors.save_file_viewers.get(&0).unwrap();
        assert_eq!(
            state
                .save_file
                .as_ref()
                .unwrap()
                .character_state
                .waypoint_index,
            5
        );
        assert!(state.edit_history.can_undo());
        assert!(
            app.state.workspace.tabs[0].modified,
            "an applied edit marks the tab dirty"
        );
    }

    #[test]
    fn test_runtime_field_invalid_value_rejected_without_history() {
        let mut app = viewer_app_with_save();
        let _ = handle(
            SaveFileViewerMessage::RuntimeFieldChanged {
                field: "move_requested".into(),
                value: "300".into(),
            },
            &mut app,
        );

        let state = app.state.editors.save_file_viewers.get(&0).unwrap();
        assert_eq!(
            state
                .save_file
                .as_ref()
                .unwrap()
                .character_state
                .move_requested,
            0
        );
        assert!(
            !state.edit_history.can_undo(),
            "invalid input must not be recorded"
        );
        assert!(state.status_msg.as_deref().unwrap().contains("expects"));
        assert!(!app.state.workspace.tabs[0].modified);
    }

    #[test]
    fn test_waypoint_field_edit_updates_bytes_cache_and_undo_restores() {
        let mut app = viewer_app_with_save();
        {
            let state = app.state.editors.save_file_viewers.get_mut(&0).unwrap();
            state
                .save_file
                .as_mut()
                .unwrap()
                .character_state
                .waypoint_data = vec![0u8; 16];
            state.rebuild_waypoint_cache();
            state.waypoint_table_state.selected_orig = Some(1);
        }

        let _ = handle(
            SaveFileViewerMessage::TableFieldChanged {
                key: TableKey::Waypoints,
                field: "x".into(),
                value: "4660".into(),
            },
            &mut app,
        );

        {
            let state = app.state.editors.save_file_viewers.get(&0).unwrap();
            let data = &state
                .save_file
                .as_ref()
                .unwrap()
                .character_state
                .waypoint_data;
            assert_eq!(&data[8..12], &4660u32.to_le_bytes());
            assert_eq!(
                state.waypoint_cache[1][1], "4660",
                "cache row follows the edit"
            );
            assert!(state.edit_history.can_undo());
            assert!(app.state.workspace.tabs[0].modified);
        }

        let _ = app.state.undo_active(EditorType::SaveFileViewer, 0);
        let state = app.state.editors.save_file_viewers.get(&0).unwrap();
        let data = &state
            .save_file
            .as_ref()
            .unwrap()
            .character_state
            .waypoint_data;
        assert_eq!(
            &data[8..12],
            &0u32.to_le_bytes(),
            "undo restores the old bytes"
        );
        assert_eq!(state.waypoint_cache[1][1], "0", "undo rebuilds the cache");
    }

    #[test]
    fn test_waypoint_field_invalid_value_rejected_without_history() {
        let mut app = viewer_app_with_save();
        {
            let state = app.state.editors.save_file_viewers.get_mut(&0).unwrap();
            state
                .save_file
                .as_mut()
                .unwrap()
                .character_state
                .waypoint_data = vec![0u8; 8];
            state.rebuild_waypoint_cache();
            state.waypoint_table_state.selected_orig = Some(0);
        }
        let _ = handle(
            SaveFileViewerMessage::TableFieldChanged {
                key: TableKey::Waypoints,
                field: "y".into(),
                value: "-1".into(),
            },
            &mut app,
        );
        let state = app.state.editors.save_file_viewers.get(&0).unwrap();
        assert!(!state.edit_history.can_undo());
        assert!(state.status_msg.as_deref().unwrap().contains("expects"));
    }

    #[test]
    fn test_waypoint_table_select_opens_inspector_and_navigation_moves() {
        use crate::view::editor::SpreadsheetMessage as SM;
        let mut app = viewer_app_with_save();
        {
            let state = app.state.editors.save_file_viewers.get_mut(&0).unwrap();
            state
                .save_file
                .as_mut()
                .unwrap()
                .character_state
                .waypoint_data = vec![0u8; 16];
            state.rebuild_waypoint_cache();
            state.active_section = SaveFileSection::Runtime;
            state.runtime_sub_view = RuntimeSubView::Waypoints;
        }

        let _ = handle(
            SaveFileViewerMessage::TableSelect {
                key: TableKey::Waypoints,
                visible_idx: 0,
            },
            &mut app,
        );
        {
            let state = app.state.editors.save_file_viewers.get(&0).unwrap();
            assert_eq!(state.waypoint_table_state.selected_orig, Some(0));
            assert!(
                state.show_inspector,
                "selecting a row opens the inspector aside"
            );
        }

        let _ = handle(
            SaveFileViewerMessage::Spreadsheet(SM::NavigateDown),
            &mut app,
        );
        assert_eq!(
            app.state.editors.save_file_viewers[&0]
                .waypoint_table_state
                .selected_orig,
            Some(1),
            "arrow down moves the selection in the Runtime -> Waypoints table"
        );
    }

    #[test]
    fn test_overview_field_edit_applies_and_undo_restores() {
        let mut app = viewer_app_with_save();
        let _ = handle(
            SaveFileViewerMessage::OverviewFieldChanged {
                field: "overview:post_maps:current_allmap_id".into(),
                value: "7".into(),
            },
            &mut app,
        );
        assert_eq!(
            app.state.editors.save_file_viewers[&0]
                .save_file
                .as_ref()
                .unwrap()
                .post_maps
                .current_allmap_id,
            7
        );
        assert!(
            app.state.editors.save_file_viewers[&0]
                .edit_history
                .can_undo()
        );

        // Over-long sprite path is rejected without history.
        let _ = handle(
            SaveFileViewerMessage::OverviewFieldChanged {
                field: "overview:sprite_path:0".into(),
                value: "x".repeat(61),
            },
            &mut app,
        );
        let state = app.state.editors.save_file_viewers.get(&0).unwrap();
        assert!(state.status_msg.as_deref().unwrap().contains("bytes"));

        let _ = app.state.undo_active(EditorType::SaveFileViewer, 0);
        assert_eq!(
            app.state.editors.save_file_viewers[&0]
                .save_file
                .as_ref()
                .unwrap()
                .post_maps
                .current_allmap_id,
            0,
            "undo restores the overview field"
        );
    }

    #[test]
    fn test_journal_header_tab_and_field_edit_apply_and_undo_restores() {
        use crate::editors::save_file_viewer::state::JournalSection;
        let mut app = viewer_app_with_save();
        let _ = handle(SaveFileViewerMessage::ShowJournalHeader, &mut app);
        assert!(
            app.state.editors.save_file_viewers[&0].journal_show_header,
            "Header tab becomes active"
        );

        let _ = handle(
            SaveFileViewerMessage::JournalHeaderFieldChanged {
                field: "journal_header:is_world_map_open".into(),
                value: "1".into(),
            },
            &mut app,
        );
        let state = app.state.editors.save_file_viewers.get(&0).unwrap();
        assert_eq!(
            state
                .save_file
                .as_ref()
                .unwrap()
                .journal
                .header
                .is_world_map_open,
            1
        );
        assert!(state.edit_history.can_undo());

        let _ = handle(
            SaveFileViewerMessage::JournalHeaderFieldChanged {
                field: "journal_header:marker_layer_2".into(),
                value: "1 0 1 0 1 0 1".into(),
            },
            &mut app,
        );
        assert_eq!(
            app.state.editors.save_file_viewers[&0]
                .save_file
                .as_ref()
                .unwrap()
                .journal
                .header
                .map_marker_discovery
                .layer_2,
            [1, 0, 1, 0, 1, 0, 1]
        );

        // Selecting a section tab hides the Header tab again.
        let _ = handle(
            SaveFileViewerMessage::SelectJournalSection(JournalSection::Side),
            &mut app,
        );
        assert!(!app.state.editors.save_file_viewers[&0].journal_show_header);

        let _ = app.state.undo_active(EditorType::SaveFileViewer, 0);
        let _ = app.state.undo_active(EditorType::SaveFileViewer, 0);
        let state = app.state.editors.save_file_viewers.get(&0).unwrap();
        assert_eq!(
            state
                .save_file
                .as_ref()
                .unwrap()
                .journal
                .header
                .is_world_map_open,
            0,
            "undo restores the journal header field"
        );
        assert_eq!(
            state
                .save_file
                .as_ref()
                .unwrap()
                .journal
                .header
                .map_marker_discovery
                .layer_2,
            [0; 7]
        );
    }

    #[test]
    fn test_map_trailer_tab_and_field_edit_apply_and_undo_restores() {
        let mut app = viewer_app_loaded_with(save_with_map());
        {
            let state = app.state.editors.save_file_viewers.get_mut(&0).unwrap();
            state.active_section = SaveFileSection::Maps;
            state.selected_map = Some(0);
        }

        let _ = handle(SaveFileViewerMessage::ShowMapTrailer, &mut app);
        assert!(
            app.state.editors.save_file_viewers[&0].show_map_trailer,
            "Trailer tab becomes active"
        );

        let _ = handle(
            SaveFileViewerMessage::MapTrailerFieldChanged {
                field: "pending_target_object_id".into(),
                value: "300".into(),
            },
            &mut app,
        );
        let state = app.state.editors.save_file_viewers.get(&0).unwrap();
        assert_eq!(
            state.save_file.as_ref().unwrap().maps[0]
                .extra_objects_trailer
                .pending_target_object_id,
            300
        );
        assert!(state.edit_history.can_undo());

        // Invalid input is rejected without history growth.
        let _ = handle(
            SaveFileViewerMessage::MapTrailerFieldChanged {
                field: "give_offer_active".into(),
                value: "999".into(),
            },
            &mut app,
        );
        assert_eq!(
            app.state.editors.save_file_viewers[&0]
                .save_file
                .as_ref()
                .unwrap()
                .maps[0]
                .extra_objects_trailer
                .give_offer_active,
            0
        );

        // Picking an entity tab leaves the Trailer tab.
        let _ = handle(
            SaveFileViewerMessage::SelectEntityKind(MapsTableKind::Monsters),
            &mut app,
        );
        assert!(!app.state.editors.save_file_viewers[&0].show_map_trailer);

        let _ = app.state.undo_active(EditorType::SaveFileViewer, 0);
        assert_eq!(
            app.state.editors.save_file_viewers[&0]
                .save_file
                .as_ref()
                .unwrap()
                .maps[0]
                .extra_objects_trailer
                .pending_target_object_id,
            0,
            "undo restores the trailer field"
        );
    }

    #[test]
    fn test_runtime_waypoints_sub_tab_routes_table_navigation() {
        let mut app = viewer_app_loaded_with(save_with_map());
        {
            let state = app.state.editors.save_file_viewers.get_mut(&0).unwrap();
            state.active_section = SaveFileSection::Runtime;
        }

        let _ = handle(
            SaveFileViewerMessage::SelectRuntimeSubView(RuntimeSubView::Waypoints),
            &mut app,
        );
        assert_eq!(
            active_table_key(app.state.editors.save_file_viewers.get(&0).unwrap()),
            Some(TableKey::Waypoints),
            "the Waypoints sub-tab owns the waypoint table navigation"
        );

        let _ = handle(
            SaveFileViewerMessage::SelectRuntimeSubView(RuntimeSubView::Overview),
            &mut app,
        );
        assert_eq!(
            active_table_key(app.state.editors.save_file_viewers.get(&0).unwrap()),
            None,
            "the Overview sub-tab is a plain form, no table navigation"
        );

        let _ = handle(
            SaveFileViewerMessage::SelectRuntimeSubView(RuntimeSubView::CameraShake),
            &mut app,
        );
        assert_eq!(
            active_table_key(app.state.editors.save_file_viewers.get(&0).unwrap()),
            None,
            "the Camera Shake sub-tab is a plain form, no table navigation"
        );

        // Events no longer has sub-tabs: the scripts table is always routed.
        {
            let state = app.state.editors.save_file_viewers.get_mut(&0).unwrap();
            state.active_section = SaveFileSection::Events;
        }
        assert_eq!(
            active_table_key(app.state.editors.save_file_viewers.get(&0).unwrap()),
            Some(TableKey::Events)
        );
    }

    #[test]
    fn test_viewport_scalar_boundary_and_cell_edits_apply() {
        let mut app = viewer_app_with_save();
        app.state
            .editors
            .save_file_viewers
            .get_mut(&0)
            .unwrap()
            .viewport_cell_table_state
            .selected_orig = Some(0);
        let _ = handle(
            SaveFileViewerMessage::ViewportScalarChanged {
                field: "viewport:clip_left".into(),
                value: "12".into(),
            },
            &mut app,
        );
        assert_eq!(
            app.state.editors.save_file_viewers[&0]
                .save_file
                .as_ref()
                .unwrap()
                .map_viewport_state
                .viewport_clip_rect
                .left,
            12
        );

        let _ = handle(
            SaveFileViewerMessage::ViewportBoundaryChanged {
                index: 2,
                field: "map_y".into(),
                value: "9".into(),
            },
            &mut app,
        );
        assert_eq!(
            app.state.editors.save_file_viewers[&0]
                .save_file
                .as_ref()
                .unwrap()
                .map_viewport_state
                .camera_boundary_tiles[2]
                .map_y,
            9
        );

        let _ = handle(
            SaveFileViewerMessage::TableFieldChanged {
                key: TableKey::ViewportCells,
                field: "map_x".into(),
                value: "55".into(),
            },
            &mut app,
        );
        let state = app.state.editors.save_file_viewers.get(&0).unwrap();
        assert_eq!(
            state.save_file.as_ref().unwrap().map_viewport_state.cells[0].map_x,
            55
        );
        assert_eq!(
            state.viewport_cell_cache[0][3], "55",
            "cell cache follows the edit"
        );

        // Invalid input is rejected without history growth.
        let before = app.state.editors.save_file_viewers[&0]
            .edit_history
            .can_undo();
        let _ = handle(
            SaveFileViewerMessage::TableFieldChanged {
                key: TableKey::ViewportCells,
                field: "map_x".into(),
                value: "-1".into(),
            },
            &mut app,
        );
        assert_eq!(
            app.state.editors.save_file_viewers[&0]
                .edit_history
                .can_undo(),
            before
        );
    }

    #[test]
    fn test_viewport_cell_navigation_in_cells_subview_moves_selection() {
        use crate::view::editor::SpreadsheetMessage as SM;
        let mut app = viewer_app_with_save();
        {
            let state = app.state.editors.save_file_viewers.get_mut(&0).unwrap();
            state.active_section = SaveFileSection::SavedViewport;
            state.viewport_sub_view =
                crate::editors::save_file_viewer::state::ViewportSubView::Cells;
            state.viewport_cell_cache = vec![vec!["0".into(); 6]; 3];
            state.viewport_cell_indices = vec![0, 1, 2];
            state.viewport_cell_table_state.selected_orig = Some(0);
        }
        let _ = handle(
            SaveFileViewerMessage::Spreadsheet(SM::NavigateDown),
            &mut app,
        );
        assert_eq!(
            app.state.editors.save_file_viewers[&0]
                .viewport_cell_table_state
                .selected_orig,
            Some(1),
            "arrow down moves the selection in the Saved Viewport -> Cells table"
        );
    }

    #[test]
    fn test_party_member_edits_apply_and_navigate() {
        use crate::view::editor::SpreadsheetMessage as SM;
        let mut app = viewer_app_with_save();
        {
            let state = app.state.editors.save_file_viewers.get_mut(&0).unwrap();
            state.save_file.as_mut().unwrap().party_members =
                vec![dispel_core::references::save_file::PartyMember::default(); 2];
            state.save_file.as_mut().unwrap().party_members_count = 2;
            state.rebuild_party_caches();
            state.party_table_state.selected_orig = Some(1);
            state.active_section = SaveFileSection::PartyMembers;
            state.party_sub_view = PartySubView::Members;
        }

        let _ = handle(
            SaveFileViewerMessage::TableFieldChanged {
                key: TableKey::PartyMembers,
                field: "level".into(),
                value: "9".into(),
            },
            &mut app,
        );
        let state = app.state.editors.save_file_viewers.get(&0).unwrap();
        assert_eq!(
            state.save_file.as_ref().unwrap().party_members[1]
                .record
                .level,
            9
        );
        assert_eq!(
            state.party_display_cache[1][3], "9",
            "member cache follows the edit"
        );
        assert!(app.state.workspace.tabs[0].modified);

        let _ = handle(
            SaveFileViewerMessage::TableSelect {
                key: TableKey::PartyMembers,
                visible_idx: 0,
            },
            &mut app,
        );
        assert!(app.state.editors.save_file_viewers[&0].show_inspector);

        let _ = handle(
            SaveFileViewerMessage::Spreadsheet(SM::NavigateDown),
            &mut app,
        );
        assert_eq!(
            app.state.editors.save_file_viewers[&0]
                .party_table_state
                .selected_orig,
            Some(1),
            "arrow down moves the selection in the Party Members -> Members table"
        );

        // Undo restores the member field through the party: history prefix.
        let _ = app.state.undo_active(EditorType::SaveFileViewer, 0);
        assert_eq!(
            app.state.editors.save_file_viewers[&0]
                .save_file
                .as_ref()
                .unwrap()
                .party_members[1]
                .record
                .level,
            0,
            "undo restores the member field"
        );
    }

    #[test]
    fn test_stat_edit_unchanged_value_records_no_history() {
        let mut app = viewer_app_with_save();
        let _ = handle(
            SaveFileViewerMessage::StatFieldChanged {
                field: "gold".into(),
                value: "0".into(),
            },
            &mut app,
        );

        let state = app.state.editors.save_file_viewers.get(&0).unwrap();
        assert_eq!(state.save_file.as_ref().unwrap().character.gold, 0);
        assert!(!state.edit_history.can_undo());
    }

    #[test]
    fn test_stat_edit_undo_redo_via_registry() {
        let mut app = viewer_app_with_save();
        let _ = handle(
            SaveFileViewerMessage::StatFieldChanged {
                field: "gold".into(),
                value: "999".into(),
            },
            &mut app,
        );

        let _ = app.state.undo_active(EditorType::SaveFileViewer, 0);
        assert_eq!(
            app.state.editors.save_file_viewers[&0]
                .save_file
                .as_ref()
                .unwrap()
                .character
                .gold,
            0,
            "undo restores the old value"
        );

        let _ = app.state.redo_active(EditorType::SaveFileViewer, 0);
        assert_eq!(
            app.state.editors.save_file_viewers[&0]
                .save_file
                .as_ref()
                .unwrap()
                .character
                .gold,
            999,
            "redo reapplies the edit"
        );
    }

    #[test]
    fn test_viewer_exposes_edit_history_for_panel() {
        let mut app = viewer_app_with_save();
        let _ = handle(
            SaveFileViewerMessage::StatFieldChanged {
                field: "gold".into(),
                value: "42".into(),
            },
            &mut app,
        );

        let history = app
            .state
            .editors
            .get_active_edit_history(EditorType::SaveFileViewer, 0)
            .expect("viewer must expose its edit history");
        assert_eq!(history.undo_stack().len(), 1);
    }

    #[test]
    fn test_saved_ok_clears_dirty_flag() {
        let mut app = viewer_app_with_save();
        let _ = handle(
            SaveFileViewerMessage::StatFieldChanged {
                field: "gold".into(),
                value: "7".into(),
            },
            &mut app,
        );
        assert!(app.state.workspace.tabs[0].modified);

        let _ = handle(SaveFileViewerMessage::Saved(Ok(())), &mut app);
        assert!(
            !app.state.workspace.tabs[0].modified,
            "successful save clears dirty"
        );
    }

    #[test]
    fn test_loaded_resets_edit_history() {
        let mut app = viewer_app_with_save();
        let _ = handle(
            SaveFileViewerMessage::StatFieldChanged {
                field: "gold".into(),
                value: "5".into(),
            },
            &mut app,
        );
        assert!(
            app.state.editors.save_file_viewers[&0]
                .edit_history
                .can_undo()
        );

        let loaded = crate::editors::save_file_viewer::message::SaveFileLoaded {
            save_file: dispel_core::SaveFile::default(),
            map_names: std::collections::HashMap::new(),
        };
        let _ = handle(SaveFileViewerMessage::Loaded(0, Ok(loaded)), &mut app);

        let state = app.state.editors.save_file_viewers.get(&0).unwrap();
        assert!(
            !state.edit_history.can_undo(),
            "loading a file clears the previous file's history"
        );
    }

    fn select_inventory_row(app: &mut App, cat: InventoryCategory, idx: usize) {
        let state = app.state.editors.save_file_viewers.get_mut(&0).unwrap();
        state.inventory_table_states.insert(
            cat,
            TableInteractionState {
                selected_orig: Some(idx),
                ..Default::default()
            },
        );
    }

    #[test]
    fn test_inventory_field_edit_applies_immediately_updates_cache_and_history() {
        let cat = InventoryCategory::Heal;
        let mut app = viewer_app_with_save();
        let _ = handle(SaveFileViewerMessage::InventoryAddItem(cat), &mut app);
        select_inventory_row(&mut app, cat, 0);

        let _ = handle(
            SaveFileViewerMessage::TableFieldChanged {
                key: TableKey::Inventory(cat),
                field: "health_points".into(),
                value: "50".into(),
            },
            &mut app,
        );

        let state = app.state.editors.save_file_viewers.get(&0).unwrap();
        assert_eq!(
            state.save_file.as_ref().unwrap().inventory.heal_items[0].health_points,
            50
        );
        assert!(
            state.inventory_display_caches[&cat]
                .iter()
                .any(|row| row.contains(&"50".to_string()))
        );
        assert!(app.state.workspace.tabs[0].modified);
        assert_eq!(state.edit_history.undo_stack().len(), 2, "add + field edit");
    }

    #[test]
    fn test_inventory_field_invalid_value_rejected() {
        let cat = InventoryCategory::Heal;
        let mut app = viewer_app_with_save();
        let _ = handle(SaveFileViewerMessage::InventoryAddItem(cat), &mut app);
        select_inventory_row(&mut app, cat, 0);
        let history_len = app.state.editors.save_file_viewers[&0]
            .edit_history
            .undo_stack()
            .len();

        let _ = handle(
            SaveFileViewerMessage::TableFieldChanged {
                key: TableKey::Inventory(cat),
                field: "health_points".into(),
                value: "99999".into(),
            },
            &mut app,
        );

        let state = app.state.editors.save_file_viewers.get(&0).unwrap();
        assert_eq!(
            state.save_file.as_ref().unwrap().inventory.heal_items[0].health_points,
            0
        );
        assert_eq!(
            state.edit_history.undo_stack().len(),
            history_len,
            "no history on invalid input"
        );
        assert!(state.status_msg.as_deref().unwrap().contains("expects"));
    }

    #[test]
    fn test_inventory_add_remove_undo_redo() {
        let cat = InventoryCategory::Misc;
        let mut app = viewer_app_with_save();

        let _ = handle(SaveFileViewerMessage::InventoryAddItem(cat), &mut app);
        select_inventory_row(&mut app, cat, 0);
        let _ = handle(
            SaveFileViewerMessage::TableFieldChanged {
                key: TableKey::Inventory(cat),
                field: "misc_item_id".into(),
                value: "42".into(),
            },
            &mut app,
        );
        let _ = handle(
            SaveFileViewerMessage::InventoryRemoveSelected(cat),
            &mut app,
        );
        assert_eq!(
            app.state.editors.save_file_viewers[&0]
                .save_file
                .as_ref()
                .unwrap()
                .inventory
                .misc_items
                .len(),
            0
        );

        // Undo the remove: the record comes back with its edited field.
        let _ = app.state.undo_active(EditorType::SaveFileViewer, 0);
        let state = &app.state.editors.save_file_viewers[&0];
        assert_eq!(
            state.save_file.as_ref().unwrap().inventory.misc_items.len(),
            1
        );
        assert_eq!(
            state.save_file.as_ref().unwrap().inventory.misc_items[0].misc_item_id,
            42
        );

        // Undo the field edit, then the add.
        let _ = app.state.undo_active(EditorType::SaveFileViewer, 0);
        let _ = app.state.undo_active(EditorType::SaveFileViewer, 0);
        assert_eq!(
            app.state.editors.save_file_viewers[&0]
                .save_file
                .as_ref()
                .unwrap()
                .inventory
                .misc_items
                .len(),
            0
        );

        // Redo replays add, then the field edit, then the remove.
        let _ = app.state.redo_active(EditorType::SaveFileViewer, 0);
        let _ = app.state.redo_active(EditorType::SaveFileViewer, 0);
        let state = &app.state.editors.save_file_viewers[&0];
        assert_eq!(
            state.save_file.as_ref().unwrap().inventory.misc_items.len(),
            1
        );
        assert_eq!(
            state.save_file.as_ref().unwrap().inventory.misc_items[0].misc_item_id,
            42
        );
        let _ = app.state.redo_active(EditorType::SaveFileViewer, 0);
        assert_eq!(
            app.state.editors.save_file_viewers[&0]
                .save_file
                .as_ref()
                .unwrap()
                .inventory
                .misc_items
                .len(),
            0,
            "the final redone action is the remove"
        );
    }

    fn select_slot_row(app: &mut App, kind: SlotTableKind, idx: usize) {
        let state = app.state.editors.save_file_viewers.get_mut(&0).unwrap();
        state.slot_table_states.insert(
            kind,
            TableInteractionState {
                selected_orig: Some(idx),
                ..Default::default()
            },
        );
    }

    /// Give the default save the full slot arrays (12 equipment, 6 belt,
    /// 189 placement) and rebuild the display caches.
    fn fill_slot_arrays(app: &mut App) {
        use dispel_core::references::save_file::{
            BeltPotionSlot, EquipmentSlot, InventoryPlacementEntry,
        };
        let state = app.state.editors.save_file_viewers.get_mut(&0).unwrap();
        let slots = &mut state.save_file.as_mut().unwrap().inventory_slots;
        slots.equipped_equipment = vec![EquipmentSlot::default(); 12];
        slots.belt_potions = vec![BeltPotionSlot::default(); 6];
        slots.inventory_placement = vec![InventoryPlacementEntry::default(); 189];
        state.rebuild_slot_caches();
    }

    #[test]
    fn test_toggle_slot_grid_collapses_then_expands_panel() {
        let mut app = viewer_app(SaveFileViewerState::default());
        let kind = SlotTableKind::Equipment;
        assert!(
            app.state.editors.save_file_viewers[&0]
                .slot_grid_expanded
                .contains(&kind)
        );

        let _ = handle(SaveFileViewerMessage::ToggleSlotGrid(kind), &mut app);
        let state = &app.state.editors.save_file_viewers[&0];
        assert!(!state.slot_grid_expanded.contains(&kind));
        assert!(
            state
                .slot_grid_expanded
                .contains(&SlotTableKind::BeltPotions)
        );

        let _ = handle(SaveFileViewerMessage::ToggleSlotGrid(kind), &mut app);
        assert!(
            app.state.editors.save_file_viewers[&0]
                .slot_grid_expanded
                .contains(&kind)
        );
    }

    #[test]
    fn test_slot_table_navigation_in_inventory_slots_subview_moves_selection() {
        use crate::view::editor::SpreadsheetMessage as SM;
        let kind = SlotTableKind::Equipment;
        let mut app = viewer_app_with_save();
        fill_slot_arrays(&mut app);
        {
            let state = app.state.editors.save_file_viewers.get_mut(&0).unwrap();
            state.active_section = SaveFileSection::Inventory;
            state.inventory_sub_view = InventorySubView::Slots;
            state.slot_kind = Some(kind);
        }
        select_slot_row(&mut app, kind, 0);

        let _ = handle(
            SaveFileViewerMessage::Spreadsheet(SM::NavigateDown),
            &mut app,
        );
        assert_eq!(
            app.state.editors.save_file_viewers[&0].slot_table_states[&kind].selected_orig,
            Some(1),
            "arrow down moves the selection in the Inventory -> Slots slot table"
        );

        // In the Items sub-view the same keys drive the item category table,
        // not the slot table.
        let _ = handle(
            SaveFileViewerMessage::SelectInventorySubView(InventorySubView::Items),
            &mut app,
        );
        let _ = handle(
            SaveFileViewerMessage::Spreadsheet(SM::NavigateDown),
            &mut app,
        );
        assert_eq!(
            app.state.editors.save_file_viewers[&0].slot_table_states[&kind].selected_orig,
            Some(1),
            "slot selection is untouched while the Items sub-view is active"
        );
    }

    #[test]
    fn test_slot_field_edit_applies_immediately_updates_cache_and_history() {
        let kind = SlotTableKind::Equipment;
        let mut app = viewer_app_with_save();
        fill_slot_arrays(&mut app);
        select_slot_row(&mut app, kind, 8);

        let _ = handle(
            SaveFileViewerMessage::TableFieldChanged {
                key: TableKey::Slot(kind),
                field: "weapon_catalog_index".into(),
                value: "7".into(),
            },
            &mut app,
        );

        let state = app.state.editors.save_file_viewers.get(&0).unwrap();
        assert_eq!(
            state
                .save_file
                .as_ref()
                .unwrap()
                .inventory_slots
                .equipped_equipment[8]
                .weapon_catalog_index,
            7
        );
        assert!(
            state.slot_display_caches[&kind][8].contains(&"7".to_string()),
            "display cache is rebuilt after the edit"
        );
        assert_eq!(state.edit_history.undo_stack().len(), 1);
        assert!(app.state.workspace.tabs[0].modified);
    }

    #[test]
    fn test_slot_field_invalid_value_rejected_without_history() {
        let kind = SlotTableKind::Equipment;
        let mut app = viewer_app_with_save();
        fill_slot_arrays(&mut app);
        select_slot_row(&mut app, kind, 0);

        let _ = handle(
            SaveFileViewerMessage::TableFieldChanged {
                key: TableKey::Slot(kind),
                field: "panel_slot_marker".into(),
                value: "300".into(),
            },
            &mut app,
        );

        let state = app.state.editors.save_file_viewers.get(&0).unwrap();
        assert_eq!(
            state
                .save_file
                .as_ref()
                .unwrap()
                .inventory_slots
                .equipped_equipment[0]
                .panel_slot_marker,
            0
        );
        assert!(!state.edit_history.can_undo());
        assert!(state.status_msg.as_deref().unwrap().contains("expects"));
        assert!(!app.state.workspace.tabs[0].modified);
    }

    #[test]
    fn test_slot_field_edit_without_selection_is_ignored() {
        let kind = SlotTableKind::BeltPotions;
        let mut app = viewer_app_with_save();
        fill_slot_arrays(&mut app);

        let _ = handle(
            SaveFileViewerMessage::TableFieldChanged {
                key: TableKey::Slot(kind),
                field: "icon_x".into(),
                value: "9".into(),
            },
            &mut app,
        );

        let state = app.state.editors.save_file_viewers.get(&0).unwrap();
        assert_eq!(
            state
                .save_file
                .as_ref()
                .unwrap()
                .inventory_slots
                .belt_potions[0]
                .icon_x,
            0,
            "no selected row means nothing is edited"
        );
        assert!(!state.edit_history.can_undo());
    }

    #[test]
    fn test_arrow_key_navigation_moves_selection_back_and_forth() {
        use crate::view::editor::SpreadsheetMessage as SM;
        let cat = InventoryCategory::Heal;
        let mut app = viewer_app_with_save();
        // Two items so there is somewhere to navigate to.
        let _ = handle(SaveFileViewerMessage::InventoryAddItem(cat), &mut app);
        let _ = handle(SaveFileViewerMessage::InventoryAddItem(cat), &mut app);
        // The Inventory section with this category must be the visible table.
        let state = app.state.editors.save_file_viewers.get_mut(&0).unwrap();
        state.active_section = SaveFileSection::Inventory;
        state.inventory_category = Some(cat);
        state.inventory_filtered_indices.insert(cat, vec![0, 1]);
        select_inventory_row(&mut app, cat, 0);

        let _ = handle(
            SaveFileViewerMessage::Spreadsheet(SM::NavigateDown),
            &mut app,
        );
        assert_eq!(
            app.state.editors.save_file_viewers[&0].inventory_table_states[&cat].selected_orig,
            Some(1),
            "arrow down moves the selection to the next row"
        );

        let _ = handle(SaveFileViewerMessage::Spreadsheet(SM::NavigateUp), &mut app);
        assert_eq!(
            app.state.editors.save_file_viewers[&0].inventory_table_states[&cat].selected_orig,
            Some(0),
            "arrow up goes back to the previous row"
        );

        let _ = handle(
            SaveFileViewerMessage::Spreadsheet(SM::NavigateBottom),
            &mut app,
        );
        assert_eq!(
            app.state.editors.save_file_viewers[&0].inventory_table_states[&cat].selected_orig,
            Some(1),
            "End jumps to the last row"
        );

        let _ = handle(
            SaveFileViewerMessage::Spreadsheet(SM::NavigateTop),
            &mut app,
        );
        assert_eq!(
            app.state.editors.save_file_viewers[&0].inventory_table_states[&cat].selected_orig,
            Some(0),
            "Home jumps to the first row"
        );

        assert!(
            app.state.editors.save_file_viewers[&0].show_inspector,
            "keyboard navigation opens the inspector, like select_row"
        );
    }

    #[test]
    fn test_row_select_opens_inspector_pane() {
        use crate::editors::save_file_viewer::state::ViewerPaneContent;
        let cat = InventoryCategory::Heal;
        let mut app = viewer_app_with_save();
        let _ = handle(SaveFileViewerMessage::InventoryAddItem(cat), &mut app);
        {
            let state = app.state.editors.save_file_viewers.get_mut(&0).unwrap();
            state.inventory_filtered_indices.insert(cat, vec![0]);
        }

        let _ = handle(
            SaveFileViewerMessage::TableSelect {
                key: TableKey::Inventory(cat),
                visible_idx: 0,
            },
            &mut app,
        );

        let state = app.state.editors.save_file_viewers.get(&0).unwrap();
        assert!(state.show_inspector, "row select opens the inspector");
        let ps = state.viewer_pane_state.as_ref().expect("pane state");
        assert!(
            ps.iter()
                .any(|(_, c)| matches!(c, ViewerPaneContent::Inspector)),
            "the pane grid gains an Inspector pane"
        );
    }

    #[test]
    fn test_close_inspector_removes_the_inspector_pane() {
        use crate::editors::save_file_viewer::state::ViewerPaneContent;
        let cat = InventoryCategory::Heal;
        let mut app = viewer_app_with_save();
        let _ = handle(SaveFileViewerMessage::InventoryAddItem(cat), &mut app);
        {
            let state = app.state.editors.save_file_viewers.get_mut(&0).unwrap();
            state.inventory_filtered_indices.insert(cat, vec![0]);
        }
        let _ = handle(
            SaveFileViewerMessage::TableSelect {
                key: TableKey::Inventory(cat),
                visible_idx: 0,
            },
            &mut app,
        );
        assert!(app.state.editors.save_file_viewers[&0].show_inspector);

        let _ = handle(SaveFileViewerMessage::CloseInspector, &mut app);

        let state = app.state.editors.save_file_viewers.get(&0).unwrap();
        assert!(!state.show_inspector);
        let ps = state.viewer_pane_state.as_ref().expect("pane state");
        assert!(
            ps.iter()
                .all(|(_, c)| !matches!(c, ViewerPaneContent::Inspector)),
            "closing removes the Inspector pane, leaving only the table"
        );
    }

    #[test]
    fn test_loaded_initializes_pane_state_with_inspector_closed() {
        let mut app = viewer_app_with_save();
        let loaded = crate::editors::save_file_viewer::message::SaveFileLoaded {
            save_file: dispel_core::SaveFile::default(),
            map_names: std::collections::HashMap::new(),
        };
        let _ = handle(SaveFileViewerMessage::Loaded(0, Ok(loaded)), &mut app);

        let state = app.state.editors.save_file_viewers.get(&0).unwrap();
        assert!(state.viewer_pane_state.is_some());
        assert!(!state.show_inspector);
    }

    #[test]
    fn test_slot_field_undo_redo_via_registry() {
        let kind = SlotTableKind::InventoryPlacement;
        let mut app = viewer_app_with_save();
        fill_slot_arrays(&mut app);
        select_slot_row(&mut app, kind, 5);

        let _ = handle(
            SaveFileViewerMessage::TableFieldChanged {
                key: TableKey::Slot(kind),
                field: "item_instance_index".into(),
                value: "33".into(),
            },
            &mut app,
        );

        let _ = app.state.undo_active(EditorType::SaveFileViewer, 0);
        let state = &app.state.editors.save_file_viewers[&0];
        assert_eq!(
            state
                .save_file
                .as_ref()
                .unwrap()
                .inventory_slots
                .inventory_placement[5]
                .item_instance_index,
            0,
            "undo restores the old value"
        );
        assert!(
            !state.slot_display_caches[&kind][5].contains(&"33".to_string()),
            "undo rebuilds the display cache"
        );

        let _ = app.state.redo_active(EditorType::SaveFileViewer, 0);
        let state = &app.state.editors.save_file_viewers[&0];
        assert_eq!(
            state
                .save_file
                .as_ref()
                .unwrap()
                .inventory_slots
                .inventory_placement[5]
                .item_instance_index,
            33,
            "redo reapplies the edit"
        );
        assert!(
            state.slot_display_caches[&kind][5].contains(&"33".to_string()),
            "redo rebuilds the display cache"
        );
    }

    #[test]
    fn test_pending_placement_and_viewport_cell_rows_keep_sentinels() {
        let record = dispel_core::references::save_file::ExtraObjectTrailerRecord {
            item_category: 3,
            global_item_id: 4242,
            landing_draw_count: 1,
            landing_draw_limit: 3,
            category_table_index: 77,
            owner_player_id: 88,
            map_x: 123,
            map_y: 456,
            ..Default::default()
        };
        let rows = pending_placement_rows(&[record]);
        assert_eq!(rows[0][0], "3");
        assert_eq!(rows[0][2], "4242");
        assert_eq!(rows[0][4], "3");
        assert_eq!(rows[0][7], "123");

        let cell = dispel_core::references::save_file::MapViewportCell {
            screen_x: 11,
            screen_y: 22,
            map_x: 33,
            map_y: 44,
            map_tile_index: 55,
        };
        let rows = viewport_cell_rows(&[cell]);
        assert_eq!(rows[0][1], "11");
        assert_eq!(rows[0][5], "55");
    }

    #[test]
    fn test_runtime_and_session_row_builders_keep_sentinels() {
        let mut waypoint = vec![0u8; 16];
        waypoint[0..4].copy_from_slice(&0x1234u32.to_le_bytes());
        waypoint[4..8].copy_from_slice(&0x5678u32.to_le_bytes());
        let rows = waypoint_rows(&waypoint);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0][1], "4660");
        assert_eq!(rows[0][2], "22136");
        assert!(rows[0][3].starts_with("34 12 00 00 78 56"));

        let milestone = dispel_core::references::save_file::WalkMilestoneRecord {
            decal_ttl: 777,
            x: 11,
            y: 12,
            ..Default::default()
        };
        let rows = walk_milestone_rows(&[milestone]);
        assert_eq!(rows[0][0], "777");
        assert_eq!(rows[0][4], "11");

        let completion = dispel_core::references::save_file::WalkCompletionRecord {
            task_tag: 888,
            y: 13,
            ..Default::default()
        };
        let rows = walk_completion_rows(&[completion]);
        assert_eq!(rows[0][0], "888");
        assert_eq!(rows[0][5], "13");
    }

    fn table(width: f32) -> TableInteractionState {
        TableInteractionState {
            column_widths: vec![width],
            ..Default::default()
        }
    }

    /// A drag recorded on the character table must follow the shared resize
    /// messages and change only that table's width, even though the messages
    /// no longer name a table.
    #[test]
    fn test_shared_resize_messages_follow_resizing_key() {
        let kind = SlotTableKind::Equipment;
        let cat = InventoryCategory::Weapon;
        let state = SaveFileViewerState {
            resizing: Some(ResizeDrag {
                key: TableKey::Slot(kind),
                col: 0,
                anchor_width: 100.0,
                anchor_cursor_x: None,
            }),
            slot_table_states: [(kind, table(100.0))].into_iter().collect(),
            inventory_table_states: [(cat, table(100.0))].into_iter().collect(),
            ..Default::default()
        };
        let mut app = viewer_app(state);

        let _ = handle(SaveFileViewerMessage::TableResizeCursor(200.0), &mut app);
        assert_eq!(
            app.state.editors.save_file_viewers[&0].slot_table_states[&kind].column_widths[0],
            100.0,
            "first cursor event only sets the anchor"
        );

        let _ = handle(SaveFileViewerMessage::TableResizeCursor(225.0), &mut app);
        let viewer = &app.state.editors.save_file_viewers[&0];
        assert_eq!(
            viewer.slot_table_states[&kind].column_widths[0], 125.0,
            "character column follows the shared resize message"
        );
        assert_eq!(
            viewer.inventory_table_states[&cat].column_widths[0], 100.0,
            "inventory column must be untouched"
        );

        let _ = handle(SaveFileViewerMessage::TableEndResize, &mut app);
        assert!(app.state.editors.save_file_viewers[&0].resizing.is_none());
    }

    fn viewer_app_loaded() -> App {
        let mut app = viewer_app(SaveFileViewerState::default());
        let loaded = crate::editors::save_file_viewer::message::SaveFileLoaded {
            save_file: dispel_core::SaveFile::default(),
            map_names: std::collections::HashMap::new(),
        };
        let _ = handle(SaveFileViewerMessage::Loaded(0, Ok(loaded)), &mut app);
        app
    }

    fn select_post_event_row(app: &mut App, kind: PostEventTableKind, idx: usize) {
        let state = app.state.editors.save_file_viewers.get_mut(&0).unwrap();
        state
            .post_event_table_states
            .entry(kind)
            .or_default()
            .selected_orig = Some(idx);
    }

    #[test]
    fn test_post_event_scalar_edit_applies_history_and_dirty() {
        let mut app = viewer_app_loaded();
        let _ = handle(
            SaveFileViewerMessage::PostEventScalarChanged {
                field: "shake_frames_remaining".into(),
                value: "30".into(),
            },
            &mut app,
        );

        let state = app.state.editors.save_file_viewers.get(&0).unwrap();
        assert_eq!(
            state
                .save_file
                .as_ref()
                .unwrap()
                .post_events
                .shake_frames_remaining,
            30
        );
        assert!(state.edit_history.can_undo());
        assert!(app.state.workspace.tabs[0].modified);
    }

    #[test]
    fn test_post_event_scalar_invalid_rejected_without_history() {
        let mut app = viewer_app_loaded();
        let _ = handle(
            SaveFileViewerMessage::PostEventScalarChanged {
                field: "shake_active".into(),
                value: "abc".into(),
            },
            &mut app,
        );

        let state = app.state.editors.save_file_viewers.get(&0).unwrap();
        assert_eq!(
            state.save_file.as_ref().unwrap().post_events.shake_active,
            0
        );
        assert!(!state.edit_history.can_undo());
        assert!(state.status_msg.as_deref().unwrap().contains("expects"));
        assert!(!app.state.workspace.tabs[0].modified);
    }

    #[test]
    fn test_post_event_table_select_opens_inspector_and_activates_kind() {
        let kind = PostEventTableKind::CompanionPresence;
        let mut app = viewer_app_loaded();
        let _ = handle(
            SaveFileViewerMessage::TableSelect {
                key: kind.table_key(),
                visible_idx: 3,
            },
            &mut app,
        );

        let state = app.state.editors.save_file_viewers.get(&0).unwrap();
        // CompanionPresence lives in the Party Members tab.
        assert_eq!(state.active_companion_kind, kind);
        assert_eq!(state.post_event_table_states[&kind].selected_orig, Some(3));
        assert!(
            state.show_inspector,
            "selecting a row opens the inspector aside"
        );
    }

    #[test]
    fn test_post_event_field_edit_applies_rebuilds_cache_and_history() {
        let kind = PostEventTableKind::CompanionPresence;
        let mut app = viewer_app_loaded();
        select_post_event_row(&mut app, kind, 2);

        let _ = handle(
            SaveFileViewerMessage::TableFieldChanged {
                key: kind.table_key(),
                field: "presence".into(),
                value: "1".into(),
            },
            &mut app,
        );

        let state = app.state.editors.save_file_viewers.get(&0).unwrap();
        assert_eq!(
            state
                .save_file
                .as_ref()
                .unwrap()
                .post_events
                .recruitable_companion_world_presence[2],
            1
        );
        assert_eq!(
            state.presence_cache[2][1], "1",
            "display cache is rebuilt after the edit"
        );
        assert!(state.edit_history.can_undo());
        assert!(app.state.workspace.tabs[0].modified);
    }

    #[test]
    fn test_post_event_field_edit_invalid_rejected_without_history() {
        let kind = PostEventTableKind::DismissedProgression;
        let mut app = viewer_app_loaded();
        select_post_event_row(&mut app, kind, 0);
        let history_len = app.state.editors.save_file_viewers[&0]
            .edit_history
            .undo_stack()
            .len();

        let _ = handle(
            SaveFileViewerMessage::TableFieldChanged {
                key: kind.table_key(),
                field: "companion_level".into(),
                value: "300".into(),
            },
            &mut app,
        );

        let state = app.state.editors.save_file_viewers.get(&0).unwrap();
        assert_eq!(
            state
                .save_file
                .as_ref()
                .unwrap()
                .post_events
                .dismissed_companion_progression[0]
                .companion_level,
            0
        );
        assert_eq!(state.edit_history.undo_stack().len(), history_len);
        assert!(state.status_msg.as_deref().unwrap().contains("expects"));
    }

    #[test]
    fn test_post_event_field_edit_undo_redo_via_registry() {
        let kind = PostEventTableKind::CompanionPresence;
        let mut app = viewer_app_loaded();
        select_post_event_row(&mut app, kind, 4);

        let _ = handle(
            SaveFileViewerMessage::TableFieldChanged {
                key: kind.table_key(),
                field: "presence".into(),
                value: "1".into(),
            },
            &mut app,
        );
        assert_eq!(
            app.state.editors.save_file_viewers[&0]
                .save_file
                .as_ref()
                .unwrap()
                .post_events
                .recruitable_companion_world_presence[4],
            1
        );

        let _ = app.state.undo_active(EditorType::SaveFileViewer, 0);
        let state = &app.state.editors.save_file_viewers[&0];
        assert_eq!(
            state
                .save_file
                .as_ref()
                .unwrap()
                .post_events
                .recruitable_companion_world_presence[4],
            0,
            "undo restores the old value"
        );
        assert_eq!(
            state.presence_cache[4][1], "0",
            "undo rebuilds the display cache"
        );

        let _ = app.state.redo_active(EditorType::SaveFileViewer, 0);
        let state = &app.state.editors.save_file_viewers[&0];
        assert_eq!(
            state
                .save_file
                .as_ref()
                .unwrap()
                .post_events
                .recruitable_companion_world_presence[4],
            1,
            "redo reapplies the edit"
        );
        assert_eq!(state.presence_cache[4][1], "1");
    }

    #[test]
    fn test_companion_table_navigation_in_party_members_moves_selection() {
        let kind = PostEventTableKind::CompanionPresence;
        let mut app = viewer_app_loaded();
        {
            let state = app.state.editors.save_file_viewers.get_mut(&0).unwrap();
            state.active_section = SaveFileSection::PartyMembers;
            state.party_sub_view = PartySubView::Companions;
            state.active_companion_kind = kind;
        }
        select_post_event_row(&mut app, kind, 0);

        let _ = handle(
            SaveFileViewerMessage::Spreadsheet(
                crate::view::editor::SpreadsheetMessage::NavigateDown,
            ),
            &mut app,
        );

        let state = app.state.editors.save_file_viewers.get(&0).unwrap();
        assert_eq!(
            state.post_event_table_states[&kind].selected_orig,
            Some(1),
            "arrow navigation moves the selection in the Party Members tab"
        );
    }

    #[test]
    fn test_walk_decal_navigation_in_runtime_tab_moves_selection() {
        // A default save has 8 dismissed-companion rows but no walk
        // milestones; navigate the walk table with a row pushed into it.
        use dispel_core::references::save_file::WalkMilestoneRecord;
        let kind = PostEventTableKind::WalkMilestones;
        let mut app = viewer_app_loaded();
        {
            let state = app.state.editors.save_file_viewers.get_mut(&0).unwrap();
            state
                .save_file
                .as_mut()
                .unwrap()
                .post_events
                .walk_milestones = vec![WalkMilestoneRecord::default(); 2];
            state.rebuild_post_event_caches();
            state.active_section = SaveFileSection::Runtime;
            state.runtime_sub_view = RuntimeSubView::WalkDecals;
            state.active_walk_kind = kind;
        }
        select_post_event_row(&mut app, kind, 0);

        let _ = handle(
            SaveFileViewerMessage::Spreadsheet(
                crate::view::editor::SpreadsheetMessage::NavigateDown,
            ),
            &mut app,
        );

        let state = app.state.editors.save_file_viewers.get(&0).unwrap();
        assert_eq!(
            state.post_event_table_states[&kind].selected_orig,
            Some(1),
            "arrow navigation moves the selection in the Runtime tab walk decals"
        );
    }

    #[test]
    fn test_walk_decal_table_select_activates_walk_kind_in_runtime_tab() {
        let kind = PostEventTableKind::WalkMilestones;
        let mut app = viewer_app_loaded();
        let _ = handle(
            SaveFileViewerMessage::TableSelect {
                key: kind.table_key(),
                visible_idx: 0,
            },
            &mut app,
        );
        let state = app.state.editors.save_file_viewers.get(&0).unwrap();
        assert_eq!(state.active_walk_kind, kind);
        assert_eq!(state.runtime_sub_view, RuntimeSubView::Overview);
        let _ = handle(
            SaveFileViewerMessage::SelectRuntimeSubView(RuntimeSubView::WalkDecals),
            &mut app,
        );
        assert_eq!(
            app.state.editors.save_file_viewers[&0].runtime_sub_view,
            RuntimeSubView::WalkDecals
        );
    }

    fn viewer_app_loaded_with(save: dispel_core::SaveFile) -> App {
        let mut app = viewer_app(SaveFileViewerState::default());
        let loaded = crate::editors::save_file_viewer::message::SaveFileLoaded {
            save_file: save,
            map_names: std::collections::HashMap::new(),
        };
        let _ = handle(SaveFileViewerMessage::Loaded(0, Ok(loaded)), &mut app);
        app
    }

    fn save_with_map() -> dispel_core::SaveFile {
        use dispel_core::references::save_file::{DrawItemEditItem, MapSectionData, MonsterRecord};
        let mut save = dispel_core::SaveFile::default();
        let mut map = MapSectionData {
            map_id: 7,
            ..Default::default()
        };
        map.draw_items_edit.push(DrawItemEditItem {
            name: "Gem".into(),
            defense: 3,
            ..Default::default()
        });
        map.draw_items_edit.push(DrawItemEditItem::default());
        map.monsters.push(MonsterRecord {
            hp_current: 42,
            ..Default::default()
        });
        save.maps.push(map);
        save
    }

    fn select_map_row(app: &mut App, map: usize, kind: MapsTableKind, idx: usize) {
        let state = app.state.editors.save_file_viewers.get_mut(&0).unwrap();
        state
            .maps_table_states
            .get_mut(map)
            .and_then(|m| m.get_mut(&kind))
            .unwrap()
            .selected_orig = Some(idx);
    }

    #[test]
    fn test_maps_table_select_opens_inspector_and_sets_selection() {
        let kind = MapsTableKind::Edit;
        let mut app = viewer_app_loaded_with(save_with_map());
        let _ = handle(SaveFileViewerMessage::SelectMap(0), &mut app);
        let _ = handle(
            SaveFileViewerMessage::TableSelect {
                key: TableKey::Map(0, kind),
                visible_idx: 1,
            },
            &mut app,
        );

        let state = app.state.editors.save_file_viewers.get(&0).unwrap();
        assert_eq!(state.maps_table_states[0][&kind].selected_orig, Some(1));
        assert!(state.show_inspector, "row select opens the inspector aside");
    }

    #[test]
    fn test_map_field_edit_applies_rebuilds_cache_history_dirty() {
        let kind = MapsTableKind::Edit;
        let mut app = viewer_app_loaded_with(save_with_map());
        let _ = handle(SaveFileViewerMessage::SelectMap(0), &mut app);
        select_map_row(&mut app, 0, kind, 0);

        let _ = handle(
            SaveFileViewerMessage::TableFieldChanged {
                key: TableKey::Map(0, kind),
                field: "defense".into(),
                value: "9".into(),
            },
            &mut app,
        );

        let state = app.state.editors.save_file_viewers.get(&0).unwrap();
        assert_eq!(
            state.save_file.as_ref().unwrap().maps[0].draw_items_edit[0].defense,
            9
        );
        assert!(
            state.maps_display_caches[0]
                .draw_items_edit
                .iter()
                .any(|row| row.contains(&"9".to_string())),
            "display cache is rebuilt after the edit"
        );
        assert!(state.edit_history.can_undo());
        assert!(app.state.workspace.tabs[0].modified);
    }

    #[test]
    fn test_map_field_edit_invalid_rejected_without_history() {
        let kind = MapsTableKind::Edit;
        let mut app = viewer_app_loaded_with(save_with_map());
        let _ = handle(SaveFileViewerMessage::SelectMap(0), &mut app);
        select_map_row(&mut app, 0, kind, 0);
        let history_len = app.state.editors.save_file_viewers[&0]
            .edit_history
            .undo_stack()
            .len();

        let _ = handle(
            SaveFileViewerMessage::TableFieldChanged {
                key: TableKey::Map(0, kind),
                field: "defense".into(),
                value: "40000".into(),
            },
            &mut app,
        );

        let state = app.state.editors.save_file_viewers.get(&0).unwrap();
        assert_eq!(
            state.save_file.as_ref().unwrap().maps[0].draw_items_edit[0].defense,
            3
        );
        assert_eq!(state.edit_history.undo_stack().len(), history_len);
        assert!(state.status_msg.as_deref().unwrap().contains("expects"));
        assert!(!app.state.workspace.tabs[0].modified);
    }

    #[test]
    fn test_map_field_edit_undo_redo_via_registry() {
        let kind = MapsTableKind::Monsters;
        let mut app = viewer_app_loaded_with(save_with_map());
        let _ = handle(SaveFileViewerMessage::SelectMap(0), &mut app);
        select_map_row(&mut app, 0, kind, 0);

        let _ = handle(
            SaveFileViewerMessage::TableFieldChanged {
                key: TableKey::Map(0, kind),
                field: "hp_current".into(),
                value: "99".into(),
            },
            &mut app,
        );
        assert_eq!(
            app.state.editors.save_file_viewers[&0]
                .save_file
                .as_ref()
                .unwrap()
                .maps[0]
                .monsters[0]
                .hp_current,
            99
        );

        let _ = app.state.undo_active(EditorType::SaveFileViewer, 0);
        let state = &app.state.editors.save_file_viewers[&0];
        assert_eq!(
            state.save_file.as_ref().unwrap().maps[0].monsters[0].hp_current,
            42,
            "undo restores the old value"
        );
        assert_eq!(
            state.maps_display_caches[0].monsters[0][5], "42",
            "undo rebuilds the map display cache"
        );

        let _ = app.state.redo_active(EditorType::SaveFileViewer, 0);
        let state = &app.state.editors.save_file_viewers[&0];
        assert_eq!(
            state.save_file.as_ref().unwrap().maps[0].monsters[0].hp_current,
            99,
            "redo reapplies the edit"
        );
    }

    #[test]
    fn test_map_navigation_in_maps_section_moves_selection() {
        let kind = MapsTableKind::Edit;
        let mut app = viewer_app_loaded_with(save_with_map());
        {
            let state = app.state.editors.save_file_viewers.get_mut(&0).unwrap();
            state.active_section = SaveFileSection::Maps;
            state.selected_map = Some(0);
            state.selected_entity_kind = kind;
        }
        select_map_row(&mut app, 0, kind, 0);

        let _ = handle(
            SaveFileViewerMessage::Spreadsheet(
                crate::view::editor::SpreadsheetMessage::NavigateDown,
            ),
            &mut app,
        );

        let state = app.state.editors.save_file_viewers.get(&0).unwrap();
        assert_eq!(
            state.maps_table_states[0][&kind].selected_orig,
            Some(1),
            "arrow navigation moves the selection in the Maps section"
        );
    }

    fn save_with_events_and_journal() -> dispel_core::SaveFile {
        use dispel_core::references::save_file::{EventRecord, JournalEntry};
        let mut save = dispel_core::SaveFile::default();
        save.events.push(EventRecord {
            event_id: 5,
            event_type: 2,
            script_filename: "ev_05.scr".into(),
            quest_threshold: 3,
            ..Default::default()
        });
        save.events.push(EventRecord::default());
        save.journal.main.push(JournalEntry {
            entry_index: 0,
            cached_quest_title: "Find the amulet".into(),
            quest_id: 7,
            is_completed: 0,
            ..Default::default()
        });
        save.journal.main.push(JournalEntry::default());
        save
    }

    #[test]
    fn test_events_table_select_opens_inspector_and_sets_selection() {
        let mut app = viewer_app_loaded_with(save_with_events_and_journal());
        let _ = handle(
            SaveFileViewerMessage::TableSelect {
                key: TableKey::Events,
                visible_idx: 1,
            },
            &mut app,
        );
        let state = app.state.editors.save_file_viewers.get(&0).unwrap();
        assert_eq!(state.events_table_state.selected_orig, Some(1));
        assert!(state.show_inspector, "row select opens the inspector aside");
    }

    #[test]
    fn test_event_field_edit_applies_rebuilds_cache_history_dirty() {
        let mut app = viewer_app_loaded_with(save_with_events_and_journal());
        let _ = handle(
            SaveFileViewerMessage::TableSelect {
                key: TableKey::Events,
                visible_idx: 0,
            },
            &mut app,
        );
        let _ = handle(
            SaveFileViewerMessage::TableFieldChanged {
                key: TableKey::Events,
                field: "quest_threshold".into(),
                value: "9".into(),
            },
            &mut app,
        );
        let state = app.state.editors.save_file_viewers.get(&0).unwrap();
        assert_eq!(
            state.save_file.as_ref().unwrap().events[0].quest_threshold,
            9
        );
        assert_eq!(state.events_display_cache[0][4], "9");
        assert!(state.edit_history.can_undo());
        assert!(app.state.workspace.tabs[0].modified);
    }

    #[test]
    fn test_event_field_invalid_rejected_without_history() {
        let mut app = viewer_app_loaded_with(save_with_events_and_journal());
        let _ = handle(
            SaveFileViewerMessage::TableSelect {
                key: TableKey::Events,
                visible_idx: 0,
            },
            &mut app,
        );
        let history_len = app.state.editors.save_file_viewers[&0]
            .edit_history
            .undo_stack()
            .len();
        let _ = handle(
            SaveFileViewerMessage::TableFieldChanged {
                key: TableKey::Events,
                field: "event_type".into(),
                value: "abc".into(),
            },
            &mut app,
        );
        let state = app.state.editors.save_file_viewers.get(&0).unwrap();
        assert_eq!(state.save_file.as_ref().unwrap().events[0].event_type, 2);
        assert_eq!(state.edit_history.undo_stack().len(), history_len);
        assert!(state.status_msg.as_deref().unwrap().contains("expects"));
    }

    #[test]
    fn test_event_field_edit_undo_redo_via_registry() {
        let mut app = viewer_app_loaded_with(save_with_events_and_journal());
        let _ = handle(
            SaveFileViewerMessage::TableSelect {
                key: TableKey::Events,
                visible_idx: 0,
            },
            &mut app,
        );
        let _ = handle(
            SaveFileViewerMessage::TableFieldChanged {
                key: TableKey::Events,
                field: "event_id".into(),
                value: "77".into(),
            },
            &mut app,
        );
        assert_eq!(
            app.state.editors.save_file_viewers[&0]
                .save_file
                .as_ref()
                .unwrap()
                .events[0]
                .event_id,
            77
        );

        let _ = app.state.undo_active(EditorType::SaveFileViewer, 0);
        let state = &app.state.editors.save_file_viewers[&0];
        assert_eq!(state.save_file.as_ref().unwrap().events[0].event_id, 5);
        assert_eq!(state.events_display_cache[0][0], "5");

        let _ = app.state.redo_active(EditorType::SaveFileViewer, 0);
        let state = &app.state.editors.save_file_viewers[&0];
        assert_eq!(state.save_file.as_ref().unwrap().events[0].event_id, 77);
        assert_eq!(state.events_display_cache[0][0], "77");
    }

    #[test]
    fn test_events_navigation_in_scripts_subview_moves_selection() {
        let mut app = viewer_app_loaded_with(save_with_events_and_journal());
        {
            let state = app.state.editors.save_file_viewers.get_mut(&0).unwrap();
            state.active_section = SaveFileSection::Events;
            state.events_table_state.selected_orig = Some(0);
        }
        let _ = handle(
            SaveFileViewerMessage::Spreadsheet(
                crate::view::editor::SpreadsheetMessage::NavigateDown,
            ),
            &mut app,
        );
        let state = app.state.editors.save_file_viewers.get(&0).unwrap();
        assert_eq!(state.events_table_state.selected_orig, Some(1));
    }

    #[test]
    fn test_journal_table_select_opens_inspector_and_field_edit_works() {
        let section = JournalSection::Main;
        let mut app = viewer_app_loaded_with(save_with_events_and_journal());
        let _ = handle(
            SaveFileViewerMessage::TableSelect {
                key: TableKey::Journal(section),
                visible_idx: 0,
            },
            &mut app,
        );
        {
            let state = app.state.editors.save_file_viewers.get(&0).unwrap();
            assert_eq!(state.journal_table_states[&section].selected_orig, Some(0));
            assert!(state.show_inspector);
        }
        let _ = handle(
            SaveFileViewerMessage::TableFieldChanged {
                key: TableKey::Journal(section),
                field: "quest_id".into(),
                value: "12".into(),
            },
            &mut app,
        );
        let state = app.state.editors.save_file_viewers.get(&0).unwrap();
        assert_eq!(
            state.save_file.as_ref().unwrap().journal.main[0].quest_id,
            12
        );
        assert_eq!(state.journal_display_caches[&section][0][2], "12");
        assert!(state.edit_history.can_undo());
        assert!(app.state.workspace.tabs[0].modified);
    }

    #[test]
    fn test_journal_field_edit_invalid_and_undo_redo() {
        let section = JournalSection::Main;
        let mut app = viewer_app_loaded_with(save_with_events_and_journal());
        let _ = handle(
            SaveFileViewerMessage::TableSelect {
                key: TableKey::Journal(section),
                visible_idx: 0,
            },
            &mut app,
        );
        let _ = handle(
            SaveFileViewerMessage::TableFieldChanged {
                key: TableKey::Journal(section),
                field: "quest_id".into(),
                value: "300".into(),
            },
            &mut app,
        );
        {
            let state = app.state.editors.save_file_viewers.get(&0).unwrap();
            assert_eq!(
                state.save_file.as_ref().unwrap().journal.main[0].quest_id,
                7
            );
            assert!(!state.edit_history.can_undo());
            assert!(state.status_msg.as_deref().unwrap().contains("expects"));
        }

        let _ = handle(
            SaveFileViewerMessage::TableFieldChanged {
                key: TableKey::Journal(section),
                field: "is_completed".into(),
                value: "1".into(),
            },
            &mut app,
        );
        let _ = app.state.undo_active(EditorType::SaveFileViewer, 0);
        let state = &app.state.editors.save_file_viewers[&0];
        assert_eq!(
            state.save_file.as_ref().unwrap().journal.main[0].is_completed,
            0,
            "undo restores the old value"
        );
        assert_eq!(state.journal_display_caches[&section][0][5], "0");
        let _ = app.state.redo_active(EditorType::SaveFileViewer, 0);
        assert_eq!(
            app.state.editors.save_file_viewers[&0]
                .save_file
                .as_ref()
                .unwrap()
                .journal
                .main[0]
                .is_completed,
            1
        );
    }

    #[test]
    fn test_journal_navigation_moves_selection() {
        let section = JournalSection::Main;
        let mut app = viewer_app_loaded_with(save_with_events_and_journal());
        {
            let state = app.state.editors.save_file_viewers.get_mut(&0).unwrap();
            state.active_section = SaveFileSection::Journal;
            state.journal_section = section;
            state
                .journal_table_states
                .get_mut(&section)
                .unwrap()
                .selected_orig = Some(0);
        }
        let _ = handle(
            SaveFileViewerMessage::Spreadsheet(
                crate::view::editor::SpreadsheetMessage::NavigateDown,
            ),
            &mut app,
        );
        let state = app.state.editors.save_file_viewers.get(&0).unwrap();
        assert_eq!(state.journal_table_states[&section].selected_orig, Some(1));
    }

    fn save_with_spells() -> dispel_core::SaveFile {
        let mut save = dispel_core::SaveFile::default();
        save.learned_spells.spells = vec![0; 41];
        save.learned_spells.spells[0] = 1;
        save.learned_spells.spells[2] = 0x13;
        save
    }

    #[test]
    fn test_spells_table_select_opens_inspector_and_sets_selection() {
        let mut app = viewer_app_loaded_with(save_with_spells());
        let _ = handle(
            SaveFileViewerMessage::TableSelect {
                key: TableKey::Spells,
                visible_idx: 2,
            },
            &mut app,
        );
        let state = app.state.editors.save_file_viewers.get(&0).unwrap();
        assert_eq!(state.spells_table_state.selected_orig, Some(2));
        assert!(state.show_inspector);
        assert_eq!(state.spells_cache.len(), 41, "one row per spell slot");
        assert_eq!(state.spells_cache[0][0], "1", "slot 0 = spell id 1");
    }

    #[test]
    fn test_spell_field_edit_applies_rebuilds_cache_history_dirty() {
        let mut app = viewer_app_loaded_with(save_with_spells());
        let _ = handle(
            SaveFileViewerMessage::TableSelect {
                key: TableKey::Spells,
                visible_idx: 4,
            },
            &mut app,
        );
        let _ = handle(
            SaveFileViewerMessage::TableFieldChanged {
                key: TableKey::Spells,
                field: "learned".into(),
                value: "1".into(),
            },
            &mut app,
        );
        let state = app.state.editors.save_file_viewers.get(&0).unwrap();
        assert_eq!(
            state.save_file.as_ref().unwrap().learned_spells.spells[4],
            1
        );
        assert_eq!(state.spells_cache[4][1], "1");
        assert!(state.edit_history.can_undo());
        assert!(app.state.workspace.tabs[0].modified);
    }

    #[test]
    fn test_spell_field_invalid_rejected_without_history() {
        let mut app = viewer_app_loaded_with(save_with_spells());
        let _ = handle(
            SaveFileViewerMessage::TableSelect {
                key: TableKey::Spells,
                visible_idx: 0,
            },
            &mut app,
        );
        let _ = handle(
            SaveFileViewerMessage::TableFieldChanged {
                key: TableKey::Spells,
                field: "learned".into(),
                value: "300".into(),
            },
            &mut app,
        );
        let state = app.state.editors.save_file_viewers.get(&0).unwrap();
        assert_eq!(
            state.save_file.as_ref().unwrap().learned_spells.spells[0],
            1
        );
        assert!(!state.edit_history.can_undo());
        assert!(state.status_msg.as_deref().unwrap().contains("expects"));
    }

    #[test]
    fn test_spell_field_undo_redo_via_registry() {
        let mut app = viewer_app_loaded_with(save_with_spells());
        let _ = handle(
            SaveFileViewerMessage::TableSelect {
                key: TableKey::Spells,
                visible_idx: 0,
            },
            &mut app,
        );
        let _ = handle(
            SaveFileViewerMessage::TableFieldChanged {
                key: TableKey::Spells,
                field: "learned".into(),
                value: "0".into(),
            },
            &mut app,
        );
        assert_eq!(
            app.state.editors.save_file_viewers[&0]
                .save_file
                .as_ref()
                .unwrap()
                .learned_spells
                .spells[0],
            0
        );

        let _ = app.state.undo_active(EditorType::SaveFileViewer, 0);
        let state = &app.state.editors.save_file_viewers[&0];
        assert_eq!(
            state.save_file.as_ref().unwrap().learned_spells.spells[0],
            1
        );
        assert_eq!(state.spells_cache[0][1], "1");

        let _ = app.state.redo_active(EditorType::SaveFileViewer, 0);
        assert_eq!(
            app.state.editors.save_file_viewers[&0]
                .save_file
                .as_ref()
                .unwrap()
                .learned_spells
                .spells[0],
            0
        );
    }

    #[test]
    fn test_spells_navigation_moves_selection() {
        let mut app = viewer_app_loaded_with(save_with_spells());
        {
            let state = app.state.editors.save_file_viewers.get_mut(&0).unwrap();
            state.active_section = SaveFileSection::Spells;
            state.spells_table_state.selected_orig = Some(0);
        }
        let _ = handle(
            SaveFileViewerMessage::Spreadsheet(
                crate::view::editor::SpreadsheetMessage::NavigateDown,
            ),
            &mut app,
        );
        let state = app.state.editors.save_file_viewers.get(&0).unwrap();
        assert_eq!(state.spells_table_state.selected_orig, Some(1));
    }

    #[test]
    fn test_selected_spell_ui_index_edit_applies_history_dirty() {
        let mut app = viewer_app_loaded_with(save_with_spells());
        let _ = handle(
            SaveFileViewerMessage::SelectedSpellUiIndexChanged { value: "7".into() },
            &mut app,
        );
        let state = app.state.editors.save_file_viewers.get(&0).unwrap();
        assert_eq!(
            state
                .save_file
                .as_ref()
                .unwrap()
                .character_identity
                .selected_spell_ui_index,
            7
        );
        assert!(state.edit_history.can_undo());
        assert!(app.state.workspace.tabs[0].modified);
    }

    #[test]
    fn test_selected_spell_ui_index_invalid_rejected_and_undo_redo() {
        let mut app = viewer_app_loaded_with(save_with_spells());
        let _ = handle(
            SaveFileViewerMessage::SelectedSpellUiIndexChanged {
                value: "70000".into(),
            },
            &mut app,
        );
        {
            let state = app.state.editors.save_file_viewers.get(&0).unwrap();
            assert_eq!(
                state
                    .save_file
                    .as_ref()
                    .unwrap()
                    .character_identity
                    .selected_spell_ui_index,
                0
            );
            assert!(!state.edit_history.can_undo());
            assert!(state.status_msg.as_deref().unwrap().contains("expects"));
        }

        let _ = handle(
            SaveFileViewerMessage::SelectedSpellUiIndexChanged { value: "5".into() },
            &mut app,
        );
        let _ = app.state.undo_active(EditorType::SaveFileViewer, 0);
        let state = &app.state.editors.save_file_viewers[&0];
        assert_eq!(
            state
                .save_file
                .as_ref()
                .unwrap()
                .character_identity
                .selected_spell_ui_index,
            0,
            "undo restores the old UI index"
        );
        let _ = app.state.redo_active(EditorType::SaveFileViewer, 0);
        assert_eq!(
            app.state.editors.save_file_viewers[&0]
                .save_file
                .as_ref()
                .unwrap()
                .character_identity
                .selected_spell_ui_index,
            5,
            "redo reapplies"
        );
    }
}
