//! Field-change integration tests for editor types not covered elsewhere.
//!
//! Coverage gap identified in the staging-branch review: 23 of 37 editor
//! types had zero `handle()` calls with `FieldChanged` in any test before
//! this file was created.  This file brings coverage to the majority of
//! remaining editors, following the pattern established in
//! `recording_tests.rs` (inject state → dispatch FieldChanged → assert
//! mutation).

use crate::app::App;
use crate::workspace::Workspace;

// ============================================================================
// Macro-generated editors  (define_standard_editor! → StandardEditor<T>)
// ============================================================================

mod standard_editors {
    use super::*;

    // ── MonsterEditor (record: Monster) ────────────────────────────────────

    #[test]
    fn monster_editor_field_change_updates_catalog() {
        use dispel_core::Monster;

        let mut app = App::test_new(Workspace::new());
        let record = Monster {
            name: "OldMonster".to_string(),
            ..Default::default()
        };
        app.state.editors.monster_editor.catalog = Some(vec![record]);
        app.state.editors.monster_editor.refresh();
        app.state.editors.monster_editor.select(0);

        let _task = crate::editors::monster::handle(
            crate::editors::monster::MonsterEditorMessage::FieldChanged(
                0,
                "name".to_string(),
                "NewMonster".to_string(),
            ),
            &mut app,
        );

        assert_eq!(
            app.state.editors.monster_editor.filtered[0].1.name, "NewMonster",
            "Monster name updated via FieldChanged"
        );
    }

    #[test]
    fn monster_editor_field_change_oob_is_noop() {
        use dispel_core::Monster;

        let mut app = App::test_new(Workspace::new());
        app.state.editors.monster_editor.catalog = Some(vec![Monster::default()]);
        app.state.editors.monster_editor.refresh();
        app.state.editors.monster_editor.select(0);

        let _task = crate::editors::monster::handle(
            crate::editors::monster::MonsterEditorMessage::FieldChanged(
                999,
                "name".to_string(),
                "Changed".to_string(),
            ),
            &mut app,
        );

        assert_eq!(
            app.state.editors.monster_editor.filtered[0].1.name, "",
            "OOB FieldChanged is a no-op"
        );
    }

    // ── MonsterIniEditor (record: MonsterIni) ──────────────────────────────

    #[test]
    fn monster_ini_editor_field_change_updates_catalog() {
        use dispel_core::MonsterIni;

        let mut app = App::test_new(Workspace::new());
        let record = MonsterIni {
            name: Some("OldIni".to_string()),
            ..Default::default()
        };
        app.state.editors.monster_ini_editor.state.catalog = Some(vec![record]);
        app.state.editors.monster_ini_editor.state.refresh();
        app.state.editors.monster_ini_editor.state.select(0);

        let _task = crate::editors::monster_ini::handle(
            crate::editors::monster_ini::MonsterIniEditorMessage::FieldChanged(
                0,
                "name".to_string(),
                "NewIni".to_string(),
            ),
            &mut app,
        );

        assert_eq!(
            app.state.editors.monster_ini_editor.state.filtered[0]
                .1
                .name,
            Some("NewIni".to_string()),
            "MonsterIni name updated"
        );
    }

    // ── MagicEditor (record: MagicSpell) ────────────────────────────────────

    #[test]
    fn magic_editor_field_change_updates_catalog() {
        use dispel_core::MagicSpell;

        let mut app = App::test_new(Workspace::new());
        let record = MagicSpell {
            mana_cost: 10,
            ..Default::default()
        };
        app.state.editors.magic_editor.state.catalog = Some(vec![record]);
        app.state.editors.magic_editor.state.refresh();
        app.state.editors.magic_editor.state.select(0);

        let _task = crate::editors::magic::handle(
            crate::editors::magic::MagicEditorMessage::FieldChanged(
                0,
                "mana_cost".to_string(),
                "99".to_string(),
            ),
            &mut app,
        );

        assert_eq!(
            app.state.editors.magic_editor.state.filtered[0].1.mana_cost, 99,
            "MagicSpell mana_cost updated"
        );
    }

    // ── QuestScrEditor (record: Quest) ──────────────────────────────────────

    #[test]
    fn quest_scr_editor_field_change_updates_catalog() {
        use dispel_core::Quest;

        let mut app = App::test_new(Workspace::new());
        let record = Quest {
            title: "Old Quest".to_string(),
            ..Default::default()
        };
        app.state.editors.quest_scr_editor.state.catalog = Some(vec![record]);
        app.state.editors.quest_scr_editor.state.refresh();
        app.state.editors.quest_scr_editor.state.select(0);

        let _task = crate::editors::quest_scr::handle(
            crate::editors::quest_scr::QuestScrEditorMessage::FieldChanged(
                0,
                "title".to_string(),
                "New Quest".to_string(),
            ),
            &mut app,
        );

        assert_eq!(
            app.state.editors.quest_scr_editor.state.filtered[0].1.title, "New Quest",
            "Quest title updated"
        );
    }

    #[test]
    fn quest_scr_editor_description_plain_string() {
        // Regression: QuestScr changed from Option<String> to String
        // so TextArea can bind directly.
        use dispel_core::Quest;

        let mut app = App::test_new(Workspace::new());
        let record = Quest {
            description: "".to_string(),
            ..Default::default()
        };
        app.state.editors.quest_scr_editor.state.catalog = Some(vec![record]);
        app.state.editors.quest_scr_editor.state.refresh();
        app.state.editors.quest_scr_editor.state.select(0);

        let _task = crate::editors::quest_scr::handle(
            crate::editors::quest_scr::QuestScrEditorMessage::FieldChanged(
                0,
                "description".to_string(),
                "Long description".to_string(),
            ),
            &mut app,
        );

        assert_eq!(
            app.state.editors.quest_scr_editor.state.filtered[0]
                .1
                .description,
            "Long description",
            "Description (plain String) updated"
        );
    }

