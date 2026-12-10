use crate::components::edit_history::{EditAction, EditHistory};
use crate::components::filter::{ColumnFilterOption, GlobalFilterMode};
use crate::editors::save_file_viewer::message::TableKey;
use gui_widgets::TableColumn;
use gui_widgets::components::paragraph_cache::ParagraphCache;
use iced::widget::pane_grid::{self, Pane};
use std::collections::{HashMap, HashSet};
use std::time::Instant;

/// Pane content of the viewer's editor pane grid (table + inspector aside),
/// mirroring the spreadsheet's `SpreadsheetPaneContent`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewerPaneContent {
    Table,
    Inspector,
}

/// Section tabs displayed in the save file viewer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SaveFileSection {
    Overview,
    Maps,
    SavedViewport,
    Stats,
    Inventory,
    PartyMembers,
    Spells,
    Runtime,
    Events,
    Journal,
}

impl SaveFileSection {
    /// Human-readable label for each section tab.
    pub fn label(&self) -> &'static str {
        match self {
            SaveFileSection::Overview => "Overview",
            SaveFileSection::Maps => "Maps",
            SaveFileSection::SavedViewport => "Saved Viewport",
            SaveFileSection::Stats => "Stats",
            SaveFileSection::Inventory => "Inventory",
            SaveFileSection::PartyMembers => "Party Members",
            SaveFileSection::Spells => "Spells",
            SaveFileSection::Runtime => "Runtime",
            SaveFileSection::Events => "Events",
            SaveFileSection::Journal => "Journal",
        }
    }

    /// All sections in display order.
    pub fn all() -> &'static [SaveFileSection] {
        use SaveFileSection::*;
        &[
            Overview,
            Maps,
            SavedViewport,
            Stats,
            Inventory,
            PartyMembers,
            Spells,
            Runtime,
            Events,
            Journal,
        ]
    }
}

/// Sub-view shown inside the Inventory section.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InventorySubView {
    Items,
    Slots,
}

impl InventorySubView {
    pub fn all() -> &'static [InventorySubView] {
        &[InventorySubView::Items, InventorySubView::Slots]
    }

    pub fn label(&self) -> &'static str {
        match self {
            InventorySubView::Items => "Items",
            InventorySubView::Slots => "Slots",
        }
    }
}

/// Sub-view shown inside the Runtime section.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuntimeSubView {
    Overview,
    Waypoints,
    CameraShake,
    WalkDecals,
}

impl RuntimeSubView {
    pub fn all() -> &'static [RuntimeSubView] {
        &[
            RuntimeSubView::Overview,
            RuntimeSubView::Waypoints,
            RuntimeSubView::CameraShake,
            RuntimeSubView::WalkDecals,
        ]
    }

    pub fn label(&self) -> &'static str {
        match self {
            RuntimeSubView::Overview => "Overview",
            RuntimeSubView::Waypoints => "Waypoints",
            RuntimeSubView::CameraShake => "Camera Shake",
            RuntimeSubView::WalkDecals => "Walk Decals",
        }
    }
}

/// Sub-view shown inside the Party Members section.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PartySubView {
    Members,
    Companions,
}

impl PartySubView {
    pub fn all() -> &'static [PartySubView] {
        &[PartySubView::Members, PartySubView::Companions]
    }

    pub fn label(&self) -> &'static str {
        match self {
            PartySubView::Members => "Members",
            PartySubView::Companions => "Companions",
        }
    }
}

/// Sub-view shown inside the Saved Viewport section.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewportSubView {
    Detail,
    Cells,
    /// The map preview of the active map (loaded on demand).
    Map,
}

/// Identifies one of the entity tables rendered for a map.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MapsTableKind {
    Monsters,
    Npcs,
    ExtraObjects,
    Weapon,
    Heal,
    Edit,
    Misc,
    Event,
    PendingPlacements,
}

