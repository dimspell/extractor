use iced::Task;

use crate::app::App;
use crate::editors::save_file_viewer::map_preview::state::EntityKind;
use crate::editors::save_file_viewer::message::{SaveFileViewerMessage, TableKey};
use crate::editors::save_file_viewer::state::{ResizeDrag, SaveFileSection, SaveFileViewerState};
use crate::message::{Message, MessageExt};

pub(crate) mod csv_export;
pub(crate) mod filter;
pub(crate) mod preview;
pub(crate) mod table;

use self::csv_export::{csv_default_filename, resolve_csv_export_data};
use self::filter::{compare_cells, handle_table_filter};
use self::preview::load_preview_sprites;
use self::table::{
    apply_resize_cursor, auto_size_column, character_table_data, events_table_data, hex_bytes,
    inventory_table_data, journal_table_data, maps_table_data, maps_table_indices, maps_table_rows,
};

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
    match key {
        TableKey::Events => state
            .events_table_state
            .column_widths
            .get(col)
            .copied()
            .unwrap_or(80.0),
        TableKey::Map(map, kind) => state
            .maps_table_states
            .get(map)
            .and_then(|m| m.get(&kind))
            .and_then(|ts| ts.column_widths.get(col).copied())
            .unwrap_or(80.0),
        TableKey::Inventory(cat) => state
            .inventory_table_states
            .get(&cat)
            .and_then(|ts| ts.column_widths.get(col).copied())
            .unwrap_or(80.0),
        TableKey::Character(kind) => state
            .character_table_states
            .get(&kind)
            .and_then(|ts| ts.column_widths.get(col).copied())
            .unwrap_or(80.0),
        TableKey::Journal(section) => state
            .journal_table_states
            .get(&section)
            .and_then(|ts| ts.column_widths.get(col).copied())
            .unwrap_or(80.0),
        TableKey::Waypoints => state
            .waypoint_table_state
            .column_widths
            .get(col)
            .copied()
            .unwrap_or(60.0),
        TableKey::WalkMilestones => state
            .walk_milestone_table_state
            .column_widths
            .get(col)
            .copied()
            .unwrap_or(80.0),
        TableKey::WalkCompletions => state
            .walk_completion_table_state
            .column_widths
            .get(col)
            .copied()
            .unwrap_or(80.0),
    }
}

/// Compute and apply an auto-size width for a column identified by `key`.
/// Falls back to the column's declared default width when a display cache is
/// not available yet, so the width is still reset to a usable value.
fn auto_size_column_by_key(state: &mut SaveFileViewerState, key: TableKey, col: usize) {
    let header = column_label_by_key(key, col);

    let width = match key {
        TableKey::Events => auto_size_column(
            &state.events_display_cache,
            &state.events_filtered_indices,
            col,
            &header,
        ),
        TableKey::Inventory(cat) => match (
            state.inventory_display_caches.get(&cat),
            state.inventory_filtered_indices.get(&cat),
        ) {
            (Some(rows), Some(indices)) => auto_size_column(rows, indices, col, &header),
            _ => default_column_width_by_key(key, col),
        },
        TableKey::Character(kind) => match (
            state.character_display_caches.get(&kind),
            state.character_filtered_indices.get(&kind),
        ) {
            (Some(rows), Some(indices)) => auto_size_column(rows, indices, col, &header),
            _ => default_column_width_by_key(key, col),
        },
        TableKey::Journal(section) => match (
            state.journal_display_caches.get(&section),
            state.journal_filtered_indices.get(&section),
        ) {
            (Some(rows), Some(indices)) => auto_size_column(rows, indices, col, &header),
            _ => default_column_width_by_key(key, col),
        },
        TableKey::Map(map, kind) => match state.maps_display_caches.get(map) {
            Some(cache) => {
                let rows = maps_table_rows(cache, kind);
                let indices = maps_table_indices(cache, kind);
                auto_size_column(rows, indices, col, &header)
            }
            None => default_column_width_by_key(key, col),
        },
        TableKey::Waypoints => {
            auto_size_column(&state.waypoint_cache, &state.waypoint_indices, col, &header)
        }
        TableKey::WalkMilestones => auto_size_column(
            &state.walk_milestone_cache,
            &state.walk_milestone_indices,
            col,
            &header,
        ),
        TableKey::WalkCompletions => auto_size_column(
            &state.walk_completion_cache,
            &state.walk_completion_indices,
            col,
            &header,
        ),
    };

    apply_column_width(state, key, col, width);
}