    // ── HealItemEditor (record: HealItem) ───────────────────────────────────

    #[test]
    fn heal_item_editor_field_change_updates_catalog() {
        use dispel_core::HealItem;

        let mut app = App::test_new(Workspace::new());
        let record = HealItem {
            name: "OldHeal".to_string(),
            ..Default::default()
        };
        app.state.editors.heal_item_editor.catalog = Some(vec![record]);
        app.state.editors.heal_item_editor.refresh();
        app.state.editors.heal_item_editor.select(0);

        let _task = crate::editors::heal_item::handle(
            crate::editors::heal_item::HealItemEditorMessage::FieldChanged(
                0,
                "name".to_string(),
                "NewHeal".to_string(),
            ),
            &mut app,
        );

        assert_eq!(
            app.state.editors.heal_item_editor.filtered[0].1.name, "NewHeal",
            "HealItem name updated"
        );
    }

    // ── MiscItemEditor (record: MiscItem) ───────────────────────────────────

    #[test]
    fn misc_item_editor_field_change_updates_catalog() {
        use dispel_core::MiscItem;

        let mut app = App::test_new(Workspace::new());
        let record = MiscItem {
            name: "OldMisc".to_string(),
            ..Default::default()
        };
        app.state.editors.misc_item_editor.catalog = Some(vec![record]);
        app.state.editors.misc_item_editor.refresh();
        app.state.editors.misc_item_editor.select(0);

        let _task = crate::editors::misc_item::handle(
            crate::editors::misc_item::MiscItemEditorMessage::FieldChanged(
                0,
                "name".to_string(),
                "NewMisc".to_string(),
            ),
            &mut app,
        );

        assert_eq!(
            app.state.editors.misc_item_editor.filtered[0].1.name, "NewMisc",
            "MiscItem name updated"
        );
    }

    // ── EventItemEditor (record: EventItem) ─────────────────────────────────

    #[test]
    fn event_item_editor_field_change_updates_catalog() {
        use dispel_core::EventItem;

        let mut app = App::test_new(Workspace::new());
        let record = EventItem {
            name: "OldEvent".to_string(),
            ..Default::default()
        };
        app.state.editors.event_item_editor.catalog = Some(vec![record]);
        app.state.editors.event_item_editor.refresh();
        app.state.editors.event_item_editor.select(0);

        let _task = crate::editors::event_item::handle(
            crate::editors::event_item::EventItemEditorMessage::FieldChanged(
                0,
                "name".to_string(),
                "NewEvent".to_string(),
            ),
            &mut app,
        );

        assert_eq!(
            app.state.editors.event_item_editor.filtered[0].1.name, "NewEvent",
            "EventItem name updated"
        );
    }

    // ── EditItemEditor (record: EditItem) ────────────────────────────────────

    #[test]
    fn edit_item_editor_field_change_updates_catalog() {
        use dispel_core::EditItem;

        let mut app = App::test_new(Workspace::new());
        let record = EditItem {
            name: "OldEdit".to_string(),
            ..Default::default()
        };
        app.state.editors.edit_item_editor.catalog = Some(vec![record]);
        app.state.editors.edit_item_editor.refresh();
        app.state.editors.edit_item_editor.select(0);

        let _task = crate::editors::edit_item::handle(
            crate::editors::edit_item::EditItemEditorMessage::FieldChanged(
                0,
                "name".to_string(),
                "NewEdit".to_string(),
            ),
            &mut app,
        );

        assert_eq!(
            app.state.editors.edit_item_editor.filtered[0].1.name, "NewEdit",
            "EditItem name updated"
        );
    }

    // ── EventIniEditor (record: Event) ──────────────────────────────────────

    #[test]
    fn event_ini_editor_field_change_updates_catalog() {
        use dispel_core::Event;

        let mut app = App::test_new(Workspace::new());
        let record = Event {
            event_id: 1,
            ..Default::default()
        };
        app.state.editors.event_ini_editor.state.catalog = Some(vec![record]);
        app.state.editors.event_ini_editor.state.refresh();
        app.state.editors.event_ini_editor.state.select(0);

        let _task = crate::editors::event_ini::handle(
            crate::editors::event_ini::EventIniEditorMessage::FieldChanged(
                0,
                "event_id".to_string(),
                "42".to_string(),
            ),
            &mut app,
        );

        assert_eq!(
            app.state.editors.event_ini_editor.state.filtered[0]
                .1
                .event_id,
            42,
            "Event event_id updated"
        );
    }

    // ── ExtraIniEditor (record: Extra) ──────────────────────────────────────

    #[test]
    fn extra_ini_editor_field_change_updates_catalog() {
        use dispel_core::Extra;

        let mut app = App::test_new(Workspace::new());
        let record = Extra {
            id: 1,
            ..Default::default()
        };
        app.state.editors.extra_ini_editor.state.catalog = Some(vec![record]);
        app.state.editors.extra_ini_editor.state.refresh();
        app.state.editors.extra_ini_editor.state.select(0);

        let _task = crate::editors::extra_ini::handle(
            crate::editors::extra_ini::ExtraIniEditorMessage::FieldChanged(
                0,
                "id".to_string(),
                "99".to_string(),
            ),
            &mut app,
        );

        assert_eq!(
            app.state.editors.extra_ini_editor.state.filtered[0].1.id, 99,
            "Extra id updated"
        );
    }