impl MapsTableKind {
    /// Human-readable label for each table kind.
    pub fn label(&self) -> &'static str {
        use MapsTableKind::*;
        match self {
            Monsters => "Monsters",
            Npcs => "NPCs",
            ExtraObjects => "Extra Objects",
            Weapon => "Weapons",
            Heal => "Heals",
            Edit => "Edits",
            Misc => "Misc",
            Event => "Events",
            PendingPlacements => "Pending Drops",
        }
    }

    /// All table kinds in the order they are rendered for a map.
    pub fn all() -> &'static [MapsTableKind] {
        use MapsTableKind::*;
        &[
            Monsters,
            Npcs,
            ExtraObjects,
            Weapon,
            Heal,
            Edit,
            Misc,
            Event,
            PendingPlacements,
        ]
    }

    /// Default column layout (widths + labels) for this table kind.
    /// `sort`/`has_filter` are left at their defaults; the view overrides
    /// `width_px` from the per-table state and `sort` from the active sort.
    pub fn default_columns(&self) -> Vec<TableColumn> {
        use MapsTableKind::*;
        let defs: &[(&str, f32)] = match self {
            Monsters => &[
                ("ai_action_state", 60.0),
                ("record_index", 60.0),
                ("sprite_frame_id", 60.0),
                ("name", 160.0),
                ("monster_db_id", 60.0),
                ("hp_current", 60.0),
                ("hp_maximum", 60.0),
                ("mp_current", 60.0),
                ("mp_maximum", 60.0),
                ("attack_cooldown_ticks", 60.0),
                ("hit_rate", 60.0),
                ("dodge_rate", 60.0),
                ("offense_rate", 60.0),
                ("defense_rate", 60.0),
                ("magic_rate", 60.0),
                ("is_undead", 60.0),
                ("has_blood", 60.0),
                ("monster_ai_type", 60.0),
                ("experience_on_kill", 60.0),
                ("gold_drop_on_kill", 60.0),
                ("distance_range_size", 60.0),
                ("detection_sight_size", 60.0),
                ("aggression_flag", 60.0),
                ("spell_slot_1", 60.0),
                ("spell_slot_2", 60.0),
                ("spell_slot_3", 60.0),
                ("oversize", 60.0),
                ("magic_level", 60.0),
                ("patrol_countdown", 60.0),
                ("behavior_flag", 60.0),
                ("ai_state", 60.0),
                ("ai_sub_state", 60.0),
                ("movement_direction", 60.0),
                ("target_position_x", 60.0),
                ("target_position_y", 60.0),
                ("status_effect_ticks_remaining", 60.0),
                ("status_effect_type", 60.0),
                ("polymorph_transition_gate", 60.0),
                ("combat_target_entity_index", 60.0),
                ("event_id_on_kill", 60.0),
                ("status_effect_parameter", 60.0),
                ("current_position_x", 60.0),
                ("current_position_y", 60.0),
                ("spawn_position_x", 60.0),
                ("spawn_position_y", 60.0),
                ("path_target_x", 60.0),
                ("path_target_y", 60.0),
                ("render_direction_flag", 60.0),
                ("cell_offset_x", 60.0),
                ("cell_offset_y", 60.0),
                ("own_entity_id", 60.0),
                ("marker_byte", 60.0),
                ("movement_animation_frame", 60.0),
                ("dead_or_removed_flag", 60.0),
                ("sprite_render_override_pending", 60.0),
                ("movement_animation_frame_count", 60.0),
                ("periodic_status_animation_timer", 60.0),
                ("status_effect_animation_frame", 60.0),
                ("status_effect_animation_active", 60.0),
                ("status_effect_animation_ticks_remaining", 60.0),
                ("ground_effect_animation_active", 60.0),
                ("ground_effect_animation_frame", 60.0),
                ("selected_spell_id", 60.0),
                ("path_buffer_length", 60.0),
                ("path_buffer_index", 60.0),
                ("loot_item1", 60.0),
                ("loot_item2", 60.0),
                ("loot_item3", 60.0),
                ("force_ai_update", 60.0),
                ("drop_all_loot", 60.0),
                ("respawn_timer", 60.0),
                ("saved_sprite_frame_id", 60.0),
                ("saved_render_direction", 60.0),
                ("special_attack", 60.0),
                ("special_attack_chance", 60.0),
                ("special_attack_duration", 60.0),
                ("special_attack_effect_ticks_remaining", 60.0),
                ("special_attack_effect_frame", 60.0),
                ("boldness", 60.0),
                ("attack_speed", 60.0),
                ("guard_flag", 60.0),
                ("guard_effect_active", 60.0),
                ("guard_effect_frame", 60.0),
                ("blood_effect_active", 60.0),
                ("blood_effect_frame", 60.0),
                ("blood_effect_direction", 60.0),
                ("timed_overlay_active", 60.0),
                ("timed_overlay_ticks_remaining", 60.0),
                ("flee_throttle", 60.0),
                ("sight_backup", 60.0),
                ("patrol_countdown_backup", 60.0),
                ("hidden_or_delisted_flag", 60.0),
                ("path_waypoint_x", 60.0),
                ("path_waypoint_y", 60.0),
                ("polymorph_form_present", 60.0),
                ("polymorph_form_record", 320.0),
            ],
            Npcs => &[
                ("name", 160.0),
                ("role_description", 160.0),
                ("movement_state", 60.0),
                ("tile_data_entry", 60.0),
                ("path_progress", 60.0),
                ("current_position_x", 60.0),
                ("current_position_y", 60.0),
                ("last_position_x", 60.0),
                ("last_position_y", 60.0),
                ("target_position_x", 60.0),
                ("target_position_y", 60.0),
                ("path_destination_x", 60.0),
                ("path_destination_y", 60.0),
                ("render_direction_flag", 60.0),
                ("cell_offset_x", 60.0),
                ("cell_offset_y", 60.0),
                ("map_npc_index_plus_500", 60.0),
                ("path_step_direction", 60.0),
                ("path_step_animation_frame", 60.0),
                ("path_handle", 60.0),
                ("path_step_counter", 60.0),
                ("npc_ini_id", 60.0),
                ("patrol_waypoint_count", 60.0),
                ("current_patrol_waypoint_index", 60.0),
                ("world_active", 60.0),
                ("transient_spawn", 60.0),
                ("removed_from_world", 60.0),
                ("event_npc_origin", 60.0),
                ("current_waypoint_index", 60.0),
                ("player_interaction_latched", 60.0),
                ("wait_tick_counter", 60.0),
                ("padding_0x90", 60.0),
                ("footprint_flag", 60.0),
                ("npc_ref_party_member_slot", 60.0),
                ("npc_ref_show_on_event_id", 60.0),
                ("npc_ref_movement_mode", 60.0),
                ("waypoint1_filled", 60.0),
                ("waypoint1_x", 60.0),
                ("waypoint1_y", 60.0),
                ("waypoint1_wait_time", 60.0),
                ("waypoint1_facing_direction", 60.0),
                ("waypoint1_animation_category", 60.0),
                ("waypoint2_filled", 60.0),
                ("waypoint2_x", 60.0),
                ("waypoint2_y", 60.0),
                ("waypoint2_wait_time", 60.0),
                ("waypoint2_facing_direction", 60.0),
                ("waypoint2_animation_category", 60.0),
                ("waypoint3_filled", 60.0),
                ("waypoint3_x", 60.0),
                ("waypoint3_y", 60.0),
                ("waypoint3_wait_time", 60.0),
                ("waypoint3_facing_direction", 60.0),
                ("waypoint3_animation_category", 60.0),
                ("waypoint4_filled", 60.0),
                ("waypoint4_x", 60.0),
                ("waypoint4_y", 60.0),
                ("waypoint4_wait_time", 60.0),
                ("waypoint4_facing_direction", 60.0),
                ("waypoint4_animation_category", 60.0),
                ("activation_rect_x1", 60.0),
                ("activation_rect_y1", 60.0),
                ("activation_rect_x2", 60.0),
                ("activation_rect_y2", 60.0),
                ("npc_ref_interaction_mode", 60.0),
                ("npc_ref_interaction_result", 60.0),
                ("npc_ref_interaction_range", 60.0),
                ("npc_ref_dialog_id", 60.0),
                ("dialogue_face_sprite_id", 60.0),
                ("move_mode", 60.0),
                ("start_dialogue_on_arrival", 60.0),
                ("runtime_target_position_x", 60.0),
                ("runtime_target_position_y", 60.0),
                ("arrival_dialogue_id", 60.0),
                ("freeze_flag", 60.0),
                ("freeze_counter", 60.0),
            ],
            ExtraObjects => &[
                ("render_state_slot", 60.0),
                ("render_variant_index", 60.0),
                ("current_sprite_frame", 60.0),
                ("map_object_id", 60.0),
                ("extra_definition_id", 60.0),
                ("object_name", 160.0),
                ("object_type", 60.0),
                ("map_x", 60.0),
                ("map_y", 60.0),
                ("direction", 60.0),
                ("interaction_state", 60.0),
                ("requires_key", 60.0),
                ("required_item", 60.0),
                ("required_item2", 60.0),
                ("requirement_range_2_start", 60.0),
                ("requirement_range_2_end", 60.0),
                ("requirement_range_3_start", 60.0),
                ("requirement_range_3_end", 60.0),
                ("gold_amount", 60.0),
                ("loot_item", 60.0),
                ("loot_item_count", 60.0),
                ("additional_loot_1", 60.0),
                ("additional_loot_1_count", 60.0),
                ("additional_loot_2", 60.0),
                ("additional_loot_2_count", 60.0),
                ("loot_delivery_mode", 60.0),
                ("is_trapped", 60.0),
                ("trap_spell_id", 60.0),
                ("padding_0x78", 60.0),
                ("padding_0x7c", 60.0),
                ("use_counter", 60.0),
                ("interaction_event_id", 60.0),
                ("interaction_message_id", 60.0),
                ("footprint_width", 60.0),
                ("footprint_height", 60.0),
                ("footprint_orientation", 60.0),
                ("interaction_range", 60.0),
                ("interaction_range_padding", 200.0),
                ("is_quest_element", 60.0),
                ("post_activation_tile_flag", 60.0),
                ("post_activation_footprint_mode", 60.0),
                ("reset_to_base_sprite_frame", 60.0),
                ("alternate_render_mode", 60.0),
                ("wave_index", 60.0),
                ("active_overlay_enabled", 60.0),
                ("map_object_active", 60.0),
                ("interaction_pending", 60.0),
            ],
            Weapon => &[
                ("name", 160.0),
                ("description", 160.0),
                ("base_price", 60.0),
                ("weapon_item_id", 60.0),
                ("health_points", 60.0),
                ("mana_points", 60.0),
                ("strength", 60.0),
                ("agility", 60.0),
                ("wisdom", 60.0),
                ("constitution", 60.0),
                ("to_dodge", 60.0),
                ("to_hit", 60.0),
                ("attack", 60.0),
                ("defense", 60.0),
                ("magical_strength", 60.0),
                ("modification_budget", 60.0),
                ("weapon_proc", 60.0),
                ("req_strength", 60.0),
                ("req_agility", 60.0),
                ("req_wisdom", 60.0),
                ("req_constitution", 60.0),
                ("map_coordinate_x", 60.0),
                ("map_coordinate_y", 60.0),
                ("ground_item_object_id", 60.0),
                ("ground_item_object_id_padding", 80.0),
            ],
            Heal => &[
                ("name", 160.0),
                ("description", 160.0),
                ("base_price", 60.0),
                ("heal_item_id", 60.0),
                ("health_points", 60.0),
                ("mana_points", 60.0),
                ("restore_full_health", 60.0),
                ("restore_full_mana", 60.0),
                ("poison_heal", 60.0),
                ("cures_paralysis", 60.0),
                ("polimorph_heal", 60.0),
                ("reserved_0xf9", 60.0),
                ("stock_instance_count", 60.0),
                ("map_coordinate_x", 60.0),
                ("map_coordinate_y", 60.0),
                ("ground_item_object_id", 60.0),
                ("ground_item_object_id_padding", 80.0),
            ],
            Edit => &[
                ("name", 160.0),
                ("description", 160.0),
                ("base_price", 60.0),
                ("edit_item_id", 60.0),
                ("health_points", 60.0),
                ("mana_points", 60.0),
                ("strength", 60.0),
                ("agility", 60.0),
                ("wisdom", 60.0),
                ("constitution", 60.0),
                ("to_dodge", 60.0),
                ("to_hit", 60.0),
                ("offense", 60.0),
                ("defense", 60.0),
                ("magical_power", 60.0),
                ("modification_cost", 60.0),
                ("reserved_0x108", 60.0),
                ("modifies_item", 60.0),
                ("additional_effect", 60.0),
                ("map_coordinate_x", 60.0),
                ("map_coordinate_y", 60.0),
                ("ground_item_object_id", 60.0),
                ("ground_item_object_id_padding", 80.0),
            ],
            Misc => &[
                ("name", 160.0),
                ("description", 160.0),
                ("base_price", 60.0),
                ("rune_mark_x", 60.0),
                ("rune_mark_y", 60.0),
                ("rune_mark_map_id", 60.0),
                ("unassigned_word", 60.0),
                ("misc_item_id", 60.0),
                ("map_coordinate_x", 60.0),
                ("map_coordinate_y", 60.0),
                ("ground_item_object_id", 60.0),
                ("ground_item_object_id_padding", 80.0),
            ],
            Event => &[
                ("name", 160.0),
                ("description", 160.0),
                ("base_price", 60.0),
                ("event_item_id", 60.0),
                ("map_coordinate_x", 60.0),
                ("map_coordinate_y", 60.0),
                ("ground_item_object_id", 60.0),
                ("ground_item_object_id_padding", 80.0),
            ],
            PendingPlacements => &[
                ("item_category", 80.0),
                ("padding_0x01", 60.0),
                ("global_item_id", 80.0),
                ("landing_draw_count", 80.0),
                ("landing_draw_limit", 80.0),
                ("category_table_index", 80.0),
                ("owner_player_id", 80.0),
                ("map_x", 80.0),
                ("map_y", 80.0),
            ],
        };
        defs.iter()
            .map(|(label, width_px)| TableColumn {
                width_px: *width_px,
                label: (*label).to_string(),
                sort: None,
                has_filter: false,
            })
            .collect()
    }
}

