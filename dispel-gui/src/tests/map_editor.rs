#[cfg(test)]
mod map_editor_entity_tests {
    use crate::app::App;
    use crate::components::map_render::traits::MapRenderSource;
    use crate::editors::map_editor;
    use crate::editors::map_editor::message::MapLayer;
    use crate::editors::map_editor::{
        MapEditAction, MapEditorMessage, MapEditorState, SelectedEntity,
    };
    use crate::workspace::Workspace;
    use crate::workspace::{EditorType, WorkspaceTab};
    use dispel_core::MonsterRef;
    use std::path::PathBuf;

    #[test]
    fn test_collision_layers_and_selection_labels() {
        let view = include_str!("../editors/map_editor/view/mod.rs");
        assert!(view.contains("\"Collisions\""));
        assert!(view.contains("\"Collision IDs\""));
        assert!(MapLayer::ALL.contains(&MapLayer::Collisions));
        assert!(MapLayer::ALL.contains(&MapLayer::CollisionIds));
        let _tile = SelectedEntity::CollisionTile(1, 2);
        let _id_tile = SelectedEntity::CollisionIdTile(3, 4);
    }

    // ── MapEditorState undo stack unit tests ──────────────────────────────

    #[test]
    fn push_undo_adds_to_front_and_clears_redo() {
        let mut state = MapEditorState::default();
        let action = MapEditAction {
            entity: SelectedEntity::Monster(0),
            field: "name".into(),
            old_value: "old".into(),
            new_value: "new".into(),
        };
        state.push_undo(action);

        assert_eq!(state.data.undo_stack.len(), 1);
        assert!(state.data.redo_stack.is_empty(), "redo cleared");
        assert!(state.data.dirty, "marked dirty");
    }

    #[test]
    fn pop_undo_returns_action_and_pushes_inverted_to_redo() {
        let mut state = MapEditorState::default();
        state.push_undo(MapEditAction {
            entity: SelectedEntity::Npc(0),
            field: "name".into(),
            old_value: "old".into(),
            new_value: "new".into(),
        });

        let action = state.pop_undo().expect("undo action available");
        assert_eq!(action.old_value, "old", "old_value preserved");
        assert_eq!(action.new_value, "new", "new_value preserved");

        // Redo should have the same action (not inverted)
        assert_eq!(state.data.redo_stack.len(), 1);
        let redo_action = state.data.redo_stack.front().unwrap();
        assert_eq!(redo_action.old_value, "old", "redo old_value preserved");
        assert_eq!(redo_action.new_value, "new", "redo new_value preserved");
    }

    #[test]
    fn pop_redo_returns_action_and_pushes_back_to_undo() {
        let mut state = MapEditorState::default();
        state.push_undo(MapEditAction {
            entity: SelectedEntity::Extra(0),
            field: "name".into(),
            old_value: "old".into(),
            new_value: "new".into(),
        });

        // Undo once
        let _ = state.pop_undo();
        assert!(state.data.undo_stack.is_empty());
        assert_eq!(state.data.redo_stack.len(), 1);

        // Redo
        let action = state.pop_redo().expect("redo action available");
        assert_eq!(action.old_value, "old", "redo old_value preserved");
        assert_eq!(action.new_value, "new", "redo new_value preserved");

        assert_eq!(state.data.undo_stack.len(), 1, "pushed back to undo");
        assert!(state.data.redo_stack.is_empty(), "redo consumed");
    }

    #[test]
    fn pop_undo_empty_stack_returns_none() {
        let mut state = MapEditorState::default();
        assert!(state.pop_undo().is_none());
    }

    #[test]
    fn pop_redo_empty_stack_returns_none() {
        let mut state = MapEditorState::default();
        assert!(state.pop_redo().is_none());
    }

    #[test]
    fn push_undo_caps_at_max_history() {
        let mut state = MapEditorState::default();
        // MAX_MAP_HISTORY = 100
        for i in 0..200 {
            state.push_undo(MapEditAction {
                entity: SelectedEntity::Monster(i),
                field: "map_x".into(),
                old_value: format!("{i}"),
                new_value: format!("{}", i + 1),
            });
        }
        assert_eq!(
            state.data.undo_stack.len(),
            100,
            "capped at MAX_MAP_HISTORY"
        );
        // Oldest entries are dropped
        let first = state.data.undo_stack.back().unwrap();
        assert_eq!(
            first.entity,
            SelectedEntity::Monster(100),
            "oldest entry is index 100 (dropped 0-99)"
        );
    }