/// Declared pixel width of a column, used when its display cache is missing.
fn default_column_width_by_key(key: TableKey, col: usize) -> f32 {
    let columns = match key {
        TableKey::Events => crate::editors::save_file_viewer::state::events_default_columns(),
        TableKey::Map(_, kind) => kind.default_columns(),
        TableKey::Inventory(cat) => cat.default_columns(),
        TableKey::Character(kind) => kind.default_columns(),
        TableKey::Journal(section) => section.default_columns(),
        TableKey::Waypoints => crate::editors::save_file_viewer::state::waypoint_columns(),
        TableKey::WalkMilestones => {
            crate::editors::save_file_viewer::state::walk_milestone_columns()
        }
        TableKey::WalkCompletions => {
            crate::editors::save_file_viewer::state::walk_completion_columns()
        }
    };
    columns
        .into_iter()
        .nth(col)
        .map(|c| c.width_px)
        .unwrap_or(80.0)
}

/// Get the column header label for a table key.
fn column_label_by_key(key: TableKey, col: usize) -> String {
    match key {
        TableKey::Events => crate::editors::save_file_viewer::state::events_default_columns()
            .into_iter()
            .nth(col)
            .map(|c| c.label)
            .unwrap_or_default(),
        TableKey::Map(_, kind) => kind
            .default_columns()
            .into_iter()
            .nth(col)
            .map(|c| c.label)
            .unwrap_or_default(),
        TableKey::Inventory(cat) => cat
            .default_columns()
            .into_iter()
            .nth(col)
            .map(|c| c.label)
            .unwrap_or_default(),
        TableKey::Character(kind) => kind
            .default_columns()
            .into_iter()
            .nth(col)
            .map(|c| c.label)
            .unwrap_or_default(),
        TableKey::Journal(section) => section
            .default_columns()
            .into_iter()
            .nth(col)
            .map(|c| c.label)
            .unwrap_or_default(),
        TableKey::Waypoints => crate::editors::save_file_viewer::state::waypoint_columns()
            .into_iter()
            .nth(col)
            .map(|c| c.label)
            .unwrap_or_default(),
        TableKey::WalkMilestones => {
            crate::editors::save_file_viewer::state::walk_milestone_columns()
                .into_iter()
                .nth(col)
                .map(|c| c.label)
                .unwrap_or_default()
        }
        TableKey::WalkCompletions => {
            crate::editors::save_file_viewer::state::walk_completion_columns()
                .into_iter()
                .nth(col)
                .map(|c| c.label)
                .unwrap_or_default()
        }
    }
}

/// Set the width of a column for a given table key.
fn apply_column_width(state: &mut SaveFileViewerState, key: TableKey, col: usize, width: f32) {
    match key {
        TableKey::Events => {
            if let Some(w) = state.events_table_state.column_widths.get_mut(col) {
                *w = width;
            }
        }
        TableKey::Map(map, kind) => {
            if let Some(ts) = state
                .maps_table_states
                .get_mut(map)
                .and_then(|m| m.get_mut(&kind))
                && let Some(w) = ts.column_widths.get_mut(col)
            {
                *w = width;
            }
        }
        TableKey::Inventory(cat) => {
            if let Some(ts) = state.inventory_table_states.get_mut(&cat)
                && let Some(w) = ts.column_widths.get_mut(col)
            {
                *w = width;
            }
        }
        TableKey::Character(kind) => {
            if let Some(ts) = state.character_table_states.get_mut(&kind)
                && let Some(w) = ts.column_widths.get_mut(col)
            {
                *w = width;
            }
        }
        TableKey::Journal(section) => {
            if let Some(ts) = state.journal_table_states.get_mut(&section)
                && let Some(w) = ts.column_widths.get_mut(col)
            {
                *w = width;
            }
        }
        TableKey::Waypoints => {
            if let Some(w) = state.waypoint_table_state.column_widths.get_mut(col) {
                *w = width;
            }
        }
        TableKey::WalkMilestones => {
            if let Some(w) = state.walk_milestone_table_state.column_widths.get_mut(col) {
                *w = width;
            }
        }
        TableKey::WalkCompletions => {
            if let Some(w) = state.walk_completion_table_state.column_widths.get_mut(col) {
                *w = width;
            }
        }
    }
}