/// Per-table column filtering state, mirroring the spreadsheet editor.
#[derive(Debug, Clone, Default)]
pub struct TableFilterState {
    /// Hard column filters: column index -> set of allowed values.
    /// An empty set (or missing entry) means "no filter" for that column.
    pub column_filters: HashMap<usize, HashSet<String>>,
    /// Free-text global query applied to all columns.
    pub filter_query: String,
    /// How the global query behaves (remove vs highlight).
    pub filter_mode: GlobalFilterMode,
    /// Column whose filter modal is currently open, if any.
    pub active_column_filter: Option<usize>,
    /// Distinct options for the active column filter modal.
    pub column_filter_options: Vec<ColumnFilterOption>,
    /// Search box text inside the column filter modal.
    pub column_filter_search: String,
    /// Original rows highlighted by the global query in Highlight mode,
    /// stored in catalog order so prev/next navigation is stable.
    pub highlighted_indices: Vec<usize>,
    /// Index (into `highlighted_indices`) for next/prev navigation.
    pub current_highlight_pos: Option<usize>,
}

impl TableFilterState {
    /// Whether any filter (column or query) is currently active.
    pub fn is_active(&self) -> bool {
        !self.column_filters.is_empty() || !self.filter_query.is_empty()
    }

    /// Move the highlight cursor to the next match, with wrap-around.
    pub fn navigate_next_highlight(&mut self) {
        if self.highlighted_indices.is_empty() {
            self.current_highlight_pos = None;
            return;
        }
        let len = self.highlighted_indices.len();
        self.current_highlight_pos = Some(match self.current_highlight_pos {
            Some(pos) => (pos + 1) % len,
            None => 0,
        });
    }

    /// Move the highlight cursor to the previous match, with wrap-around.
    pub fn navigate_prev_highlight(&mut self) {
        if self.highlighted_indices.is_empty() {
            self.current_highlight_pos = None;
            return;
        }
        let len = self.highlighted_indices.len();
        self.current_highlight_pos = Some(match self.current_highlight_pos {
            Some(0) | None => len - 1,
            Some(pos) => pos - 1,
        });
    }

    /// `orig_idx` of the row currently focused via highlight navigation.
    pub fn current_highlight_orig_idx(&self) -> Option<usize> {
        self.current_highlight_pos
            .and_then(|p| self.highlighted_indices.get(p).copied())
    }
}

/// Per-table interaction state (selection / sort / column widths / scroll / filter)
/// shared by all save-file-viewer tables (maps, inventory, events, journal).
#[derive(Debug, Clone, Default)]
pub struct TableInteractionState {
    /// Currently selected original row index (highlighted).
    pub selected_orig: Option<usize>,
    /// Active sort column, if any.
    pub sort_column: Option<usize>,
    /// Sort direction for `sort_column`.
    pub sort_ascending: bool,
    /// Per-column widths (px), parallel to `default_columns()`.
    pub column_widths: Vec<f32>,
    /// Shared scroll state consumed by the table widget every frame.
    pub table_state: gui_widgets::TableState,
    /// Column filtering state.
    pub filter: TableFilterState,
}

/// Active column-resize drag for a table, keyed by `TableKey`.

#[derive(Debug, Clone)]
pub struct ResizeDrag {
    /// Which table the resize is happening on.
    pub key: TableKey,
    /// Column index being dragged.
    pub col: usize,
    /// The column width at the start of the drag.
    pub anchor_width: f32,
    /// Cursor x at the start of the drag (None on first cursor event).
    pub anchor_cursor_x: Option<f32>,
}

/// Cached display rows for one map's entity tables.
/// `maps_display_caches[i]` corresponds to `save_file.maps[i]` (positional index).
pub struct MapsDisplayCaches {
    pub monsters: Vec<Vec<String>>,
    pub monsters_indices: Vec<usize>,
    pub npcs: Vec<Vec<String>>,
    pub npcs_indices: Vec<usize>,
    pub extra_objects: Vec<Vec<String>>,
    pub extra_objects_indices: Vec<usize>,
    pub draw_items_weapon: Vec<Vec<String>>,
    pub draw_items_weapon_indices: Vec<usize>,
    pub draw_items_heal: Vec<Vec<String>>,
    pub draw_items_heal_indices: Vec<usize>,
    pub draw_items_edit: Vec<Vec<String>>,
    pub draw_items_edit_indices: Vec<usize>,
    pub draw_items_misc: Vec<Vec<String>>,
    pub draw_items_misc_indices: Vec<usize>,
    pub draw_items_event: Vec<Vec<String>>,
    pub draw_items_event_indices: Vec<usize>,
    pub pending_placements: Vec<Vec<String>>,
    pub pending_placements_indices: Vec<usize>,
}

/// Columns for the party members table.
pub fn party_columns() -> Vec<TableColumn> {
    ["#", "name", "class", "level", "hp", "mp"]
        .into_iter()
        .map(|label| TableColumn {
            width_px: 90.0,
            label: label.to_string(),
            sort: None,
            has_filter: false,
        })
        .collect()
}

/// Columns for the waypoint table.
pub fn waypoint_columns() -> Vec<TableColumn> {
    ["#", "x", "y", "raw"]
        .into_iter()
        .map(|label| TableColumn {
            width_px: 60.0,
            label: label.to_string(),
            sort: None,
            has_filter: false,
        })
        .collect()
}