    #[test]
    fn push_undo_clears_redo_stack() {
        let mut state = MapEditorState::default();
        state.push_undo(MapEditAction {
            entity: SelectedEntity::Monster(0),
            field: "name".into(),
            old_value: "old".into(),
            new_value: "new".into(),
        });
        let _ = state.pop_undo();
        assert_eq!(state.data.redo_stack.len(), 1);

        // Push a new action — clears redo
        state.push_undo(MapEditAction {
            entity: SelectedEntity::Npc(0),
            field: "name".into(),
            old_value: "old2".into(),
            new_value: "new2".into(),
        });
        assert!(state.data.redo_stack.is_empty(), "redo cleared on new edit");
    }

    #[test]
    fn undo_redo_round_trip_preserves_values() {
        let mut state = MapEditorState::default();
        state.push_undo(MapEditAction {
            entity: SelectedEntity::Monster(0),
            field: "map_x".into(),
            old_value: "10".into(),
            new_value: "20".into(),
        });

        let undo = state.pop_undo().unwrap();
        assert_eq!(undo.old_value, "10");
        assert_eq!(undo.new_value, "20");

        let redo = state.pop_redo().unwrap();
        // Values are not swapped — preserves original old/new throughout.
        assert_eq!(redo.old_value, "10");
        assert_eq!(redo.new_value, "20");
    }

    // ── Entity field_changed integration tests ────────────────────────────

    fn app_with_map_editor() -> App {
        let mut app = App::test_new(Workspace::new());
        let tab_id = 0;

        // Push a workspace tab so set_tab_modified can find it
        app.state.workspace.tabs.push(WorkspaceTab {
            id: tab_id,
            label: "test.map".into(),
            path: Some(PathBuf::from("test.map")),
            editor_type: EditorType::MapEditor,
            modified: false,
            pinned: false,
        });

        // Insert a MapEditorState with one monster
        let mut map_state = MapEditorState::default();
        map_state.data.monsters = vec![MonsterRef {
            index: 0,
            monster_db_id: 1,
            map_x: 100,
            map_y: 200,
            ..Default::default()
        }];
        app.state.editors.map_editors.insert(tab_id, map_state);

        app
    }

    #[test]
    fn entity_field_changed_monster_updates_value_and_undo_stack() {
        let mut app = app_with_map_editor();
        let tab_id = 0;

        let task = map_editor::handle(
            MapEditorMessage::EntityFieldChanged(
                tab_id,
                SelectedEntity::Monster(0),
                "map_x".into(),
                "150".into(),
            ),
            &mut app,
        );

        assert_eq!(task.units(), 0, "EntityFieldChanged produces no task");
        assert_eq!(
            app.state.editors.map_editors[&tab_id].data.monsters[0].map_x, 150,
            "monster map_x updated"
        );
        assert!(
            !app.state.editors.map_editors[&tab_id]
                .data
                .undo_stack
                .is_empty(),
            "undo stack has entry"
        );
        assert!(app.state.workspace.tabs[0].modified, "tab marked modified");
    }

    #[test]
    fn entity_field_changed_nonexistent_tab_id_is_noop() {
        let mut app = app_with_map_editor();

        let task = map_editor::handle(
            MapEditorMessage::EntityFieldChanged(
                999,
                SelectedEntity::Monster(0),
                "map_x".into(),
                "150".into(),
            ),
            &mut app,
        );

        assert_eq!(task.units(), 0, "no-op for unknown tab_id");
    }

    #[test]
    fn entity_field_changed_unchanged_value_does_not_push_undo() {
        let mut app = app_with_map_editor();
        let tab_id = 0;

        // Set same value — old_value (100) == new_value (100)
        let task = map_editor::handle(
            MapEditorMessage::EntityFieldChanged(
                tab_id,
                SelectedEntity::Monster(0),
                "map_x".into(),
                "100".into(),
            ),
            &mut app,
        );

        assert_eq!(task.units(), 0);
        assert!(
            app.state.editors.map_editors[&tab_id]
                .data
                .undo_stack
                .is_empty(),
            "no undo for unchanged value"
        );
        assert!(
            !app.state.workspace.tabs[0].modified,
            "tab not marked modified"
        );
    }