    // ── MapIniEditor (record: MapIni) ───────────────────────────────────────

    #[test]
    fn map_ini_editor_field_change_updates_catalog() {
        use dispel_core::MapIni;

        let mut app = App::test_new(Workspace::new());
        let record = MapIni {
            id: 1,
            ..Default::default()
        };
        app.state.editors.map_ini_editor.state.catalog = Some(vec![record]);
        app.state.editors.map_ini_editor.state.refresh();
        app.state.editors.map_ini_editor.state.select(0);

        let _task = crate::editors::map_ini::handle(
            crate::editors::map_ini::MapIniEditorMessage::FieldChanged(
                0,
                "id".to_string(),
                "42".to_string(),
            ),
            &mut app,
        );

        assert_eq!(
            app.state.editors.map_ini_editor.state.filtered[0].1.id, 42,
            "MapIni id updated"
        );
    }

    // ── MessageScrEditor (record: Message) ──────────────────────────────────

    #[test]
    fn message_scr_editor_field_change_updates_catalog() {
        use dispel_core::Message;

        let mut app = App::test_new(Workspace::new());
        let record = Message {
            line1: Some("old text".to_string()),
            ..Default::default()
        };
        app.state.editors.message_scr_editor.state.catalog = Some(vec![record]);
        app.state.editors.message_scr_editor.state.refresh();
        app.state.editors.message_scr_editor.state.select(0);

        let _task = crate::editors::message_scr::handle(
            crate::editors::message_scr::MessageScrEditorMessage::FieldChanged(
                0,
                "line1".to_string(),
                "new text".to_string(),
            ),
            &mut app,
        );

        assert_eq!(
            app.state.editors.message_scr_editor.state.filtered[0]
                .1
                .line1,
            Some("new text".to_string()),
            "Message line1 updated"
        );
    }

    // ── PartyRefEditor (record: PartyRef) ────────────────────────────────────

    #[test]
    fn party_ref_editor_field_change_updates_catalog() {
        use dispel_core::PartyRef;

        let mut app = App::test_new(Workspace::new());
        let record = PartyRef {
            npc_id: 1,
            ..Default::default()
        };
        app.state.editors.party_ref_editor.catalog = Some(vec![record]);
        app.state.editors.party_ref_editor.refresh();
        app.state.editors.party_ref_editor.select(0);

        let _task = crate::editors::party_ref::handle(
            crate::editors::party_ref::PartyRefEditorMessage::FieldChanged(
                0,
                "npc_id".to_string(),
                "42".to_string(),
            ),
            &mut app,
        );

        assert_eq!(
            app.state.editors.party_ref_editor.filtered[0].1.npc_id, 42,
            "PartyRef npc_id updated"
        );
    }

    // ── PartyIniEditor (record: PartyIniNpc) ────────────────────────────────

    #[test]
    fn party_ini_editor_field_change_updates_catalog() {
        use dispel_core::PartyIniNpc;

        let mut app = App::test_new(Workspace::new());
        let record = PartyIniNpc {
            name: "OldName".to_string(),
            ..Default::default()
        };
        app.state.editors.party_ini_editor.state.catalog = Some(vec![record]);
        app.state.editors.party_ini_editor.state.refresh();
        app.state.editors.party_ini_editor.state.select(0);

        let _task = crate::editors::party_ini::handle(
            crate::editors::party_ini::PartyIniEditorMessage::FieldChanged(
                0,
                "name".to_string(),
                "NewName".to_string(),
            ),
            &mut app,
        );

        assert_eq!(
            app.state.editors.party_ini_editor.state.filtered[0].1.name, "NewName",
            "PartyIniNpc name updated"
        );
    }

    // ── AllMapIniEditor (record: Map) ───────────────────────────────────────

    #[test]
    fn all_map_ini_editor_field_change_updates_catalog() {
        use dispel_core::Map;

        let mut app = App::test_new(Workspace::new());
        let record = Map {
            map_name: "Old Map".to_string(),
            ..Default::default()
        };
        app.state.editors.all_map_ini_editor.state.catalog = Some(vec![record]);
        app.state.editors.all_map_ini_editor.state.refresh();
        app.state.editors.all_map_ini_editor.state.select(0);

        let _task = crate::editors::all_map_ini::handle(
            crate::editors::all_map_ini::AllMapIniEditorMessage::FieldChanged(
                0,
                "map_name".to_string(),
                "New Map".to_string(),
            ),
            &mut app,
        );

        assert_eq!(
            app.state.editors.all_map_ini_editor.state.filtered[0]
                .1
                .map_name,
            "New Map",
            "AllMapIni map_name updated"
        );
    }

    // ── NpcIniEditor (record: NpcIni) ───────────────────────────────────────

    #[test]
    fn npc_ini_editor_field_change_updates_catalog() {
        use dispel_core::NpcIni;

        let mut app = App::test_new(Workspace::new());
        let record = NpcIni {
            id: 1,
            ..Default::default()
        };
        app.state.editors.npc_ini_editor.state.catalog = Some(vec![record]);
        app.state.editors.npc_ini_editor.state.refresh();
        app.state.editors.npc_ini_editor.state.select(0);

        let _task = crate::editors::npc_ini::handle(
            crate::editors::npc_ini::NpcIniEditorMessage::FieldChanged(
                0,
                "id".to_string(),
                "42".to_string(),
            ),
            &mut app,
        );

        assert_eq!(
            app.state.editors.npc_ini_editor.state.filtered[0].1.id, 42,
            "NpcIni id updated"
        );
    }