/// Columns for the decoded walk milestone table.
pub fn walk_milestone_columns() -> Vec<TableColumn> {
    [
        "decal ttl",
        "footprint group",
        "mirror",
        "decal slot",
        "x",
        "y",
    ]
    .into_iter()
    .map(|label| TableColumn {
        width_px: 80.0,
        label: label.to_string(),
        sort: None,
        has_filter: false,
    })
    .collect()
}

/// Default columns for any viewer table, looked up by its `TableKey`.
pub fn columns_for_key(key: TableKey) -> Vec<TableColumn> {
    match key {
        TableKey::Map(_, kind) => kind.default_columns(),
        TableKey::Inventory(cat) => cat.default_columns(),
        TableKey::Slot(kind) => kind.default_columns(),
        TableKey::Events => events_default_columns(),
        TableKey::Spells => spell_columns(),
        TableKey::Journal(section) => section.default_columns(),
        TableKey::Waypoints => waypoint_columns(),
        TableKey::WalkMilestones => walk_milestone_columns(),
        TableKey::WalkCompletions => walk_completion_columns(),
        TableKey::CompanionPresence | TableKey::DismissedProgression => {
            PostEventTableKind::from_table_key(key)
                .expect("post-event key")
                .default_columns()
        }
        TableKey::ViewportCells => viewport_cell_columns(),
        TableKey::PartyMembers => party_columns(),
    }
}

/// Columns for the saved viewport cell table.
pub fn viewport_cell_columns() -> Vec<TableColumn> {
    [
        "#",
        "screen_x",
        "screen_y",
        "map_x",
        "map_y",
        "map_tile_index",
    ]
    .into_iter()
    .map(|label| TableColumn {
        width_px: 90.0,
        label: label.to_string(),
        sort: None,
        has_filter: false,
    })
    .collect()
}

/// Columns for the decoded walk completion table.
pub fn walk_completion_columns() -> Vec<TableColumn> {
    ["task tag", "direction", "diagonal", "character", "x", "y"]
        .into_iter()
        .map(|label| TableColumn {
            width_px: 80.0,
            label: label.to_string(),
            sort: None,
            has_filter: false,
        })
        .collect()
}

/// State for a single save file viewer tab.
pub struct SaveFileViewerState {
    pub save_file: Option<dispel_core::references::save_file::SaveFile>,
    /// Path of the loaded `.sav` file; set on `Load`, used by `Save`.
    pub file_path: Option<std::path::PathBuf>,
    /// Undo/redo history of committed stat-field edits.
    pub edit_history: EditHistory,
    /// No dedicated editing state: like the standard spreadsheet editors,
    /// the field `text_input`s bind to the model values and every keystroke
    /// is validated and applied immediately (`StatFieldChanged` /
    /// `InventoryFieldChanged` / `SlotFieldChanged`). Invalid input leaves
    /// the model unchanged, so the controlled input snaps back.
    /// Whether the inspector aside is shown next to the active table.
    pub show_inspector: bool,
    /// Pane grid (table | inspector) of the Inventory / slot sections.
    pub viewer_pane_state: Option<pane_grid::State<ViewerPaneContent>>,
    pub active_section: SaveFileSection,
    /// Which sub-view the Events section shows.
    /// Which sub-view the Saved Viewport section shows.
    pub viewport_sub_view: ViewportSubView,
    /// Map ID → display name lookup from AllMap.ini (empty if unavailable).
    pub map_name_lookup: HashMap<u32, String>,
    pub loading: bool,
    pub error: Option<String>,
    /// Transient status message (CSV export progress/results, etc.).
    pub status_msg: Option<String>,
    /// Shared paragraph cache reused across all tables (avoids per-frame alloc).
    pub paragraph_cache: ParagraphCache,

    // Per-section navigation
    pub selected_map: Option<usize>,
    /// Which entity sub-table is selected in the Maps section.
    pub selected_entity_kind: MapsTableKind,
    /// Whether the Maps section shows the extra-objects trailer tab instead of an entity table.
    pub show_map_trailer: bool,
    pub journal_section: JournalSection,
    /// Whether the Journal section shows the Header tab instead of a section table.
    pub journal_show_header: bool,
    pub selected_journal_entry: Option<usize>,
    pub inventory_category: Option<InventoryCategory>,
    /// Which slot table (equipment/belt/inventory placement) is selected in
    /// the Inventory → Slots sub-view.
    pub slot_kind: Option<SlotTableKind>,
    /// Slot grids (paperdoll/belt/placement) whose collapsible panel is
    /// expanded in the Inventory → Slots sub-view. All expanded by default.
    pub slot_grid_expanded: HashSet<SlotTableKind>,

    // Events table display data (built on load, amortized across views)
    pub events_display_cache: Vec<Vec<String>>,
    pub events_filtered_indices: Vec<usize>,
    pub spells_cache: Vec<Vec<String>>,
    pub spells_indices: Vec<usize>,
    pub spells_table_state: TableInteractionState,

    // Journal display caches (built on load, indexed by JournalSection)
    pub journal_display_caches: std::collections::HashMap<JournalSection, Vec<Vec<String>>>,
    pub journal_filtered_indices: std::collections::HashMap<JournalSection, Vec<usize>>,

    // Inventory display caches (built on load, rendered as TableWidget per category)
    pub inventory_display_caches: HashMap<InventoryCategory, Vec<Vec<String>>>,

    // Inventory filtered indices (always `(0..n).collect()` — no filtering yet)
    pub inventory_filtered_indices: HashMap<InventoryCategory, Vec<usize>>,

    // Inventory table interaction state, keyed by category.
    pub inventory_table_states: HashMap<InventoryCategory, TableInteractionState>,
    // Character display caches (built on load, rendered as TableWidget per kind)
    pub slot_display_caches: HashMap<SlotTableKind, Vec<Vec<String>>>,
    // Character filtered indices (always `(0..n).collect()` — no filtering yet)
    pub slot_filtered_indices: HashMap<SlotTableKind, Vec<usize>>,
    // Slot table interaction state, keyed by kind.
    pub slot_table_states: HashMap<SlotTableKind, TableInteractionState>,
    // Events table interaction state (single table).
    pub events_table_state: TableInteractionState,
    // Read-only runtime and post-event tables.
    pub waypoint_cache: Vec<Vec<String>>,
    pub waypoint_indices: Vec<usize>,
    pub waypoint_table_state: TableInteractionState,
    pub walk_milestone_cache: Vec<Vec<String>>,
    pub walk_milestone_indices: Vec<usize>,
    pub walk_completion_cache: Vec<Vec<String>>,
    pub walk_completion_indices: Vec<usize>,
    /// Companion world-presence table (Party Members → Companions).
    pub presence_cache: Vec<Vec<String>>,
    pub presence_indices: Vec<usize>,
    /// Dismissed-companion progression table (Party Members → Companions).
    pub dismissed_cache: Vec<Vec<String>>,
    pub dismissed_indices: Vec<usize>,
    /// Per-kind interaction state for every post-event table.
    pub post_event_table_states: HashMap<PostEventTableKind, TableInteractionState>,
    /// The walk-decal table currently shown / navigated in Runtime → Walk Decals.
    pub active_walk_kind: PostEventTableKind,
    /// The companion table currently shown / navigated in Party Members → Companions.
    pub active_companion_kind: PostEventTableKind,
    pub inventory_sub_view: InventorySubView,
    pub runtime_sub_view: RuntimeSubView,
    pub party_sub_view: PartySubView,
    pub viewport_cell_cache: Vec<Vec<String>>,
    pub viewport_cell_indices: Vec<usize>,
    pub viewport_cell_table_state: TableInteractionState,
    // Party members table (Party Members -> Members sub-view)
    pub party_display_cache: Vec<Vec<String>>,
    pub party_indices: Vec<usize>,
    pub party_table_state: TableInteractionState,
    // Journal table interaction state, keyed by section.
    pub journal_table_states: HashMap<JournalSection, TableInteractionState>,
    // Maps display caches (built on load, one per map at positional index)
    pub maps_display_caches: Vec<MapsDisplayCaches>,
    // Maps table interaction state, indexed by map position then table kind.
    pub maps_table_states: Vec<HashMap<MapsTableKind, TableInteractionState>>,
    // Active column-resize drag, if any (unified across all tables).
    pub resizing: Option<ResizeDrag>,
    /// Tracks the last `*StartResize` press `(key, col, time)` so that a
    /// second press on the same column within 400 ms is recognised as a
    /// double-press and triggers auto-size instead of starting a new drag.
    pub last_resize_press: Option<(TableKey, usize, Instant)>,