    #[test]
    fn entity_field_changed_nonexistent_monster_index_does_not_panic() {
        let mut app = app_with_map_editor();
        let tab_id = 0;

        // Only monster 0 exists, use idx 5
        let task = map_editor::handle(
            MapEditorMessage::EntityFieldChanged(
                tab_id,
                SelectedEntity::Monster(5),
                "map_x".into(),
                "150".into(),
            ),
            &mut app,
        );

        assert_eq!(task.units(), 0);
        assert!(
            app.state.editors.map_editors[&tab_id]
                .data
                .undo_stack
                .is_empty(),
            "no undo when entity index out of bounds"
        );
    }

    #[test]
    fn entity_undo_monster_reverts_field_and_pushes_redo() {
        let mut app = app_with_map_editor();
        let tab_id = 0;

        // Make an edit
        let _ = map_editor::handle(
            MapEditorMessage::EntityFieldChanged(
                tab_id,
                SelectedEntity::Monster(0),
                "map_x".into(),
                "150".into(),
            ),
            &mut app,
        );
        assert!(app.state.workspace.tabs[0].modified, "tab dirty after edit");

        // Undo
        let task = map_editor::handle(MapEditorMessage::Undo(tab_id), &mut app);
        assert_eq!(task.units(), 0);
        assert_eq!(
            app.state.editors.map_editors[&tab_id].data.monsters[0].map_x, 100,
            "map_x reverted to original"
        );
        assert!(
            app.state.editors.map_editors[&tab_id]
                .data
                .undo_stack
                .is_empty(),
            "undo stack consumed"
        );
        assert_eq!(
            app.state.editors.map_editors[&tab_id].data.redo_stack.len(),
            1,
            "redo stack has entry"
        );
    }

    #[test]
    fn entity_redo_restores_field() {
        let mut app = app_with_map_editor();
        let tab_id = 0;

        // Edit: map_x 100 → 150
        let _ = map_editor::handle(
            MapEditorMessage::EntityFieldChanged(
                tab_id,
                SelectedEntity::Monster(0),
                "map_x".into(),
                "150".into(),
            ),
            &mut app,
        );

        // Undo: 150 → 100
        let _ = map_editor::handle(MapEditorMessage::Undo(tab_id), &mut app);
        assert_eq!(
            app.state.editors.map_editors[&tab_id].data.monsters[0].map_x,
            100
        );

        // Redo: 100 → 150
        let task = map_editor::handle(MapEditorMessage::Redo(tab_id), &mut app);
        assert_eq!(task.units(), 0);
        assert_eq!(
            app.state.editors.map_editors[&tab_id].data.monsters[0].map_x, 150,
            "map_x restored to edited value"
        );
        assert!(
            app.state.editors.map_editors[&tab_id]
                .data
                .redo_stack
                .is_empty(),
            "redo stack consumed"
        );
    }

    #[test]
    fn entity_undo_empty_stack_does_not_panic() {
        let mut app = app_with_map_editor();
        let tab_id = 0;

        let task = map_editor::handle(MapEditorMessage::Undo(tab_id), &mut app);
        assert_eq!(task.units(), 0);
    }

    #[test]
    fn entity_undo_nonexistent_tab_id_does_not_panic() {
        let mut app = app_with_map_editor();

        let task = map_editor::handle(MapEditorMessage::Undo(999), &mut app);
        assert_eq!(task.units(), 0);
    }

    #[test]
    fn entity_redo_empty_stack_does_not_panic() {
        let mut app = app_with_map_editor();
        let tab_id = 0;

        let task = map_editor::handle(MapEditorMessage::Redo(tab_id), &mut app);
        assert_eq!(task.units(), 0);
    }