/// Build display rows for the read-only waypoint table.
fn waypoint_rows(data: &[u8]) -> Vec<Vec<String>> {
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
fn walk_milestone_rows(
    records: &[dispel_core::references::save_file::WalkMilestoneRecord],
) -> Vec<Vec<String>> {
    records
        .iter()
        .map(|record| {
            vec![
                record.id.to_string(),
                record.direction.to_string(),
                record.entity_state_byte.to_string(),
                record.decal_class.to_string(),
                record.x.to_string(),
                record.y.to_string(),
            ]
        })
        .collect()
}

/// Build display rows for decoded walk completions.
fn walk_completion_rows(
    records: &[dispel_core::references::save_file::WalkCompletionRecord],
) -> Vec<Vec<String>> {
    records
        .iter()
        .map(|record| {
            vec![
                record.id.to_string(),
                record.direction.to_string(),
                record.diagonal.to_string(),
                record.effect_sprite_index.to_string(),
                record.x.to_string(),
                record.y.to_string(),
            ]
        })
        .collect()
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

    match msg {
        SaveFileViewerMessage::SelectEventsSubView(sub_view) => {
            state.events_sub_view = sub_view;
            Task::none()
        }
        SaveFileViewerMessage::SelectSection(section) => {
            if state.active_section == SaveFileSection::SavedViewport
                && section != SaveFileSection::SavedViewport
            {
                state.show_preview = false;
                state.map_preview = None;
            }
            state.active_section = section;
            if section == SaveFileSection::SavedViewport {
                let active_map_index = state.save_file.as_ref().and_then(|save| {
                    save.maps
                        .iter()
                        .position(|map| map.map_id == save.post_maps.all_map_ini_id)
                });
                let Some(map_idx) = active_map_index else {
                    return Task::done(Message::System(crate::message::SystemMessage::ShowError(
                        "The active map is not present in this save file.".to_string(),
                    )));
                };
                state.selected_map = Some(map_idx);
                state.show_preview = false;
                state.map_preview = None;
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
        SaveFileViewerMessage::SelectCharacterKind(kind) => {
            state.character_kind = Some(kind);
            Task::none()
        }
        SaveFileViewerMessage::HexViewer(index, msg) => {
            if let Some(viewer) = state.raw_hex_viewers.get_mut(index) {
                hexedit::update(&mut viewer.state, &hexedit::HexEditorConfig::default(), msg)
                    .map(Message::hex_editor)
            } else {
                Task::none()
            }
        }
        SaveFileViewerMessage::SelectJournalSection(section) => {
            state.journal_section = section;
            state.selected_journal_entry = None;
            Task::none()
        }
        SaveFileViewerMessage::SelectMap(index) => {
            use crate::editors::save_file_viewer::state::MapsTableKind;
            // Clear preview if switching to a different map while preview is open
            if state.selected_map != Some(index) {
                state.show_preview = false;
                state.map_preview = None;
            }
            state.selected_map = Some(index);
            state.selected_entity_kind = MapsTableKind::Monsters;
            Task::none()
        }
        SaveFileViewerMessage::SelectEntityKind(kind) => {
            state.selected_entity_kind = kind;
            state.resizing = None;
            Task::none()
        }
        SaveFileViewerMessage::TogglePreview => {
            if state.show_preview {
                // Switching back to tables: drop preview state
                state.show_preview = false;
                state.map_preview = None;
                Task::none()
            } else {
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
                let game_path = app.state.workspace.game_path.clone();
                let Some(ref gp) = game_path else {
                    // No game path set — can't load maps; leave preview in loading state
                    return Task::none();
                };

                // Kick off async map file loading
                let gp = gp.clone();

                iced::Task::perform(
                    async move {
                        let stem =
                            crate::editors::map_editor::resolve_map_filename(map_id as i32, &gp);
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
                        let diagonal =
                            map_data.model.tiled_map_width + map_data.model.tiled_map_height;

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
                            crate::editors::save_file_viewer::message::SaveFileViewerMessage::MapPreviewLoaded(map_idx, result),
                        )
                    },
                )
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
                    state.active_section == SaveFileSection::SavedViewport
                        && save
                            .maps
                            .get(map_idx)
                            .is_some_and(|map| map.map_id == save.post_maps.all_map_ini_id)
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
        SaveFileViewerMessage::MapsTableSelect {
            map,
            kind,
            visible_idx,
        } => {
            let Some(cache) = state.maps_display_caches.get(map) else {
                return Task::none();
            };
            let Some(ts) = state
                .maps_table_states
                .get_mut(map)
                .and_then(|m| m.get_mut(&kind))
            else {
                return Task::none();
            };
            let orig = maps_table_indices(cache, kind).get(visible_idx).copied();
            ts.selected_orig = orig;
            Task::none()
        }
        SaveFileViewerMessage::MapsTableSort { map, kind, col } => {
            let Some(cache) = state.maps_display_caches.get_mut(map) else {
                return Task::none();
            };
            let Some(ts) = state
                .maps_table_states
                .get_mut(map)
                .and_then(|m| m.get_mut(&kind))
            else {
                return Task::none();
            };
            if ts.sort_column == Some(col) {
                ts.sort_ascending = !ts.sort_ascending;
            } else {
                ts.sort_column = Some(col);
                ts.sort_ascending = true;
            }
            let ascending = ts.sort_ascending;
            let (rows, indices) = maps_table_data(cache, kind);
            indices.sort_by(|&a, &b| compare_cells(rows, a, b, col, ascending));
            Task::none()
        }
        SaveFileViewerMessage::MapsTableStartResize { map, kind, col } => {
            let drag = try_begin_column_resize(state, TableKey::Map(map, kind), col);
            state.resizing = drag;
            Task::none()
        }
        SaveFileViewerMessage::MapsTableResetColumnWidth { map, kind, col } => {
            auto_size_column_by_key(state, TableKey::Map(map, kind), col);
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
        SaveFileViewerMessage::MapsTableScroll {
            map, kind, x, y, ..
        } => {
            if let Some(ts) = state
                .maps_table_states
                .get_mut(map)
                .and_then(|m| m.get_mut(&kind))
            {
                ts.table_state.scroll_offset = iced::Vector::new(x, y);
            }
            Task::none()
        }
        SaveFileViewerMessage::InventoryTableSelect { cat, visible_idx } => {
            if let Some(indices) = state.inventory_filtered_indices.get(&cat) {
                let orig = indices.get(visible_idx).copied();
                if let Some(ts) = state.inventory_table_states.get_mut(&cat) {
                    ts.selected_orig = orig;
                }
            }
            Task::none()
        }
        SaveFileViewerMessage::InventoryTableSort { cat, col } => {
            let Some(ts) = state.inventory_table_states.get_mut(&cat) else {
                return Task::none();
            };
            if ts.sort_column == Some(col) {
                ts.sort_ascending = !ts.sort_ascending;
            } else {
                ts.sort_column = Some(col);
                ts.sort_ascending = true;
            }
            let ascending = ts.sort_ascending;
            let (rows, indices) = inventory_table_data(
                &mut state.inventory_display_caches,
                &mut state.inventory_filtered_indices,
                cat,
            );
            indices.sort_by(|&a, &b| compare_cells(rows, a, b, col, ascending));
            Task::none()
        }
        SaveFileViewerMessage::InventoryTableStartResize { cat, col } => {
            let drag = try_begin_column_resize(state, TableKey::Inventory(cat), col);
            state.resizing = drag;
            Task::none()
        }
        SaveFileViewerMessage::InventoryTableResetColumnWidth { cat, col } => {
            auto_size_column_by_key(state, TableKey::Inventory(cat), col);
            Task::none()
        }
        SaveFileViewerMessage::InventoryTableScroll { cat, x, y, .. } => {
            if let Some(ts) = state.inventory_table_states.get_mut(&cat) {
                ts.table_state.scroll_offset = iced::Vector::new(x, y);
            }
            Task::none()
        }
        SaveFileViewerMessage::CharacterTableSelect { kind, visible_idx } => {
            if let Some(indices) = state.character_filtered_indices.get(&kind) {
                let orig = indices.get(visible_idx).copied();
                if let Some(ts) = state.character_table_states.get_mut(&kind) {
                    ts.selected_orig = orig;
                }
            }
            Task::none()
        }
        SaveFileViewerMessage::CharacterTableSort { kind, col } => {
            let Some(ts) = state.character_table_states.get_mut(&kind) else {
                return Task::none();
            };
            if ts.sort_column == Some(col) {
                ts.sort_ascending = !ts.sort_ascending;
            } else {
                ts.sort_column = Some(col);
                ts.sort_ascending = true;
            }
            let ascending = ts.sort_ascending;
            let (rows, indices) = character_table_data(
                &mut state.character_display_caches,
                &mut state.character_filtered_indices,
                kind,
            );
            indices.sort_by(|&a, &b| compare_cells(rows, a, b, col, ascending));
            Task::none()
        }
        SaveFileViewerMessage::CharacterTableStartResize { kind, col } => {
            let drag = try_begin_column_resize(state, TableKey::Character(kind), col);
            state.resizing = drag;
            Task::none()
        }
        SaveFileViewerMessage::CharacterTableResetColumnWidth { kind, col } => {
            auto_size_column_by_key(state, TableKey::Character(kind), col);
            Task::none()
        }
        SaveFileViewerMessage::CharacterTableScroll { kind, x, y, .. } => {
            if let Some(ts) = state.character_table_states.get_mut(&kind) {
                ts.table_state.scroll_offset = iced::Vector::new(x, y);
            }
            Task::none()
        }
        SaveFileViewerMessage::EventsTableSelect { visible_idx } => {
            let orig = state.events_filtered_indices.get(visible_idx).copied();
            state.events_table_state.selected_orig = orig;
            Task::none()
        }
        SaveFileViewerMessage::EventsTableSort { col } => {
            let ts = &mut state.events_table_state;
            if ts.sort_column == Some(col) {
                ts.sort_ascending = !ts.sort_ascending;
            } else {
                ts.sort_column = Some(col);
                ts.sort_ascending = true;
            }
            let ascending = ts.sort_ascending;
            let (rows, indices) = events_table_data(
                &mut state.events_display_cache,
                &mut state.events_filtered_indices,
            );
            indices.sort_by(|&a, &b| compare_cells(rows, a, b, col, ascending));
            Task::none()
        }
        SaveFileViewerMessage::EventsTableStartResize { col } => {
            let drag = try_begin_column_resize(state, TableKey::Events, col);
            state.resizing = drag;
            Task::none()
        }
        SaveFileViewerMessage::EventsTableResetColumnWidth { col } => {
            auto_size_column_by_key(state, TableKey::Events, col);
            Task::none()
        }
        SaveFileViewerMessage::EventsTableScroll { x, y, .. } => {
            state.events_table_state.table_state.scroll_offset = iced::Vector::new(x, y);
            Task::none()
        }
        SaveFileViewerMessage::JournalTableSelect {
            section,
            visible_idx,
        } => {
            if let Some(indices) = state.journal_filtered_indices.get(&section) {
                let orig = indices.get(visible_idx).copied();
                if let Some(ts) = state.journal_table_states.get_mut(&section) {
                    ts.selected_orig = orig;
                }
            }
            Task::none()
        }
        SaveFileViewerMessage::JournalTableSort { section, col } => {
            let ts = match state.journal_table_states.get_mut(&section) {
                Some(ts) => ts,
                None => return Task::none(),
            };
            if ts.sort_column == Some(col) {
                ts.sort_ascending = !ts.sort_ascending;
            } else {
                ts.sort_column = Some(col);
                ts.sort_ascending = true;
            }
            let ascending = ts.sort_ascending;
            let (rows, indices) = journal_table_data(
                &mut state.journal_display_caches,
                &mut state.journal_filtered_indices,
                section,
            );
            indices.sort_by(|&a, &b| compare_cells(rows, a, b, col, ascending));
            Task::none()
        }
        SaveFileViewerMessage::JournalTableStartResize { section, col } => {
            let drag = try_begin_column_resize(state, TableKey::Journal(section), col);
            state.resizing = drag;
            Task::none()
        }
        SaveFileViewerMessage::JournalTableResetColumnWidth { section, col } => {
            auto_size_column_by_key(state, TableKey::Journal(section), col);
            Task::none()
        }
        SaveFileViewerMessage::JournalTableScroll { section, x, y, .. } => {
            if let Some(ts) = state.journal_table_states.get_mut(&section) {
                ts.table_state.scroll_offset = iced::Vector::new(x, y);
            }
            Task::none()
        }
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
        SaveFileViewerMessage::Load(_) => {
            // Load is handled by app.rs::open_file_in_workspace via Task::perform
            state.loading = true;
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
                    // Build events display cache
                    let n = loaded.save_file.events.len();
                    let mut display_cache = Vec::with_capacity(n);
                    for ev in loaded.save_file.events.iter() {
                        display_cache.push(vec![
                            ev.event_id.to_string(),
                            ev.required_event_id.to_string(),
                            ev.event_type.to_string(),
                            ev.script_filename.clone(),
                            ev.execution_limit.to_string(),
                            ev.execution_count.to_string(),
                            ev.has_triggered.to_string(),
                        ]);
                    }
                    state.events_display_cache = display_cache;
                    state.events_filtered_indices = (0..n).collect();

                    // Read-only runtime and post-event tables.
                    state.waypoint_cache =
                        waypoint_rows(&loaded.save_file.character_state.waypoint_data);
                    state.waypoint_indices = (0..state.waypoint_cache.len()).collect();
                    state.waypoint_table_state = TableInteractionState {
                        column_widths: crate::editors::save_file_viewer::state::waypoint_columns()
                            .iter()
                            .map(|c| c.width_px)
                            .collect(),
                        ..Default::default()
                    };

                    state.walk_milestone_cache =
                        walk_milestone_rows(&loaded.save_file.post_events.walk_milestones);
                    state.walk_milestone_indices = (0..state.walk_milestone_cache.len()).collect();
                    state.walk_milestone_table_state = TableInteractionState {
                        column_widths:
                            crate::editors::save_file_viewer::state::walk_milestone_columns()
                                .iter()
                                .map(|c| c.width_px)
                                .collect(),
                        ..Default::default()
                    };

                    state.walk_completion_cache =
                        walk_completion_rows(&loaded.save_file.post_events.walk_completions);
                    state.walk_completion_indices =
                        (0..state.walk_completion_cache.len()).collect();
                    state.walk_completion_table_state = TableInteractionState {
                        column_widths:
                            crate::editors::save_file_viewer::state::walk_completion_columns()
                                .iter()
                                .map(|c| c.width_px)
                                .collect(),
                        ..Default::default()
                    };

                    state.raw_hex_viewers = loaded
                        .hex_editors
                        .into_iter()
                        .map(|d| {
                            use crate::editors::save_file_viewer::state::RawHexViewer;
                            let editor = hexedit::HexEditorState::from_bytes(
                                d.label.clone(),
                                d.data,
                                None,
                                None,
                            );
                            RawHexViewer {
                                label: d.label,
                                state: editor,
                            }
                        })
                        .collect();
                    // Build inventory display caches
                    use crate::editors::save_file_viewer::state::InventoryCategory;
                    let inv = &loaded.save_file.inventory;
                    let mut inv_caches = std::collections::HashMap::new();
                    inv_caches.insert(
                        InventoryCategory::Weapon,
                        inv.weapon_items
                            .iter()
                            .map(|item| {
                                vec![
                                    item.name.clone(),
                                    item.description.clone(),
                                    item.base_price.to_string(),
                                    item.weapon_item_id.to_string(),
                                    item.health_points.to_string(),
                                    item.mana_points.to_string(),
                                    item.strength.to_string(),
                                    item.agility.to_string(),
                                    item.wisdom.to_string(),
                                    item.constitution.to_string(),
                                    item.to_dodge.to_string(),
                                    item.to_hit.to_string(),
                                    item.attack.to_string(),
                                    item.defense.to_string(),
                                    item.magical_strength.to_string(),
                                    item.modification_budget.to_string(),
                                    item.weapon_proc.to_string(),
                                    item.padding3.to_string(),
                                    item.req_strength.to_string(),
                                    item.padding4.to_string(),
                                    item.req_agility.to_string(),
                                    item.padding5.to_string(),
                                    item.req_wisdom.to_string(),
                                    item.padding6.to_string(),
                                    item.padding7.to_string(),
                                    item.padding8.to_string(),
                                    item.item_category.to_string(),
                                    item.inventory_instance_id.to_string(),
                                ]
                            })
                            .collect(),
                    );
                    inv_caches.insert(
                        InventoryCategory::Heal,
                        inv.heal_items
                            .iter()
                            .map(|item| {
                                vec![
                                    item.name.clone(),
                                    item.description.clone(),
                                    item.base_price.to_string(),
                                    item.heal_item_id.to_string(),
                                    item.health_points.to_string(),
                                    item.mana_points.to_string(),
                                    item.restore_full_health.to_string(),
                                    item.restore_full_mana.to_string(),
                                    item.poison_heal.to_string(),
                                    item.cures_paralysis.to_string(),
                                    item.polimorph_heal.to_string(),
                                    item.reserved_definition_byte.to_string(),
                                    item.item_category.to_string(),
                                    item.inventory_record_index.to_string(),
                                    hex_bytes(&item.reserved_runtime_bytes),
                                ]
                            })
                            .collect(),
                    );
                    inv_caches.insert(
                        InventoryCategory::Edit,
                        inv.edit_items
                            .iter()
                            .map(|item| {
                                vec![
                                    item.name.clone(),
                                    item.description.clone(),
                                    item.base_price.to_string(),
                                    item.edit_item_id.to_string(),
                                    item.health_points.to_string(),
                                    item.mana_points.to_string(),
                                    item.strength.to_string(),
                                    item.agility.to_string(),
                                    item.wisdom.to_string(),
                                    item.constitution.to_string(),
                                    item.to_dodge.to_string(),
                                    item.to_hit.to_string(),
                                    item.offense.to_string(),
                                    item.defense.to_string(),
                                    item.magical_power.to_string(),
                                    item.modification_cost.to_string(),
                                    item.reserved_byte.to_string(),
                                    item.modifies_item.to_string(),
                                    item.additional_effect.to_string(),
                                    item.item_category.to_string(),
                                    item.item_category_padding.to_string(),
                                    item.inventory_record_index.to_string(),
                                ]
                            })
                            .collect(),
                    );
                    inv_caches.insert(
                        InventoryCategory::Event,
                        inv.event_items
                            .iter()
                            .map(|item| {
                                vec![
                                    item.name.clone(),
                                    item.description.clone(),
                                    item.base_price.to_string(),
                                    item.event_item_id.to_string(),
                                    item.item_category.to_string(),
                                    item.item_category_padding.to_string(),
                                    item.inventory_record_index.to_string(),
                                ]
                            })
                            .collect(),
                    );
                    inv_caches.insert(
                        InventoryCategory::Misc,
                        inv.misc_items
                            .iter()
                            .map(|item| {
                                vec![
                                    item.name.clone(),
                                    item.description.clone(),
                                    item.base_price.to_string(),
                                    hex_bytes(&item.reserved_mark_tail_bytes),
                                    item.misc_item_id.to_string(),
                                    item.item_category.to_string(),
                                    item.inventory_record_index.to_string(),
                                    item.inventory_instance_id.to_string(),
                                ]
                            })
                            .collect(),
                    );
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
                    use crate::editors::save_file_viewer::state::CharacterTableKind;
                    let slots = &loaded.save_file.inventory_slots;
                    let mut char_caches: std::collections::HashMap<
                        CharacterTableKind,
                        Vec<Vec<String>>,
                    > = std::collections::HashMap::new();
                    char_caches.insert(
                        CharacterTableKind::Equipment,
                        slots
                            .equipped_equipment
                            .iter()
                            .map(|s| {
                                vec![
                                    s.panel_slot_marker.to_string(),
                                    s.weapon_catalog_index.to_string(),
                                    s.weapon_inventory_instance_id.to_string(),
                                ]
                            })
                            .collect(),
                    );
                    char_caches.insert(
                        CharacterTableKind::BeltPotions,
                        slots
                            .belt_potions
                            .iter()
                            .map(|s| {
                                vec![
                                    s.item_category.to_string(),
                                    s.item_catalog_index.to_string(),
                                    s.icon_x.to_string(),
                                    s.icon_y.to_string(),
                                ]
                            })
                            .collect(),
                    );
                    char_caches.insert(
                        CharacterTableKind::InventoryPlacement,
                        slots
                            .inventory_placement
                            .iter()
                            .map(|e| {
                                vec![
                                    e.item_category.to_string(),
                                    e.item_catalog_index.to_string(),
                                    e.icon_x.to_string(),
                                    e.icon_y.to_string(),
                                    e.item_instance_index.to_string(),
                                ]
                            })
                            .collect(),
                    );
                    state.character_display_caches = char_caches;
                    state.character_filtered_indices = state
                        .character_display_caches
                        .iter()
                        .map(|(kind, rows)| {
                            let indices: Vec<usize> = (0..rows.len()).collect();
                            (*kind, indices)
                        })
                        .collect();
                    // Build per-kind character table interaction state.
                    // Column widths are initialised from each kind's default layout.
                    let mut char_states: std::collections::HashMap<
                        CharacterTableKind,
                        TableInteractionState,
                    > = std::collections::HashMap::new();
                    for kind in CharacterTableKind::all() {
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
                    state.character_table_states = char_states;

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
                    let maps_caches: Vec<
                        crate::editors::save_file_viewer::state::MapsDisplayCaches,
                    > = loaded
                        .save_file
                        .maps
                        .iter()
                        .map(|map| {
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
                                            m.awake_flag.to_string(),
                                            m.combat_target_entity_index.to_string(),
                                            m.event_id_on_kill.to_string(),
                                            m.status_effect_parameter.to_string(),
                                            m.current_position_x.to_string(),
                                            m.current_position_y.to_string(),
                                            m.spawn_position_x.to_string(),
                                            m.spawn_position_y.to_string(),
                                            m.home_position_x.to_string(),
                                            m.home_position_y.to_string(),
                                            m.render_direction_flag.to_string(),
                                            m.cell_offset_x.to_string(),
                                            m.cell_offset_y.to_string(),
                                            m.own_entity_id.to_string(),
                                            m.constructor_marker.to_string(),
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
                                            m.path_buffer_position_x.to_string(),
                                            m.path_buffer_position_y.to_string(),
                                            m.nested_summon_flag.to_string(),
                                            hex_bytes(&m.nested_summon_record),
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
                                            n.reserved_runtime_90.to_string(),
                                            n.reserved_runtime_94.to_string(),
                                            n.npc_ref_party_member_slot.to_string(),
                                            n.npc_ref_show_on_event_id.to_string(),
                                            n.npc_ref_movement_mode.to_string(),
                                            n.waypoint1_filled.to_string(),
                                            n.waypoint1_x.to_string(),
                                            n.waypoint1_y.to_string(),
                                            n.waypoint1_wait_time.to_string(),
                                            n.waypoint1_facing_direction.to_string(),
                                            n.waypoint1_reserved.to_string(),
                                            n.waypoint2_filled.to_string(),
                                            n.waypoint2_x.to_string(),
                                            n.waypoint2_y.to_string(),
                                            n.waypoint2_wait_time.to_string(),
                                            n.waypoint2_facing_direction.to_string(),
                                            n.waypoint2_reserved.to_string(),
                                            n.waypoint3_filled.to_string(),
                                            n.waypoint3_x.to_string(),
                                            n.waypoint3_y.to_string(),
                                            n.waypoint3_wait_time.to_string(),
                                            n.waypoint3_facing_direction.to_string(),
                                            n.waypoint3_reserved.to_string(),
                                            n.waypoint4_filled.to_string(),
                                            n.waypoint4_x.to_string(),
                                            n.waypoint4_y.to_string(),
                                            n.waypoint4_wait_time.to_string(),
                                            n.waypoint4_facing_direction.to_string(),
                                            n.waypoint4_reserved.to_string(),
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
                                            e.required_item_and_padding.to_string(),
                                            e.required_item2_and_padding.to_string(),
                                            e.requirement_range_2_start.to_string(),
                                            e.requirement_range_2_end.to_string(),
                                            e.requirement_range_3_start.to_string(),
                                            e.requirement_range_3_end.to_string(),
                                            e.gold_amount.to_string(),
                                            e.loot_item_and_padding.to_string(),
                                            e.loot_item_count.to_string(),
                                            e.additional_loot_1.to_string(),
                                            e.additional_loot_1_count.to_string(),
                                            e.additional_loot_2.to_string(),
                                            e.additional_loot_2_count.to_string(),
                                            e.loot_delivery_mode.to_string(),
                                            e.is_trapped.to_string(),
                                            e.trap_spell_id.to_string(),
                                            e.interaction_config_reserved_1.to_string(),
                                            e.interaction_config_reserved_2.to_string(),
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
                                            d.padding3.to_string(),
                                            d.req_strength.to_string(),
                                            d.padding4.to_string(),
                                            d.req_agility.to_string(),
                                            d.padding5.to_string(),
                                            d.req_wisdom.to_string(),
                                            d.padding6.to_string(),
                                            d.padding7.to_string(),
                                            d.padding8.to_string(),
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
                                            hex_bytes(&d.reserved_trailer),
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
                                            d.reserved_byte.to_string(),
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
                            }
                        })
                        .collect();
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
                        let cache: Vec<Vec<String>> = entries
                            .iter()
                            .map(|entry| {
                                // let hex_rest: Vec<String> =
                                //     entry.rest.iter().map(|b| format!("{:02X}", b)).collect();
                                vec![
                                    entry.entry_index.to_string(),
                                    entry.quest_title.clone(),
                                    entry.quest_id.to_string(),
                                    entry.follow_up_quest_id_1.to_string(),
                                    entry.follow_up_quest_id_2.to_string(),
                                    entry.is_completed.to_string(),
                                    // hex_rest.join(" "),
                                ]
                            })
                            .collect();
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
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::App;
    use crate::editors::save_file_viewer::state::{
        CharacterTableKind, InventoryCategory, TableInteractionState,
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
            id: 777,
            x: 11,
            y: 12,
            ..Default::default()
        };
        let rows = walk_milestone_rows(&[milestone]);
        assert_eq!(rows[0][0], "777");
        assert_eq!(rows[0][4], "11");

        let completion = dispel_core::references::save_file::WalkCompletionRecord {
            id: 888,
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
        let kind = CharacterTableKind::Equipment;
        let cat = InventoryCategory::Weapon;
        let state = SaveFileViewerState {
            resizing: Some(ResizeDrag {
                key: TableKey::Character(kind),
                col: 0,
                anchor_width: 100.0,
                anchor_cursor_x: None,
            }),
            character_table_states: [(kind, table(100.0))].into_iter().collect(),
            inventory_table_states: [(cat, table(100.0))].into_iter().collect(),
            ..Default::default()
        };
        let mut app = viewer_app(state);

        let _ = handle(SaveFileViewerMessage::TableResizeCursor(200.0), &mut app);
        assert_eq!(
            app.state.editors.save_file_viewers[&0].character_table_states[&kind].column_widths[0],
            100.0,
            "first cursor event only sets the anchor"
        );

        let _ = handle(SaveFileViewerMessage::TableResizeCursor(225.0), &mut app);
        let viewer = &app.state.editors.save_file_viewers[&0];
        assert_eq!(
            viewer.character_table_states[&kind].column_widths[0], 125.0,
            "character column follows the shared resize message"
        );
        assert_eq!(
            viewer.inventory_table_states[&cat].column_widths[0], 100.0,
            "inventory column must be untouched"
        );

        let _ = handle(SaveFileViewerMessage::TableEndResize, &mut app);
        assert!(app.state.editors.save_file_viewers[&0].resizing.is_none());
    }
}