    // ── Map preview ────────────────────────────────────────────────────────
    /// Whether the map preview canvas is shown instead of the entity table.
    pub show_preview: bool,
    /// Preview state for the currently selected map (replaced on map switch).
    pub map_preview: Option<crate::editors::save_file_viewer::map_preview::MapPreviewState>,
}

impl Default for SaveFileViewerState {
    fn default() -> Self {
        SaveFileViewerState {
            save_file: None,
            file_path: None,
            edit_history: EditHistory::new(),
            // Editing state lives in the model itself (spreadsheet idiom);
            // nothing to initialise here.
            show_inspector: false,
            viewer_pane_state: None,
            active_section: SaveFileSection::Overview,
            viewport_sub_view: ViewportSubView::Detail,
            map_name_lookup: HashMap::new(),
            loading: false,
            error: None,
            status_msg: None,
            paragraph_cache: ParagraphCache::default(),
            selected_map: None,
            selected_entity_kind: MapsTableKind::Monsters,
            show_map_trailer: false,
            journal_section: JournalSection::Main,
            journal_show_header: false,
            selected_journal_entry: None,
            inventory_category: None,
            slot_kind: None,
            slot_grid_expanded: SlotTableKind::all().iter().copied().collect(),
            events_display_cache: Vec::new(),
            events_filtered_indices: Vec::new(),
            spells_cache: Vec::new(),
            spells_indices: Vec::new(),
            spells_table_state: TableInteractionState::default(),
            journal_display_caches: HashMap::new(),
            journal_filtered_indices: HashMap::new(),
            inventory_display_caches: HashMap::new(),
            inventory_filtered_indices: HashMap::new(),
            inventory_table_states: HashMap::new(),
            slot_display_caches: HashMap::new(),
            slot_filtered_indices: HashMap::new(),
            slot_table_states: HashMap::new(),
            events_table_state: TableInteractionState::default(),
            waypoint_cache: Vec::new(),
            waypoint_indices: Vec::new(),
            waypoint_table_state: TableInteractionState::default(),
            walk_milestone_cache: Vec::new(),
            walk_milestone_indices: Vec::new(),
            walk_completion_cache: Vec::new(),
            walk_completion_indices: Vec::new(),
            presence_cache: Vec::new(),
            presence_indices: Vec::new(),
            dismissed_cache: Vec::new(),
            dismissed_indices: Vec::new(),
            post_event_table_states: HashMap::new(),
            active_walk_kind: PostEventTableKind::WalkMilestones,
            active_companion_kind: PostEventTableKind::CompanionPresence,
            inventory_sub_view: InventorySubView::Items,
            runtime_sub_view: RuntimeSubView::Overview,
            party_sub_view: PartySubView::Members,
            viewport_cell_cache: Vec::new(),
            viewport_cell_indices: Vec::new(),
            viewport_cell_table_state: TableInteractionState::default(),
            party_display_cache: Vec::new(),
            party_indices: Vec::new(),
            party_table_state: TableInteractionState::default(),
            journal_table_states: HashMap::new(),
            maps_display_caches: Vec::new(),
            maps_table_states: Vec::new(),
            resizing: None,
            last_resize_press: None,
            show_preview: false,
            map_preview: None,
        }
    }
}

impl SaveFileViewerState {
    /// Apply an undo action: restore the field's old value in the model.
    pub fn undo_edit(&mut self) -> Option<String> {
        let action = self.edit_history.undo()?;
        self.apply_edit_action(&action);
        self.rebuild_waypoint_cache();
        self.rebuild_viewport_cell_cache();
        self.rebuild_party_caches();
        self.rebuild_inventory_caches();
        self.rebuild_slot_caches();
        self.rebuild_post_event_caches();
        self.rebuild_maps_caches();
        self.rebuild_events_caches();
        self.rebuild_journal_caches();
        self.rebuild_spells_caches();
        Some(String::new())
    }

    /// Apply a redo action. `EditHistory::redo` pops the inverted action,
    /// whose `old_value` is the value to restore forward.
    pub fn redo_edit(&mut self) -> Option<String> {
        let action = self.edit_history.redo()?;
        self.apply_edit_action(&action);
        self.rebuild_waypoint_cache();
        self.rebuild_viewport_cell_cache();
        self.rebuild_party_caches();
        self.rebuild_inventory_caches();
        self.rebuild_slot_caches();
        self.rebuild_post_event_caches();
        self.rebuild_maps_caches();
        self.rebuild_events_caches();
        self.rebuild_journal_caches();
        self.rebuild_spells_caches();
        Some(String::new())
    }