    #[test]
    fn entity_field_changed_works_for_npc_field() {
        let mut app = App::test_new(Workspace::new());
        let tab_id = 0;

        app.state.workspace.tabs.push(WorkspaceTab {
            id: tab_id,
            label: "test.map".into(),
            path: Some(PathBuf::from("test.map")),
            editor_type: EditorType::MapEditor,
            modified: false,
            pinned: false,
        });

        let mut map_state = MapEditorState::default();
        map_state.data.npcs = vec![dispel_core::NPC {
            name: "Guard".into(),
            ..Default::default()
        }];
        app.state.editors.map_editors.insert(tab_id, map_state);

        let task = map_editor::handle(
            MapEditorMessage::EntityFieldChanged(
                tab_id,
                SelectedEntity::Npc(0),
                "name".into(),
                "Guard Captain".into(),
            ),
            &mut app,
        );

        assert_eq!(task.units(), 0);
        assert_eq!(
            app.state.editors.map_editors[&tab_id].data.npcs[0].name, "Guard Captain",
            "NPC name updated"
        );
    }

    #[test]
    fn entity_field_changed_works_for_extra_field() {
        let mut app = App::test_new(Workspace::new());
        let tab_id = 0;

        app.state.workspace.tabs.push(WorkspaceTab {
            id: tab_id,
            label: "test.map".into(),
            path: Some(PathBuf::from("test.map")),
            editor_type: EditorType::MapEditor,
            modified: false,
            pinned: false,
        });

        let mut map_state = MapEditorState::default();
        map_state.data.extra_refs = vec![dispel_core::ExtraRef {
            record_index: 1,
            ..Default::default()
        }];
        app.state.editors.map_editors.insert(tab_id, map_state);

        let task = map_editor::handle(
            MapEditorMessage::EntityFieldChanged(
                tab_id,
                SelectedEntity::Extra(0),
                "record_index".into(),
                "99".into(),
            ),
            &mut app,
        );

        assert_eq!(task.units(), 0);
        assert_eq!(
            app.state.editors.map_editors[&tab_id].data.extra_refs[0].record_index, 99,
            "ExtraRef record index updated"
        );
    }

    #[test]
    fn entity_field_changed_collision_tile_does_not_push_undo() {
        let mut app = app_with_map_editor();
        let tab_id = 0;

        let task = map_editor::handle(
            MapEditorMessage::EntityFieldChanged(
                tab_id,
                SelectedEntity::CollisionTile(5, 10),
                "collision_id".into(),
                "1".into(),
            ),
            &mut app,
        );

        assert_eq!(task.units(), 0, "EntityFieldChanged produces no task");
        assert!(
            app.state.editors.map_editors[&tab_id]
                .data
                .undo_stack
                .is_empty(),
            "collision tile field_changed should not push undo"
        );
        assert!(
            app.state.editors.map_editors[&tab_id]
                .data
                .redo_stack
                .is_empty(),
            "redo stack should also be empty"
        );
    }

    #[test]
    fn entity_field_changed_npc_ini_id_updates_value_and_undo_stack() {
        let mut app = App::test_new(Workspace::new());
        let tab_id = 0;

        app.state.workspace.tabs.push(WorkspaceTab {
            id: tab_id,
            label: "test.map".into(),
            path: Some(PathBuf::from("test.map")),
            editor_type: EditorType::MapEditor,
            modified: false,
            pinned: false,
        });

        // Set game_path so the sprite recompute guard passes
        app.state.workspace.game_path = Some(PathBuf::from("/tmp"));

        let mut map_state = MapEditorState::default();
        map_state.data.npcs = vec![dispel_core::NPC {
            npc_ini_id: 1,
            waypoint1_facing_direction: dispel_core::NpcLookingDirection::Right,
            ..Default::default()
        }];
        app.state.editors.map_editors.insert(tab_id, map_state);

        let task = map_editor::handle(
            MapEditorMessage::EntityFieldChanged(
                tab_id,
                SelectedEntity::Npc(0),
                "npc_ini_id".into(),
                "5".into(),
            ),
            &mut app,
        );

        assert_eq!(task.units(), 0, "EntityFieldChanged produces no task");
        assert_eq!(
            app.state.editors.map_editors[&tab_id].data.npcs[0].npc_ini_id, 5,
            "NPC INI ID updated"
        );
        assert_eq!(
            app.state.editors.map_editors[&tab_id].data.undo_stack.len(),
            1,
            "undo stack has one entry"
        );
        assert!(app.state.workspace.tabs[0].modified, "tab marked modified");
    }