    // ── ChDataEditor (record: ChData) ───────────────────────────────────────

    #[test]
    fn chdata_editor_field_change_updates_catalog() {
        use dispel_core::ChData;

        let mut app = App::test_new(Workspace::new());
        let record = ChData {
            warrior_strength: 10,
            ..Default::default()
        };
        app.state.editors.chdata_editor.state.catalog = Some(vec![record]);
        app.state.editors.chdata_editor.state.refresh();
        app.state.editors.chdata_editor.state.select(0);

        let _task = crate::editors::chdata::handle(
            crate::editors::chdata::ChDataEditorMessage::FieldChanged(
                0,
                "warrior_strength".to_string(),
                "99".to_string(),
            ),
            &mut app,
        );

        assert_eq!(
            app.state.editors.chdata_editor.state.filtered[0]
                .1
                .warrior_strength,
            99,
            "ChData warrior_strength updated"
        );
    }

    // ── DrawItemEditor (record: DrawItem) ───────────────────────────────────

    #[test]
    fn draw_item_editor_field_change_updates_catalog() {
        use dispel_core::DrawItem;

        let mut app = App::test_new(Workspace::new());
        let record = DrawItem {
            map_id: 1,
            ..Default::default()
        };
        app.state.editors.draw_item_editor.state.catalog = Some(vec![record]);
        app.state.editors.draw_item_editor.state.refresh();
        app.state.editors.draw_item_editor.state.select(0);

        let _task = crate::editors::draw_item::handle(
            crate::editors::draw_item::DrawItemEditorMessage::FieldChanged(
                0,
                "map_id".to_string(),
                "42".to_string(),
            ),
            &mut app,
        );

        assert_eq!(
            app.state.editors.draw_item_editor.state.filtered[0]
                .1
                .map_id,
            42,
            "DrawItem map_id updated"
        );
    }

    #[test]
    fn draw_item_editor_field_change_oob_is_noop() {
        use dispel_core::DrawItem;

        let mut app = App::test_new(Workspace::new());
        let record = DrawItem {
            map_id: 1,
            ..Default::default()
        };
        app.state.editors.draw_item_editor.state.catalog = Some(vec![record]);
        app.state.editors.draw_item_editor.state.refresh();
        app.state.editors.draw_item_editor.state.select(0);

        let _task = crate::editors::draw_item::handle(
            crate::editors::draw_item::DrawItemEditorMessage::FieldChanged(
                999,
                "map_id".to_string(),
                "42".to_string(),
            ),
            &mut app,
        );

        assert_eq!(
            app.state.editors.draw_item_editor.state.filtered[0]
                .1
                .map_id,
            1,
            "OOB DrawItem FieldChanged is a no-op"
        );
    }

    // ── EventNpcRefEditor (record: EventNpcRef) ─────────────────────────────

    #[test]
    fn event_npc_ref_editor_field_change_updates_catalog() {
        use dispel_core::EventNpcRef;

        let mut app = App::test_new(Workspace::new());
        let record = EventNpcRef {
            name: "OldName".to_string(),
            ..Default::default()
        };
        app.state.editors.event_npc_ref_editor.state.catalog = Some(vec![record]);
        app.state.editors.event_npc_ref_editor.state.refresh();
        app.state.editors.event_npc_ref_editor.state.select(0);

        let _task = crate::editors::event_npc_ref::handle(
            crate::editors::event_npc_ref::EventNpcRefEditorMessage::FieldChanged(
                0,
                "name".to_string(),
                "NewName".to_string(),
            ),
            &mut app,
        );

        assert_eq!(
            app.state.editors.event_npc_ref_editor.state.filtered[0]
                .1
                .name,
            "NewName",
            "EventNpcRef name updated"
        );
    }

    #[test]
    fn event_npc_ref_editor_field_change_oob_is_noop() {
        use dispel_core::EventNpcRef;

        let mut app = App::test_new(Workspace::new());
        let record = EventNpcRef {
            name: "OldName".to_string(),
            ..Default::default()
        };
        app.state.editors.event_npc_ref_editor.state.catalog = Some(vec![record]);
        app.state.editors.event_npc_ref_editor.state.refresh();
        app.state.editors.event_npc_ref_editor.state.select(0);

        let _task = crate::editors::event_npc_ref::handle(
            crate::editors::event_npc_ref::EventNpcRefEditorMessage::FieldChanged(
                999,
                "name".to_string(),
                "NewName".to_string(),
            ),
            &mut app,
        );

        assert_eq!(
            app.state.editors.event_npc_ref_editor.state.filtered[0]
                .1
                .name,
            "OldName",
            "OOB EventNpcRef FieldChanged is a no-op"
        );
    }
}

// ============================================================================
// Custom / non-standard editors
// ============================================================================

mod custom_editors {
    use super::*;

    // ── StoreEditor (custom state, not StandardEditor) ──────────────────────