    fn apply_edit_action(&mut self, action: &EditAction) {
        let Some(save) = self.save_file.as_mut() else {
            return;
        };
        match action {
            EditAction::FieldChange {
                record_idx,
                field,
                old_value,
                ..
            } => {
                if let Some(spell_field) = super::spell_fields::parse_history_field(field) {
                    match spell_field {
                        super::spell_fields::SpellHistoryField::Slot(idx, name) => {
                            let _ = super::spell_fields::set_spell_flag(
                                &mut save.learned_spells,
                                idx,
                                &name,
                                old_value,
                            );
                        }
                        super::spell_fields::SpellHistoryField::UiIndex => {
                            let _ = super::spell_fields::set_ui_index(
                                &mut save.character_identity,
                                old_value,
                            );
                        }
                    }
                } else if let Some(rec) = super::event_journal_fields::parse_history_field(field) {
                    match rec {
                        super::event_journal_fields::RecordHistoryField::Event(idx, name) => {
                            let _ = super::event_journal_fields::set_event_field(
                                &mut save.events,
                                idx,
                                &name,
                                old_value,
                            );
                        }
                        super::event_journal_fields::RecordHistoryField::Journal(
                            section,
                            idx,
                            name,
                        ) => {
                            let _ = super::event_journal_fields::set_journal_field(
                                &mut save.journal,
                                section,
                                idx,
                                &name,
                                old_value,
                            );
                        }
                    }
                } else if let Some(map_field) = super::map_fields::parse_history_field(field) {
                    match map_field {
                        super::map_fields::MapHistoryField::Table(map_idx, kind, idx, name) => {
                            if let Some(map) = save.maps.get_mut(map_idx) {
                                let _ =
                                    super::map_fields::set_field(map, kind, idx, &name, old_value);
                            }
                        }
                        super::map_fields::MapHistoryField::Trailer(map_idx, name) => {
                            if let Some(map) = save.maps.get_mut(map_idx) {
                                let _ = super::map_fields::set_trailer_field(map, &name, old_value);
                            }
                        }
                    }
                } else if let Some((cat, item_field)) =
                    super::inventory_fields::parse_history_field(field)
                {
                    let _ = super::inventory_fields::set_item_field(
                        &mut save.inventory,
                        cat,
                        *record_idx,
                        &item_field,
                        old_value,
                    );
                } else if let Some((kind, idx, slot_field)) =
                    super::slot_fields::parse_history_field(field)
                {
                    let _ = super::slot_fields::set_slot_field(
                        &mut save.inventory_slots,
                        kind,
                        idx,
                        &slot_field,
                        old_value,
                    );
                } else if let Some(post_field) =
                    super::post_event_fields::parse_history_field(field)
                {
                    match post_field {
                        super::post_event_fields::PostHistoryField::Scalar(name) => {
                            let _ = super::post_event_fields::set_scalar(
                                &mut save.post_events,
                                &name,
                                old_value,
                            );
                        }
                        super::post_event_fields::PostHistoryField::Table(kind, idx, name) => {
                            let _ = super::post_event_fields::set_table_field(
                                &mut save.post_events,
                                kind,
                                idx,
                                &name,
                                old_value,
                            );
                        }
                    }
                } else if field == super::party_fields::COUNT_FIELD {
                    if let Ok(v) = old_value.parse::<u32>() {
                        save.party_members_count = v;
                    }
                } else if let Some(rest) = field.strip_prefix("party:") {
                    if let Some((idx, member_field)) = rest.split_once(':')
                        && let Ok(idx) = idx.parse::<usize>()
                        && let Some(member) = save.party_members.get_mut(idx)
                    {
                        let _ =
                            super::party_fields::set_member_field(member, member_field, old_value);
                    }
                } else if super::overview_fields::is_overview_field(field) {
                    let _ = super::overview_fields::set(save, field, old_value);
                } else if let Some(rest) = field.strip_prefix("viewport_cell:") {
                    if let Some((idx, cell_field)) = rest.split_once(':')
                        && let Ok(idx) = idx.parse::<usize>()
                    {
                        let _ = super::viewport_fields::set_cell(
                            &mut save.map_viewport_state,
                            idx,
                            cell_field,
                            old_value,
                        );
                    }
                } else if let Some(rest) = field.strip_prefix("viewport_boundary:") {
                    if let Some((idx, tile_field)) = rest.split_once(':')
                        && let Ok(idx) = idx.parse::<usize>()
                    {
                        let _ = super::viewport_fields::set_boundary(
                            &mut save.map_viewport_state,
                            idx,
                            tile_field,
                            old_value,
                        );
                    }
                } else if field.starts_with("viewport:") {
                    let _ =
                        super::viewport_fields::set(&mut save.map_viewport_state, field, old_value);
                } else if field.starts_with("journal_header:") {
                    let _ = super::journal_header_fields::set(
                        &mut save.journal.header,
                        field,
                        old_value,
                    );
                } else if let Some((idx, waypoint_field)) =
                    super::runtime_fields::parse_waypoint_history_field(field)
                {
                    let _ = super::runtime_fields::set_waypoint_field(
                        &mut save.character_state.waypoint_data,
                        idx,
                        &waypoint_field,
                        old_value,
                    );
                } else if super::runtime_fields::is_runtime_field(field) {
                    let _ = super::runtime_fields::set_runtime_field(
                        &mut save.character_state,
                        field,
                        old_value,
                    );
                } else {
                    let _ =
                        super::edit_fields::set_stat_field(&mut save.character, field, old_value);
                }
            }
            // Undo of an add removes the record; the inverted action (a
            // remove) re-inserts it — both carry the JSON envelope in `data`.
            EditAction::RecordAdd { record_idx, data } => {
                if let Some(cat) = super::inventory_fields::envelope_category(data) {
                    let _ =
                        super::inventory_fields::remove_item(&mut save.inventory, cat, *record_idx);
                }
            }
            EditAction::RecordRemove { record_idx, data } => {
                if let Some(cat) = super::inventory_fields::envelope_category(data) {
                    let _ = super::inventory_fields::insert_item(
                        &mut save.inventory,
                        cat,
                        *record_idx,
                        data,
                    );
                }
            }
        }
    }

    /// Rebuild every inventory display cache from the model.
    pub fn rebuild_inventory_caches(&mut self) {
        let Some(save) = self.save_file.as_ref() else {
            return;
        };
        for cat in [
            InventoryCategory::Weapon,
            InventoryCategory::Heal,
            InventoryCategory::Edit,
            InventoryCategory::Event,
            InventoryCategory::Misc,
        ] {
            let rows = super::update::table::inventory_rows(cat, &save.inventory);
            let n = rows.len();
            self.inventory_display_caches.insert(cat, rows);
            self.inventory_filtered_indices
                .insert(cat, (0..n).collect());
        }
    }

    /// Create the editor pane state with only the Table pane, like
    /// `SpreadsheetState::init_pane_state`.
    pub fn init_viewer_pane_state(&mut self) {
        let (state, _first) = pane_grid::State::new(ViewerPaneContent::Table);
        self.viewer_pane_state = Some(state);
    }

    /// Open the inspector on row select, like `SpreadsheetState::select_row`.
    pub fn open_inspector(&mut self) {
        self.show_inspector = true;
        self.ensure_inspector_pane();
    }

    /// Add or remove the inspector pane to match `show_inspector`
    /// (mirrors `SpreadsheetState::ensure_inspector_pane`).
    pub fn ensure_inspector_pane(&mut self) {
        if self.viewer_pane_state.is_none() {
            self.init_viewer_pane_state();
        }
        let Some(ref mut ps) = self.viewer_pane_state else {
            return;
        };
        if self.show_inspector {
            let has_inspector = ps
                .iter()
                .any(|(_, c)| matches!(c, ViewerPaneContent::Inspector));
            if !has_inspector {
                let table_pane = ps
                    .iter()
                    .find_map(|(p, c)| matches!(c, ViewerPaneContent::Table).then_some(*p));
                if let Some(pane) = table_pane
                    && let Some((_, split)) = ps.split(
                        pane_grid::Axis::Vertical,
                        pane,
                        ViewerPaneContent::Inspector,
                    )
                {
                    ps.resize(split, 0.70);
                }
            }
        } else {
            let inspector_panes: Vec<Pane> = ps
                .iter()
                .filter_map(|(p, c)| matches!(c, ViewerPaneContent::Inspector).then_some(*p))
                .collect();
            for pane in inspector_panes {
                if ps.len() > 1 {
                    ps.close(pane);
                }
            }
        }
    }

    /// Rebuild the learned-spells table cache from the model.
    pub fn rebuild_spells_caches(&mut self) {
        let Some(save) = self.save_file.as_ref() else {
            return;
        };
        let rows = super::update::spell_rows(&save.learned_spells);
        let n = rows.len();
        self.spells_cache = rows;
        self.spells_indices = (0..n).collect();
    }

    /// Rebuild the events (script) table cache from the model.
    pub fn rebuild_events_caches(&mut self) {
        let Some(save) = self.save_file.as_ref() else {
            return;
        };
        let rows = super::update::events_rows(&save.events);
        let n = rows.len();
        self.events_display_cache = rows;
        self.events_filtered_indices = (0..n).collect();
    }

    /// Rebuild every journal sub-section cache from the model.
    pub fn rebuild_journal_caches(&mut self) {
        let Some(save) = self.save_file.as_ref() else {
            return;
        };
        for (section, entries) in [
            (JournalSection::Main, &save.journal.main),
            (JournalSection::Side, &save.journal.side),
            (JournalSection::Trade, &save.journal.trade),
        ] {
            let rows = super::update::journal_rows(entries);
            let n = rows.len();
            self.journal_display_caches.insert(section, rows);
            self.journal_filtered_indices
                .insert(section, (0..n).collect());
        }
    }

    /// Rebuild every per-map entity table cache from the model.
    pub fn rebuild_maps_caches(&mut self) {
        let Some(save) = self.save_file.as_mut() else {
            return;
        };
        let maps = std::mem::take(&mut save.maps);
        self.maps_display_caches = maps.iter().map(super::update::build_maps_cache).collect();
        save.maps = maps;
    }