    #[test]
    fn entity_multiple_edits_produce_ordered_undo_stack() {
        let mut app = app_with_map_editor();
        let tab_id = 0;

        // Edit 1: map_x 100 → 150
        let _ = map_editor::handle(
            MapEditorMessage::EntityFieldChanged(
                tab_id,
                SelectedEntity::Monster(0),
                "map_x".into(),
                "150".into(),
            ),
            &mut app,
        );

        // Edit 2: map_x 150 → 200
        let _ = map_editor::handle(
            MapEditorMessage::EntityFieldChanged(
                tab_id,
                SelectedEntity::Monster(0),
                "map_x".into(),
                "200".into(),
            ),
            &mut app,
        );

        // Undo 1: 200 → 150
        let _ = map_editor::handle(MapEditorMessage::Undo(tab_id), &mut app);
        assert_eq!(
            app.state.editors.map_editors[&tab_id].data.monsters[0].map_x, 150,
            "first undo: 200 → 150"
        );

        // Undo 2: 150 → 100
        let _ = map_editor::handle(MapEditorMessage::Undo(tab_id), &mut app);
        assert_eq!(
            app.state.editors.map_editors[&tab_id].data.monsters[0].map_x, 100,
            "second undo: 150 → 100"
        );

        // Redo 1: 100 → 150
        let _ = map_editor::handle(MapEditorMessage::Redo(tab_id), &mut app);
        assert_eq!(
            app.state.editors.map_editors[&tab_id].data.monsters[0].map_x, 150,
            "first redo: 100 → 150"
        );
    }

    // ── Shadow/lighting layer ──────────────────────────────────────────────

    /// Fixture game directory (same convention as update/map.rs tests).
    fn fixture_game_path() -> Option<PathBuf> {
        let p = PathBuf::from("../fixtures/Dispel");
        p.exists().then_some(p)
    }

    #[test]
    fn shadows_layer_defaults_visible() {
        let state = MapEditorState::default();
        assert!(
            state.view.show_shadows,
            "shadow pass enabled by default, matching observed behavior"
        );
    }

    #[test]
    fn layer_toggle_shadows_flips_visibility_and_back() {
        let mut app = app_with_map_editor();
        let tab_id = 0;
        let before = app.state.editors.map_editors[&tab_id].view.show_shadows;

        let task = map_editor::handle(
            MapEditorMessage::LayerToggled(tab_id, MapLayer::Shadows),
            &mut app,
        );
        assert_eq!(task.units(), 0);
        let after = app.state.editors.map_editors[&tab_id].view.show_shadows;
        assert_ne!(before, after, "LayerToggled(Shadows) flips visibility");

        // Toggling again restores the original state.
        let _ = map_editor::handle(
            MapEditorMessage::LayerToggled(tab_id, MapLayer::Shadows),
            &mut app,
        );
        assert_eq!(
            app.state.editors.map_editors[&tab_id].view.show_shadows, before,
            "second toggle restores original visibility"
        );
    }

    #[test]
    fn derived_map_overlay_layers_default_hidden_and_toggle_independently() {
        let mut app = app_with_map_editor();
        let tab_id = 0;
        let view = &app.state.editors.map_editors[&tab_id].view;
        assert!(!view.show_under_roof_markers);
        assert!(!view.show_no_spell_cast_zones);
        assert!(!view.show_btl_overlays_in_dark_maps);

        let _ = map_editor::handle(
            MapEditorMessage::LayerToggled(tab_id, MapLayer::UnderRoofMarkers),
            &mut app,
        );
        assert!(
            app.state.editors.map_editors[&tab_id]
                .view
                .show_under_roof_markers
        );
        assert!(
            !app.state.editors.map_editors[&tab_id]
                .view
                .show_no_spell_cast_zones
        );
        assert!(
            !app.state.editors.map_editors[&tab_id]
                .view
                .show_btl_overlays_in_dark_maps
        );

        let _ = map_editor::handle(
            MapEditorMessage::LayerToggled(tab_id, MapLayer::NoSpellCastZones),
            &mut app,
        );
        let _ = map_editor::handle(
            MapEditorMessage::LayerToggled(tab_id, MapLayer::BtlOverlaysInDarkMaps),
            &mut app,
        );
        let view = &app.state.editors.map_editors[&tab_id].view;
        assert!(view.show_under_roof_markers);
        assert!(view.show_no_spell_cast_zones);
        assert!(view.show_btl_overlays_in_dark_maps);
    }