    #[test]
    fn store_editor_field_change_updates_catalog() {
        use dispel_core::Store;

        let mut app = App::test_new(Workspace::new());
        app.state.editors.store_editor.catalog = Some(vec![Store::default()]);
        app.state.editors.store_editor.refresh_stores();
        app.state.editors.store_editor.select_store(0);

        let _task = crate::editors::store::handle(
            crate::editors::store::StoreEditorMessage::FieldChanged(
                0,
                "store_name".to_string(),
                "New Shop".to_string(),
            ),
            &mut app,
        );

        assert_eq!(
            app.state.editors.store_editor.filtered_stores[0]
                .1
                .store_name,
            "New Shop",
            "Store store_name updated"
        );
    }
}

// ============================================================================
// Unsaved-change tracking
// ============================================================================

#[cfg(test)]
mod modified_flag_routing {
    use super::*;
    use crate::workspace::EditorType;

    fn app_with_tab(editor_type: EditorType) -> App {
        let mut app = App::test_new(Workspace::new());
        app.state.workspace.open("test.db".into(), None);
        app.state.workspace.tabs[0].editor_type = editor_type;
        app
    }

    #[test]
    fn field_change_marks_and_saved_clears_modified_flag() {
        use dispel_core::Monster;

        let mut app = app_with_tab(EditorType::MonsterEditor);
        app.state.editors.monster_editor.catalog = Some(vec![Monster::default()]);
        app.state.editors.monster_editor.refresh();
        app.state.editors.monster_editor.select(0);

        assert!(!app.state.workspace.active().unwrap().modified);
        let _ = crate::editors::monster::handle(
            crate::editors::monster::MonsterEditorMessage::FieldChanged(
                0,
                "name".to_string(),
                "New".to_string(),
            ),
            &mut app,
        );
        assert!(
            app.state.workspace.active().unwrap().modified,
            "FieldChanged marks the active tab modified"
        );

        let saved_tab = app.state.workspace.active().unwrap().id;
        let _ = crate::editors::monster::handle(
            crate::editors::monster::MonsterEditorMessage::Saved(saved_tab, Ok(())),
            &mut app,
        );
        assert!(
            !app.state.workspace.active().unwrap().modified,
            "successful save clears the active tab's modified flag"
        );
    }

    #[test]
    fn tabbed_field_change_marks_and_saved_clears_modified_flag() {
        let mut app = app_with_tab(EditorType::MonsterRefEditor);
        let tab_id = app.state.workspace.active().unwrap().id;
        app.state
            .editors
            .monster_ref_editor
            .editors
            .insert(tab_id, Default::default());
        app.state
            .editors
            .monster_ref_editor
            .spreadsheets
            .insert(tab_id, Default::default());

        assert!(!app.state.workspace.active().unwrap().modified);
        let _ = crate::editors::monster_ref::handle(
            crate::editors::monster_ref::MonsterRefEditorMessage::FieldChanged(
                0,
                "name".to_string(),
                "New".to_string(),
            ),
            &mut app,
        );
        assert!(
            app.state.workspace.active().unwrap().modified,
            "tabbed FieldChanged marks the active tab modified"
        );

        let saved_tab = app.state.workspace.active().unwrap().id;
        let _ = crate::editors::monster_ref::handle(
            crate::editors::monster_ref::MonsterRefEditorMessage::Saved(saved_tab, Ok(())),
            &mut app,
        );
        assert!(
            !app.state.workspace.active().unwrap().modified,
            "tabbed successful save clears the modified flag"
        );
    }

    #[test]
    fn test_saved_clears_only_the_saved_tab_after_tab_switch() {
        use dispel_core::Monster;

        let mut app = app_with_tab(EditorType::MonsterEditor);
        let saved_tab = app.state.workspace.tabs[0].id;
        let other_tab = app.state.workspace.open(
            "other.db".into(),
            Some(std::path::PathBuf::from("other.db")),
        );
        app.state.workspace.tabs[other_tab].editor_type = EditorType::MonsterEditor;
        app.state.editors.monster_editor.catalog = Some(vec![Monster::default()]);
        app.state.editors.monster_editor.refresh();

        app.state.workspace.tabs[0].modified = true;
        app.state.workspace.tabs[other_tab].modified = true;
        assert_eq!(
            app.state.workspace.active().unwrap().id,
            app.state.workspace.tabs[other_tab].id,
            "the other tab is active when the save result arrives"
        );

        let _ = crate::editors::monster::handle(
            crate::editors::monster::MonsterEditorMessage::Saved(saved_tab, Ok(())),
            &mut app,
        );

        assert!(
            !app.state.workspace.tabs[0].modified,
            "the tab that was saved must be cleared"
        );
        assert!(
            app.state.workspace.tabs[other_tab].modified,
            "switching tabs must not redirect the cleared flag"
        );
    }

    #[test]
    fn test_tabbed_saved_clears_only_the_saved_tab_after_tab_switch() {
        let mut app = app_with_tab(EditorType::MonsterRefEditor);
        let saved_tab = app.state.workspace.tabs[0].id;
        let other_tab = app.state.workspace.open(
            "other.ref".into(),
            Some(std::path::PathBuf::from("other.ref")),
        );
        app.state.workspace.tabs[other_tab].editor_type = EditorType::MonsterRefEditor;
        for id in [saved_tab, app.state.workspace.tabs[other_tab].id] {
            app.state
                .editors
                .monster_ref_editor
                .editors
                .insert(id, Default::default());
            app.state
                .editors
                .monster_ref_editor
                .spreadsheets
                .insert(id, Default::default());
        }

        app.state.workspace.tabs[0].modified = true;
        app.state.workspace.tabs[other_tab].modified = true;

        let _ = crate::editors::monster_ref::handle(
            crate::editors::monster_ref::MonsterRefEditorMessage::Saved(saved_tab, Ok(())),
            &mut app,
        );

        assert!(!app.state.workspace.tabs[0].modified);
        assert!(
            app.state.workspace.tabs[other_tab].modified,
            "an unrelated dirty tab must stay dirty"
        );
    }