    /// Rebuild every post-event display cache from the model.
    /// Rebuild the party members table display cache from the model.
    pub fn rebuild_party_caches(&mut self) {
        let Some(save) = self.save_file.as_ref() else {
            return;
        };
        self.party_display_cache = super::update::party_rows(&save.party_members);
        self.party_indices = (0..self.party_display_cache.len()).collect();
    }

    /// Rebuild the saved-viewport cell table display cache from the model.
    pub fn rebuild_viewport_cell_cache(&mut self) {
        let Some(save) = self.save_file.as_ref() else {
            return;
        };
        self.viewport_cell_cache =
            super::update::viewport_cell_rows(&save.map_viewport_state.cells);
        self.viewport_cell_indices = (0..self.viewport_cell_cache.len()).collect();
    }

    /// Rebuild the waypoint table display cache from the model.
    pub fn rebuild_waypoint_cache(&mut self) {
        let Some(save) = self.save_file.as_ref() else {
            return;
        };
        self.waypoint_cache = super::update::waypoint_rows(&save.character_state.waypoint_data);
        self.waypoint_indices = (0..self.waypoint_cache.len()).collect();
    }

    pub fn rebuild_post_event_caches(&mut self) {
        let Some(save) = self.save_file.as_ref() else {
            return;
        };
        let post = &save.post_events;
        for kind in PostEventTableKind::all() {
            let rows = super::update::post_event_rows(*kind, post);
            let n = rows.len();
            match kind {
                PostEventTableKind::WalkMilestones => {
                    self.walk_milestone_cache = rows;
                    self.walk_milestone_indices = (0..n).collect();
                }
                PostEventTableKind::WalkCompletions => {
                    self.walk_completion_cache = rows;
                    self.walk_completion_indices = (0..n).collect();
                }
                PostEventTableKind::CompanionPresence => {
                    self.presence_cache = rows;
                    self.presence_indices = (0..n).collect();
                }
                PostEventTableKind::DismissedProgression => {
                    self.dismissed_cache = rows;
                    self.dismissed_indices = (0..n).collect();
                }
            }
        }
    }

    /// Rebuild every placement-grid display cache from the model.
    pub fn rebuild_slot_caches(&mut self) {
        let Some(save) = self.save_file.as_ref() else {
            return;
        };
        for kind in SlotTableKind::all() {
            let rows = super::update::table::character_rows(*kind, &save.inventory_slots);
            let n = rows.len();
            self.slot_display_caches.insert(*kind, rows);
            self.slot_filtered_indices.insert(*kind, (0..n).collect());
        }
    }
}

impl InventoryCategory {
    /// Human-readable label.
    pub fn label(&self) -> &'static str {
        match self {
            InventoryCategory::Event => "Event Items",
            InventoryCategory::Misc => "Misc Items",
            InventoryCategory::Edit => "Edit Items",
            InventoryCategory::Weapon => "Weapon Items",
            InventoryCategory::Heal => "Heal Items",
        }
    }

    /// Default column layout (widths + labels) for this inventory category.
    /// `sort`/`has_filter` are left at their defaults; the view overrides
    /// `width_px` from the per-table state and `sort` from the active sort.
    pub fn default_columns(&self) -> Vec<TableColumn> {
        let defs: &[(&str, f32)] = match self {
            InventoryCategory::Weapon => &[
                ("name", 160.0),
                ("description", 160.0),
                ("base_price", 60.0),
                ("weapon_item_id", 60.0),
                ("health_points", 60.0),
                ("mana_points", 60.0),
                ("strength", 60.0),
                ("agility", 60.0),
                ("wisdom", 60.0),
                ("constitution", 60.0),
                ("to_dodge", 60.0),
                ("to_hit", 60.0),
                ("attack", 60.0),
                ("defense", 60.0),
                ("magical_strength", 60.0),
                ("modification_budget", 60.0),
                ("weapon_proc", 60.0),
                ("req_strength", 60.0),
                ("req_agility", 60.0),
                ("req_wisdom", 60.0),
                ("req_constitution", 60.0),
                ("item_category", 60.0),
                ("inventory_instance_id", 90.0),
            ],
            InventoryCategory::Heal => &[
                ("name", 160.0),
                ("description", 160.0),
                ("base_price", 60.0),
                ("heal_item_id", 60.0),
                ("health_points", 60.0),
                ("mana_points", 60.0),
                ("restore_full_health", 60.0),
                ("restore_full_mana", 60.0),
                ("poison_heal", 60.0),
                ("cures_paralysis", 60.0),
                ("polimorph_heal", 60.0),
                ("reserved_0xf9", 100.0),
                ("item_category", 70.0),
                ("inventory_record_index", 100.0),
                ("reserved_runtime_bytes", 120.0),
            ],
            InventoryCategory::Edit => &[
                ("name", 160.0),
                ("description", 160.0),
                ("base_price", 60.0),
                ("edit_item_id", 60.0),
                ("health_points", 60.0),
                ("mana_points", 60.0),
                ("strength", 60.0),
                ("agility", 60.0),
                ("wisdom", 60.0),
                ("constitution", 60.0),
                ("to_dodge", 60.0),
                ("to_hit", 60.0),
                ("offense", 60.0),
                ("defense", 60.0),
                ("magical_power", 60.0),
                ("modification_cost", 60.0),
                ("reserved_0x108", 60.0),
                ("modifies_item", 60.0),
                ("additional_effect", 60.0),
                ("item_category", 70.0),
                ("inventory_record_index", 100.0),
            ],
            InventoryCategory::Event => &[
                ("name", 160.0),
                ("description", 160.0),
                ("base_price", 60.0),
                ("event_item_id", 60.0),
                ("item_category", 70.0),
                ("inventory_record_index", 100.0),
            ],
            InventoryCategory::Misc => &[
                ("name", 160.0),
                ("description", 160.0),
                ("base_price", 60.0),
                ("unassigned_word", 80.0),
                ("misc_item_id", 60.0),
                ("item_category", 70.0),
                ("inventory_record_index", 100.0),
                ("inventory_instance_id", 100.0),
            ],
        };
        defs.iter()
            .map(|(label, width_px)| TableColumn {
                width_px: *width_px,
                label: (*label).to_string(),
                sort: None,
                has_filter: false,
            })
            .collect()
    }
}

/// Identifies one of the slot tables (equipment, belt potions,
/// inventory placement) rendered in the Inventory → Slots sub-view.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SlotTableKind {
    Equipment,
    BeltPotions,
    InventoryPlacement,
}

/// Tabular collections of the `post_events` block, shown with the
/// spreadsheet table + inspector pattern. Each kind lives in the section
/// matching its domain (see [`PostEventTableKind::home`]): the walk decal
/// tracks in the Runtime tab, the companion tables in Party Members.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PostEventTableKind {
    WalkMilestones,
    WalkCompletions,
    CompanionPresence,
    DismissedProgression,
}