    #[test]
    #[ignore = "requires local game fixtures"]
    fn light_map_loads_no_shadow_data() {
        let gp = fixture_game_path().expect("local game fixtures are required for this test");
        // cat1 is flagged Light (0) in AllMap.ini → no lighting pass
        // is applied there.
        assert!(
            dispel_core::map::render::load_fog_if_dark(&gp, "cat1").is_none(),
            "Light maps must not load shadow data"
        );
    }

    #[test]
    #[ignore = "requires local game fixtures"]
    fn dark_map_loads_fog_data_with_known_factors() {
        let gp = fixture_game_path().expect("local game fixtures are required for this test");
        // final is flagged Dark (1) in AllMap.ini.
        let fog = dispel_core::map::render::load_fog_if_dark(&gp, "final")
            .expect("Dark map must load fogdata.dat");
        // Known values from the shipped ExtraInGame/fogdata.dat: level 1 is
        // uniformly near-black (f=2), level 65 fully bright (f=31).
        assert_eq!(fog.factor(1, 0), 2);
        assert_eq!(fog.factor(65, 256), 31);
    }

    #[test]
    #[ignore = "requires local game fixtures"]
    fn unknown_map_loads_no_shadow_data() {
        let gp = fixture_game_path().expect("local game fixtures are required for this test");
        assert!(
            dispel_core::map::render::load_fog_if_dark(&gp, "not_a_map").is_none(),
            "maps missing from AllMap.ini get no shadow pass"
        );
    }

    #[test]
    #[ignore = "requires local game fixtures"]
    fn map_render_source_exposes_loaded_shadow_data() {
        let gp = fixture_game_path().expect("local game fixtures are required for this test");

        let mut state = MapEditorState::default();
        assert!(
            state.shadow_data().is_none(),
            "no shadow data before a Dark map is loaded"
        );

        let fog = dispel_core::map::render::FogData::load(&gp).expect("fixture fogdata.dat loads");
        state.data.shadow_fog = Some(std::sync::Arc::new(fog));
        assert!(
            state.shadow_data().is_some(),
            "MapRenderSource::shadow_data surfaces loaded tables to the canvas"
        );
    }

    // ── CLI ↔ GUI placement parity ─────────────────────────────────────────

    /// The GUI draws entities in absolute canvas space; the CLI crops to the
    /// occluded viewport. Both must agree: cli_pos = gui_world_pos − origin.
    #[test]
    fn gui_tile_world_center_matches_core_transform() {
        use crate::components::map_render::{TILE_H, TILE_W, tile_world_center};

        let model = dispel_core::map::model::MapModel {
            tiled_map_width: 249,
            tiled_map_height: 249,
            ..Default::default()
        };
        let diagonal = model.tiled_map_width + model.tiled_map_height;
        for (x, y) in [(0i32, 0i32), (10, 7), (67, 35), (140, 93), (248, 248)] {
            let (wx, wy) = tile_world_center(x, y, diagonal);
            let (px, py) =
                dispel_core::map::types::convert_map_coords_to_image_coords(x, y, diagonal);
            assert_eq!(wx, px as f32 + TILE_W * 0.5);
            assert_eq!(wy, py as f32 + TILE_H * 0.5);

            // The CLI's viewport-space anchor is the same point minus the
            // non-occluded origin.
            let cli_cx = px - model.map_non_occluded_start_x
                + dispel_core::map::tileset::TILE_WIDTH as i32 / 2;
            let cli_cy = py - model.map_non_occluded_start_y
                + dispel_core::map::tileset::TILE_HEIGHT as i32 / 2;
            assert_eq!(
                wx as i32 - model.map_non_occluded_start_x,
                cli_cx,
                "GUI/CLI x placement diverged at ({x},{y})"
            );
            assert_eq!(
                wy as i32 - model.map_non_occluded_start_y,
                cli_cy,
                "GUI/CLI y placement diverged at ({x},{y})"
            );
        }
    }
}