    #[test]
    fn test_invalid_field_change_leaves_tab_clean() {
        use dispel_core::HealItem;

        let mut app = app_with_tab(EditorType::HealItemEditor);
        app.state.editors.heal_item_editor.catalog = Some(vec![HealItem::default()]);
        app.state.editors.heal_item_editor.refresh();
        app.state.editors.heal_item_editor.select(0);

        let _ = crate::editors::heal_item::handle(
            crate::editors::heal_item::HealItemEditorMessage::FieldChanged(
                0,
                "base_price".to_string(),
                "not-a-number".to_string(),
            ),
            &mut app,
        );

        assert!(
            !app.state.workspace.active().unwrap().modified,
            "a rejected field value must not mark the tab dirty"
        );
        assert!(
            app.state
                .editors
                .heal_item_editor
                .status_msg
                .contains("Invalid"),
            "the validation error must be reported"
        );
    }

    #[test]
    fn test_successful_catalog_reload_clears_modified_flag() {
        use dispel_core::Monster;

        let mut app = app_with_tab(EditorType::MonsterEditor);
        app.state.workspace.tabs[0].modified = true;

        let _ = crate::editors::monster::handle(
            crate::editors::monster::MonsterEditorMessage::CatalogLoaded(Ok(vec![
                Monster::default(),
            ])),
            &mut app,
        );

        assert!(
            !app.state.workspace.active().unwrap().modified,
            "a successful reload starts from clean data"
        );
    }

    #[test]
    fn test_tabbed_catalog_reload_clears_modified_flag() {
        let mut app = app_with_tab(EditorType::MonsterRefEditor);
        let tab_id = app.state.workspace.tabs[0].id;
        app.state
            .editors
            .monster_ref_editor
            .editors
            .insert(tab_id, Default::default());
        app.state
            .editors
            .monster_ref_editor
            .spreadsheets
            .insert(tab_id, Default::default());
        app.state.workspace.tabs[0].modified = true;

        let _ = crate::editors::monster_ref::handle(
            crate::editors::monster_ref::MonsterRefEditorMessage::CatalogLoaded(tab_id, Ok(vec![])),
            &mut app,
        );

        assert!(
            !app.state.workspace.tabs[0].modified,
            "a successful tabbed reload starts from clean data"
        );
    }
}

// ============================================================================
// Renamed field labels and stored-key aliases
// ============================================================================

mod renamed_field_labels {
    use crate::components::editable::{EditableRecordGenerated, FieldKind};

    #[test]
    fn test_dialogue_next_page_id_label_accepts_old_key() {
        let descriptor = DialogueParagraph::__editable_fields()
            .iter()
            .find(|field| field.name == "next_page_id")
            .expect("the next page id must be exposed in the inspector");
        assert_eq!(descriptor.label, "Next Page ID:");

        let mut value = serde_json::to_value(DialogueParagraph::default()).unwrap();
        let object = value.as_object_mut().unwrap();
        assert!(object.remove("next_page_id").is_some());
        object.insert("param1".to_string(), serde_json::json!(17));
        let restored: DialogueParagraph = serde_json::from_value(value).unwrap();
        assert_eq!(
            serde_json::to_value(&restored)
                .unwrap()
                .get("next_page_id")
                .and_then(|v| v.as_i64()),
            Some(17)
        );
    }

    #[test]
    fn test_dialogue_fallback_label_accepts_old_key() {
        let descriptor = DialogueScript::__editable_fields()
            .iter()
            .find(|field| field.name == "fallback_dialog_id")
            .expect("the fallback node must be exposed in the inspector");
        assert_eq!(descriptor.label, "Fallback Node (gate fails):");

        let mut value = serde_json::to_value(DialogueScript::default()).unwrap();
        let object = value.as_object_mut().unwrap();
        assert!(object.remove("fallback_dialog_id").is_some());
        object.insert("next_dialog_to_check".to_string(), serde_json::json!(42));
        let restored: DialogueScript = serde_json::from_value(value).unwrap();
        assert_eq!(
            serde_json::to_value(&restored)
                .unwrap()
                .get("fallback_dialog_id")
                .and_then(|v| v.as_i64()),
            Some(42)
        );
    }

    #[test]
    fn test_magic_type_options_mark_elemental_schools_without_proficiency() {
        let descriptor = MagicSpell::__editable_fields()
            .iter()
            .find(|field| field.name == "magic_type")
            .expect("magic type must be exposed in the inspector");
        let FieldKind::Enum { variants } = &descriptor.kind else {
            panic!("magic type must be an enum");
        };
        for school in ["Fire", "Water", "Earth", "Air"] {
            let label = format!("{school} (no proficiency)");
            assert!(variants.contains(&label.as_str()), "missing option {label}");
        }
        for school in ["Magic", "HolyMagic", "DarkMagic"] {
            assert!(variants.contains(&school), "missing option {school}");
        }
    }

    use dispel_core::{
        DialogueParagraph, DialogueScript, EditItem, EditItemEffect, ExtraRef, Extractor, HealItem,
        MagicSpell, Monster, MonsterIni, WeaponItem,
    };