impl PostEventTableKind {
    /// All post-event tables in the order they are rendered.
    pub fn all() -> &'static [PostEventTableKind] {
        use PostEventTableKind::*;
        &[
            WalkMilestones,
            WalkCompletions,
            CompanionPresence,
            DismissedProgression,
        ]
    }

    /// The section tab that hosts this table: walk decal tracks are stamped
    /// by the player's walk steps, so they belong to the Runtime
    /// tab; companion presence / dismissed progression are party state,
    /// so they belong to Party Members.
    pub fn home(&self) -> SaveFileSection {
        use PostEventTableKind::*;
        match self {
            WalkMilestones | WalkCompletions => SaveFileSection::Runtime,
            CompanionPresence | DismissedProgression => SaveFileSection::PartyMembers,
        }
    }

    /// The post-event tables hosted by a section, in display order.
    pub fn home_kinds(section: SaveFileSection) -> &'static [PostEventTableKind] {
        use PostEventTableKind::*;
        match section {
            SaveFileSection::Runtime => &[WalkMilestones, WalkCompletions],
            SaveFileSection::PartyMembers => &[CompanionPresence, DismissedProgression],
            _ => &[],
        }
    }

    /// Human-readable label for each post-event table.
    pub fn label(&self) -> &'static str {
        match self {
            PostEventTableKind::WalkMilestones => "Walk Milestones (footprint decals)",
            PostEventTableKind::WalkCompletions => "Walk Completions (gore decals)",
            PostEventTableKind::CompanionPresence => "Companion World Presence",
            PostEventTableKind::DismissedProgression => "Dismissed Companion Progression",
        }
    }

    /// The table's `TableKey` for filter/CSV routing.
    pub fn table_key(&self) -> TableKey {
        match self {
            PostEventTableKind::WalkMilestones => TableKey::WalkMilestones,
            PostEventTableKind::WalkCompletions => TableKey::WalkCompletions,
            PostEventTableKind::CompanionPresence => TableKey::CompanionPresence,
            PostEventTableKind::DismissedProgression => TableKey::DismissedProgression,
        }
    }

    /// Inverse of [`Self::table_key`].
    pub fn from_table_key(key: TableKey) -> Option<PostEventTableKind> {
        match key {
            TableKey::WalkMilestones => Some(PostEventTableKind::WalkMilestones),
            TableKey::WalkCompletions => Some(PostEventTableKind::WalkCompletions),
            TableKey::CompanionPresence => Some(PostEventTableKind::CompanionPresence),
            TableKey::DismissedProgression => Some(PostEventTableKind::DismissedProgression),
            _ => None,
        }
    }

    /// Default column layout for this table.
    pub fn default_columns(&self) -> Vec<TableColumn> {
        let labels: &[&str] = match self {
            PostEventTableKind::WalkMilestones => &[
                "decal ttl",
                "footprint group",
                "mirror",
                "decal slot",
                "x",
                "y",
            ],
            PostEventTableKind::WalkCompletions => {
                &["task tag", "direction", "diagonal", "character", "x", "y"]
            }
            PostEventTableKind::CompanionPresence => &["companion", "in world"],
            PostEventTableKind::DismissedProgression => {
                &["companion", "released", "companion level", "player level"]
            }
        };
        labels
            .iter()
            .map(|label| TableColumn {
                width_px: 90.0,
                label: label.to_string(),
                sort: None,
                has_filter: false,
            })
            .collect()
    }
}

impl SlotTableKind {
    /// All character tables in the order they are rendered.
    pub fn all() -> &'static [SlotTableKind] {
        use SlotTableKind::*;
        &[Equipment, BeltPotions, InventoryPlacement]
    }

    /// Human-readable label for each character table.
    pub fn label(&self) -> &'static str {
        match self {
            SlotTableKind::Equipment => "Equipped Equipment",
            SlotTableKind::BeltPotions => "Belt Potions",
            SlotTableKind::InventoryPlacement => "Inventory Placement",
        }
    }

    /// Default column layout (widths + labels) for this character table.
    /// `sort`/`has_filter` are left at their defaults; the view overrides
    /// `width_px` from the per-table state and `sort` from the active sort.
    pub fn default_columns(&self) -> Vec<TableColumn> {
        let labels: &[&str] = match self {
            SlotTableKind::Equipment => &[
                "panel_slot_marker",
                "weapon_catalog_index",
                "weapon_inventory_instance_id",
            ],
            SlotTableKind::BeltPotions => {
                &["item_category", "item_catalog_index", "icon_x", "icon_y"]
            }
            SlotTableKind::InventoryPlacement => &[
                "item_category",
                "item_catalog_index",
                "icon_x",
                "icon_y",
                "item_instance_index",
            ],
        };
        labels
            .iter()
            .map(|label| TableColumn {
                width_px: 60.0,
                label: (*label).to_string(),
                sort: None,
                has_filter: false,
            })
            .collect()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum JournalSection {
    Main,
    Side,
    Trade,
}

impl JournalSection {
    /// All journal sub-sections in display order.
    pub fn all() -> &'static [JournalSection] {
        use JournalSection::*;
        &[Main, Side, Trade]
    }

    /// Human-readable sub-section name.
    pub fn label(&self) -> &'static str {
        match self {
            JournalSection::Main => "Main Journal",
            JournalSection::Side => "Side Journal",
            JournalSection::Trade => "Trade Journal",
        }
    }

    /// Default column layout for a journal table (same across sub-sections).
    pub fn default_columns(&self) -> Vec<TableColumn> {
        vec![
            TableColumn {
                width_px: 40.0,
                label: "entry_index".into(),
                sort: None,
                has_filter: false,
            },
            TableColumn {
                width_px: 200.0,
                label: "cached_quest_title".into(),
                sort: None,
                has_filter: false,
            },
            TableColumn {
                width_px: 60.0,
                label: "quest_id".into(),
                sort: None,
                has_filter: false,
            },
            TableColumn {
                width_px: 60.0,
                label: "successor_slot_1".into(),
                sort: None,
                has_filter: false,
            },
            TableColumn {
                width_px: 60.0,
                label: "successor_slot_2".into(),
                sort: None,
                has_filter: false,
            },
            TableColumn {
                width_px: 60.0,
                label: "is_completed".into(),
                sort: None,
                has_filter: false,
            },
        ]
    }
}

/// Default column layout for the learned-spells table. Slot `i` holds the
/// learned flag of spell id `i + 1` (slot = id − 1).
pub fn spell_columns() -> Vec<TableColumn> {
    vec![
        TableColumn {
            width_px: 60.0,
            label: "spell_id".into(),
            sort: None,
            has_filter: false,
        },
        TableColumn {
            width_px: 100.0,
            label: "learned".into(),
            sort: None,
            has_filter: false,
        },
    ]
}

/// Default column layout for the events table.
pub fn events_default_columns() -> Vec<TableColumn> {
    vec![
        TableColumn {
            width_px: 60.0,
            label: "event_id".into(),
            sort: None,
            has_filter: false,
        },
        TableColumn {
            width_px: 100.0,
            label: "required_event_id".into(),
            sort: None,
            has_filter: false,
        },
        TableColumn {
            width_px: 80.0,
            label: "event_type".into(),
            sort: None,
            has_filter: false,
        },
        TableColumn {
            width_px: 400.0,
            label: "script_filename".into(),
            sort: None,
            has_filter: false,
        },
        TableColumn {
            width_px: 100.0,
            label: "quest_threshold".into(),
            sort: None,
            has_filter: false,
        },
        TableColumn {
            width_px: 100.0,
            label: "quest_progress".into(),
            sort: None,
            has_filter: false,
        },
        TableColumn {
            width_px: 90.0,
            label: "quest_satisfied".into(),
            sort: None,
            has_filter: false,
        },
    ]
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum InventoryCategory {
    Event,
    Misc,
    Edit,
    Weapon,
    Heal,
}

#[cfg(test)]
mod tests {
    use super::*;
    use dispel_core::references::save_file::MonsterRecord;

    #[test]
    fn test_monster_columns_name_runtime_state_accurately() {
        let columns = MapsTableKind::Monsters.default_columns();
        let headers: Vec<&str> = columns.iter().map(|column| column.label.as_str()).collect();
        for header in ["own_entity_id", "selected_spell_id", "flee_throttle"] {
            assert!(headers.contains(&header), "missing column {header}");
        }

        let mut value = serde_json::to_value(MonsterRecord::default()).unwrap();
        let object = value.as_object_mut().unwrap();
        object.insert("own_entity_id".to_string(), serde_json::json!(7));
        object.insert("selected_spell_id".to_string(), serde_json::json!(11));
        object.insert("flee_throttle".to_string(), serde_json::json!(13));
        let restored: MonsterRecord = serde_json::from_value(value).unwrap();
        assert_eq!(restored.own_entity_id, 7);
        assert_eq!(restored.selected_spell_id, 11);
        assert_eq!(restored.flee_throttle, 13);
    }
}