    #[test]
    fn test_monster_ini_sound_fields_have_sfx_labels() {
        let descriptors = MonsterIni::__editable_fields();
        for (name, label) in [
            ("attack", "Approach SFX:"),
            ("hit", "Attack SFX:"),
            ("death", "Death SFX:"),
            ("walking", "Post-strike SFX:"),
            ("casting_magic", "Magic SFX:"),
        ] {
            let descriptor = descriptors
                .iter()
                .find(|field| field.name == name)
                .expect("field must be exposed in the inspector");
            assert_eq!(descriptor.label, label, "label for {name}");
        }
    }

    #[test]
    fn test_heal_item_paralysis_label_accepts_old_key() {
        let descriptor = HealItem::__editable_fields()
            .iter()
            .find(|field| field.name == "cures_paralysis")
            .expect("the paralysis cure must be exposed in the inspector");
        assert_eq!(descriptor.label, "Cures Paralysis:");

        let mut value = serde_json::to_value(HealItem::default()).unwrap();
        let object = value.as_object_mut().unwrap();
        assert!(object.remove("cures_paralysis").is_some());
        object.insert(
            "cures_petrification".to_string(),
            serde_json::json!("Active"),
        );
        let restored: HealItem = serde_json::from_value(value).unwrap();
        assert!(
            serde_json::to_value(&restored)
                .unwrap()
                .get("cures_paralysis")
                .is_some(),
            "the stored key must still be accepted"
        );
    }

    #[test]
    fn test_edit_item_modification_cost_label_accepts_old_key() {
        let descriptor = EditItem::__editable_fields()
            .iter()
            .find(|field| field.name == "modification_cost")
            .expect("the modification cost must be exposed in the inspector");
        assert_eq!(descriptor.label, "Modification Cost:");

        let mut value = serde_json::to_value(EditItem::default()).unwrap();
        let object = value.as_object_mut().unwrap();
        assert!(object.remove("modification_cost").is_some());
        object.insert("modification_resistance".to_string(), serde_json::json!(12));
        let restored: EditItem = serde_json::from_value(value).unwrap();
        assert_eq!(
            serde_json::to_value(&restored)
                .unwrap()
                .get("modification_cost")
                .and_then(|v| v.as_i64()),
            Some(12)
        );
    }

    #[test]
    fn test_edit_item_effect_health_leech_uses_new_name() {
        let descriptor = EditItem::__editable_fields()
            .iter()
            .find(|field| field.name == "additional_effect")
            .expect("the effect field must be exposed in the inspector");
        match &descriptor.kind {
            FieldKind::Enum { variants } => {
                assert!(
                    variants.contains(&"HealthLeech"),
                    "GUI option: {variants:?}"
                );
            }
            _ => panic!("the effect field must be an enum"),
        }

        let wire = EditItemEffect::from_i16(2).unwrap();
        assert_eq!(serde_json::to_string(&wire).unwrap(), "\"HealthLeech\"");
        let legacy: EditItemEffect = serde_json::from_str("\"ManaDrain\"").unwrap();
        assert_eq!(legacy.value(), 2);
        assert_eq!(
            EditItemEffect::from_name("HealthLeech").map(|effect| effect.value()),
            Some(2)
        );
    }

    #[test]
    fn test_magic_requires_target_flag_accepts_old_names() {
        let descriptor = MagicSpell::__editable_fields()
            .iter()
            .find(|field| field.name == "requires_target")
            .expect("the targeting flag must be exposed in the inspector");
        assert_eq!(descriptor.label, "Requires Target:");

        let mut cursor = std::io::Cursor::new(vec![0u8; 88]);
        let spells = MagicSpell::parse(&mut cursor, 88).unwrap();
        let mut value = serde_json::to_value(&spells[0]).unwrap();
        let object = value.as_object_mut().unwrap();
        assert!(object.remove("requires_target").is_some());
        object.insert("enabled".to_string(), serde_json::json!("Disabled"));
        let restored: MagicSpell = serde_json::from_value(value).unwrap();
        let value = serde_json::to_value(&restored).unwrap();
        assert_eq!(
            value.get("requires_target").and_then(|v| v.as_str()),
            Some("NotRequired")
        );

        let mut cursor = std::io::Cursor::new(vec![1u8, 0, 0, 0]);
        cursor.get_mut().extend_from_slice(&[0u8; 84]);
        let spells = MagicSpell::parse(&mut cursor, 88).unwrap();
        let mut value = serde_json::to_value(&spells[0]).unwrap();
        let object = value.as_object_mut().unwrap();
        object.remove("requires_target");
        object.insert("enabled".to_string(), serde_json::json!("Enabled"));
        let restored: MagicSpell = serde_json::from_value(value).unwrap();
        let value = serde_json::to_value(&restored).unwrap();
        assert_eq!(
            value.get("requires_target").and_then(|v| v.as_str()),
            Some("Required")
        );
    }

    #[test]
    fn test_monster_attack_cooldown_label_accepts_old_key() {
        let descriptor = Monster::__editable_fields()
            .iter()
            .find(|field| field.name == "attack_cooldown_ticks")
            .expect("the cooldown must be exposed in the inspector");
        assert_eq!(descriptor.label, "Attack Cooldown Ticks:");

        let mut bytes = Vec::new();
        Monster::to_writer(
            &[Monster {
                name: "MistvaleWolf".into(),
                ..Default::default()
            }],
            &mut bytes,
        )
        .unwrap();
        let mut cursor = std::io::Cursor::new(&bytes);
        let records = Monster::parse(&mut cursor, bytes.len() as u64).unwrap();
        let mut value = serde_json::to_value(&records[0]).unwrap();
        let object = value.as_object_mut().unwrap();
        assert!(object.remove("attack_cooldown_ticks").is_some());
        object.insert("walk_speed".to_string(), serde_json::json!(9));
        let restored: Monster = serde_json::from_value(value).unwrap();
        assert_eq!(
            serde_json::to_value(&restored)
                .unwrap()
                .get("attack_cooldown_ticks")
                .and_then(|v| v.as_i64()),
            Some(9)
        );
    }

    #[test]
    fn test_magic_range_label_describes_target_power_cap() {
        let descriptor = MagicSpell::__editable_fields()
            .iter()
            .find(|field| field.name == "range")
            .expect("range stays an editable field");
        assert_eq!(descriptor.label, "Max Target Magic Power:");
    }

    #[test]
    fn test_magic_animation_cycles_is_an_integer_field() {
        let descriptor = MagicSpell::__editable_fields()
            .iter()
            .find(|field| field.name == "target_animation_cycles")
            .expect("the animation cycle count must be exposed in the inspector");
        assert_eq!(descriptor.label, "Target FX Cycles:");
        assert!(
            matches!(descriptor.kind, FieldKind::Integer),
            "the cycle count is a number, not a pick list"
        );

        let mut bytes = vec![0u8; 88];
        bytes[84..88].copy_from_slice(&7u32.to_le_bytes());
        let mut cursor = std::io::Cursor::new(&bytes);
        let spells = MagicSpell::parse(&mut cursor, bytes.len() as u64).unwrap();
        let mut value = serde_json::to_value(&spells[0]).unwrap();
        let object = value.as_object_mut().unwrap();
        assert!(object.remove("target_animation_cycles").is_some());
        object.insert("targeting_mode".to_string(), serde_json::json!(7));
        let restored: MagicSpell = serde_json::from_value(value).unwrap();
        assert_eq!(
            serde_json::to_value(&restored)
                .unwrap()
                .get("target_animation_cycles")
                .and_then(|v| v.as_u64()),
            Some(7)
        );
    }

    #[test]
    fn test_weapon_modification_budget_label_accepts_old_key() {
        let descriptor = WeaponItem::__editable_fields()
            .iter()
            .find(|field| field.name == "modification_budget")
            .expect("the workshop budget must be exposed in the inspector");
        assert_eq!(descriptor.label, "Modification Budget:");

        let mut bytes = Vec::new();
        WeaponItem::to_writer(
            &[WeaponItem {
                name: "Mistvale Blade".into(),
                ..Default::default()
            }],
            &mut bytes,
        )
        .unwrap();
        let mut cursor = std::io::Cursor::new(&bytes);
        let records = WeaponItem::parse(&mut cursor, bytes.len() as u64).unwrap();
        let mut value = serde_json::to_value(&records[0]).unwrap();
        let object = value.as_object_mut().unwrap();
        assert!(object.remove("modification_budget").is_some());
        object.insert("durability".to_string(), serde_json::json!(5));
        let restored: WeaponItem = serde_json::from_value(value).unwrap();
        assert_eq!(
            serde_json::to_value(&restored)
                .unwrap()
                .get("modification_budget")
                .and_then(|v| v.as_i64()),
            Some(5)
        );
    }

    #[test]
    fn test_extra_ref_reset_frame_label_accepts_old_key() {
        let fields = ExtraRef::__editable_fields();
        let descriptor = fields
            .iter()
            .find(|field| field.name == "reset_to_base_sprite_frame")
            .expect("the reset field must be exposed in the inspector");
        assert_eq!(descriptor.label, "Non-zero resets to the base frame:");

        let mut value = serde_json::to_value(ExtraRef::default()).unwrap();
        let object = value.as_object_mut().unwrap();
        assert!(object.remove("reset_to_base_sprite_frame").is_some());
        object.insert(
            "preserve_final_sprite_frame".to_string(),
            serde_json::json!(0),
        );
        let restored: ExtraRef = serde_json::from_value(value).unwrap();
        assert!(
            serde_json::to_value(&restored)
                .unwrap()
                .get("reset_to_base_sprite_frame")
                .is_some(),
            "the stored key must still be accepted"
        );
    }
}

// ============================================================================
// Structural edits must mark the tab dirty
// ============================================================================

mod structural_edit_tests {
    use super::*;

    #[test]
    fn store_product_edit_marks_tab_modified_and_save_clears_it() {
        use crate::editors::store::{EditableProduct, StoreEditorMessage, handle};
        use std::path::PathBuf;

        let mut app = App::test_new(Workspace::new());
        app.state.workspace.open(
            "MistvaleStore.DB".into(),
            Some(PathBuf::from("CharacterInGame/STORE.DB")),
        );
        app.state.editors.store_editor.edit_products = vec![EditableProduct {
            order: 0,
            product_type: 1,
            item_id: 0,
        }];
        assert!(!app.state.workspace.tabs[0].modified);

        let _ = handle(
            StoreEditorMessage::ProductFieldChanged(0, "item_id".into(), "42".into()),
            &mut app,
        );
        assert_eq!(app.state.editors.store_editor.edit_products[0].item_id, 42);
        assert!(
            app.state.workspace.tabs[0].modified,
            "editing a store product must mark the tab dirty"
        );

        let _ = handle(StoreEditorMessage::Saved(Ok(())), &mut app);
        assert!(
            !app.state.workspace.tabs[0].modified,
            "a successful save must clear the dirty flag"
        );
    }
}
