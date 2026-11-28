//! Tests verifying that all editor types record field changes via the mod packager.
//!
//! Coverage:
//! - `observe_field_change` behaves correctly (no-op vs recording task)
//! - Macro-generated editors (22) — tested via `weapon` representative
//! - Custom editors: `wave_ini`, `store`
//! - Tab-based editors (5) — tested via `npc_ref` representative
//!
//! `FieldChanged` handlers emit the recording effect as a `Task::done` message
//! instead of mutating session state directly, so the recording assertions
//! drain that task's messages and dispatch the resulting `RecordingObserved`
//! event before checking the pending map. Catalog assertions stay in place.
//! The `units == 0` checks on no-session / no-change cases are kept as-is.

use crate::app::App;

use crate::components::generic_editor::{GenericEditorState, MultiFileEditorState};
use crate::editors::mod_packager;
use crate::editors::mod_packager::ModPackagerMessage;
use crate::editors::mod_packager::recording::{ObservedAction, observe_field_change};
use crate::editors::npc_ref::{self, NpcRefEditorMessage};
use crate::editors::store::{self, StoreEditorMessage};
use crate::editors::wave_ini::{self, WaveIniEditorMessage};
use crate::editors::weapon::{self, WeaponEditorMessage};
use crate::state::RecordingKey;
use crate::tests::common::{app_with_recording, app_without_recording};
use crate::view::editor::SpreadsheetState;
use crate::workspace::{TabId, Workspace};
use dispel_core::modding::Value;
use dispel_core::{NPC, Store, WaveIni, WeaponItem};
use std::path::{Path, PathBuf};

/// Pull the `RecordingObserved` events out of a handler task.
///
/// A field edit under an active session is delivered as
/// `Task::done(Message::mod_packager(RecordingObserved(..)))`, so the effect is
/// carried by the task itself — it does not appear in `App` state until that
/// message is dispatched. Polling the stream directly keeps these tests from
/// needing a full iced runtime; every future behind `Task::done` is ready
/// immediately, so a no-op waker is enough to drain it.
#[cfg(feature = "iced_test")]
fn recording_events(task: iced::Task<crate::message::Message>) -> Vec<ObservedAction> {
    use iced::futures::task::noop_waker;
    use std::task::{Context, Poll};

    let Some(mut stream) = iced_test::runtime::task::into_stream(task) else {
        return Vec::new();
    };
    let waker = noop_waker();
    let mut context = Context::from_waker(&waker);
    let mut events = Vec::new();

    loop {
        match stream.as_mut().poll_next(&mut context) {
            Poll::Ready(Some(iced_test::runtime::Action::Output(msg))) => {
                if let crate::message::Message::Editor(
                    crate::message::EditorMessage::ModPackager(
                        ModPackagerMessage::RecordingObserved(event),
                    ),
                ) = msg
                {
                    events.push(event);
                }
            }
            Poll::Ready(Some(_)) => {}
            Poll::Ready(None) | Poll::Pending => break,
        }
    }
    events
}

/// Assert that a handler's task recorded exactly one edit and that the edit
/// landed in the active session's pending map with the expected address/values.
#[cfg(feature = "iced_test")]
fn assert_recorded_edit(
    app: &mut App,
    task: iced::Task<crate::message::Message>,
    file: &str,
    record_id: u32,
    field: &str,
    old: &str,
    new: &str,
) {
    let events = recording_events(task);
    assert_eq!(
        events.len(),
        1,
        "handler must emit exactly one recording observation"
    );
    for event in events {
        let _ = mod_packager::handle(ModPackagerMessage::RecordingObserved(event), app);
    }

    let session = app
        .state
        .recording
        .as_ref()
        .expect("recording session active");
    assert_eq!(session.next_generation, 1, "one edit observed");
    let key = make_key(file, record_id, field);
    let pending = session
        .pending
        .get(&key)
        .unwrap_or_else(|| panic!("pending edit for {file}:{record_id}:{field}"));
    assert_eq!(pending.original_old, Value::String(old.into()));
    assert_eq!(pending.latest_new, Value::String(new.into()));
    assert_eq!(pending.generation, 1);
}

// ============================================================================
// observe_field_change  (core recording primitive)
// ============================================================================

#[test]
fn observe_field_change_returns_none_when_no_session() {
    let app = app_without_recording();
    let task = observe_field_change(&app, "test.db", 0, "name", "old".into(), "new".into());
    assert_eq!(task.units(), 0, "no-op when no recording session");
}

#[test]
fn observe_field_change_returns_task_when_session_active() {
    let mut app = app_with_recording();
    let task = observe_field_change(&app, "test.db", 0, "name", "old".into(), "new".into());
    #[cfg(feature = "iced_test")]
    assert_recorded_edit(&mut app, task, "test.db", 0, "name", "old", "new");
    #[cfg(not(feature = "iced_test"))]
    let _ = task;
}

// ============================================================================
// Macro-generated editor: weapon  (representative of all 22)
// ============================================================================

#[test]
fn weapon_editor_records_when_session_active() {
    let mut app = app_with_recording();
    app.state.editors.weapon_editor.catalog = Some(vec![WeaponItem {
        name: "OldName".into(),
        ..Default::default()
    }]);
    let record = app.state.editors.weapon_editor.catalog.as_ref().unwrap()[0].clone();
    app.state.editors.weapon_editor.filtered = vec![(0, record)];

    let _task = weapon::handle(
        WeaponEditorMessage::FieldChanged(0, "name".into(), "NewName".into()),
        &mut app,
    );

    assert_eq!(
        app.state.editors.weapon_editor.catalog.as_ref().unwrap()[0].name,
        "NewName"
    );
    #[cfg(feature = "iced_test")]
    assert_recorded_edit(
        &mut app,
        _task,
        "CharacterInGame/weaponItem.db",
        0,
        "name",
        "OldName",
        "NewName",
    );
}

#[test]
fn weapon_editor_does_not_record_without_session() {
    let mut app = app_without_recording();
    app.state.editors.weapon_editor.catalog = Some(vec![WeaponItem {
        name: "OldName".into(),
        ..Default::default()
    }]);
    let record = app.state.editors.weapon_editor.catalog.as_ref().unwrap()[0].clone();
    app.state.editors.weapon_editor.filtered = vec![(0, record)];

    let task = weapon::handle(
        WeaponEditorMessage::FieldChanged(0, "name".into(), "NewName".into()),
        &mut app,
    );

    assert_eq!(task.units(), 0, "should NOT record without session");
    assert_eq!(
        app.state.editors.weapon_editor.catalog.as_ref().unwrap()[0].name,
        "NewName"
    );
}

#[test]
fn weapon_editor_no_recording_when_value_unchanged() {
    let mut app = app_with_recording();
    app.state.editors.weapon_editor.catalog = Some(vec![WeaponItem {
        name: "SameName".into(),
        ..Default::default()
    }]);
    let record = app.state.editors.weapon_editor.catalog.as_ref().unwrap()[0].clone();
    app.state.editors.weapon_editor.filtered = vec![(0, record)];

    let task = weapon::handle(
        WeaponEditorMessage::FieldChanged(0, "name".into(), "SameName".into()),
        &mut app,
    );

    assert_eq!(task.units(), 0, "should NOT record when value unchanged");
}

// ============================================================================
// wave_ini  (custom wrapper around StandardEditor)
// ============================================================================

#[test]
fn wave_ini_editor_records_when_session_active() {
    let mut app = app_with_recording();
    app.state.editors.wave_ini_editor.catalog = Some(vec![WaveIni {
        id: 1,
        snf_filename: Some("old.wav".into()),
        ..Default::default()
    }]);
    let record = app.state.editors.wave_ini_editor.catalog.as_ref().unwrap()[0].clone();
    app.state.editors.wave_ini_editor.filtered = vec![(0, record)];

    let _task = wave_ini::handle(
        WaveIniEditorMessage::FieldChanged(0, "snf_filename".into(), "new.wav".into()),
        &mut app,
    );

    assert_eq!(
        app.state.editors.wave_ini_editor.catalog.as_ref().unwrap()[0]
            .snf_filename
            .as_deref(),
        Some("new.wav"),
        "field value updated"
    );
    #[cfg(feature = "iced_test")]
    assert_recorded_edit(
        &mut app,
        _task,
        "Wave.ini",
        0,
        "snf_filename",
        "old.wav",
        "new.wav",
    );
}

#[test]
fn wave_ini_editor_does_not_record_without_session() {
    let mut app = app_without_recording();
    app.state.editors.wave_ini_editor.catalog = Some(vec![WaveIni {
        id: 1,
        snf_filename: Some("old.wav".into()),
        ..Default::default()
    }]);
    let record = app.state.editors.wave_ini_editor.catalog.as_ref().unwrap()[0].clone();
    app.state.editors.wave_ini_editor.filtered = vec![(0, record)];

    let task = wave_ini::handle(
        WaveIniEditorMessage::FieldChanged(0, "snf_filename".into(), "new.wav".into()),
        &mut app,
    );

    assert_eq!(
        task.units(),
        0,
        "wave_ini should NOT record without session"
    );
}

// ============================================================================
// store  (fully custom editor, custom FieldChanged handler)
// ============================================================================

#[test]
fn store_editor_records_when_session_active() {
    let mut app = app_with_recording();
    app.state.editors.store_editor.catalog = Some(vec![Store {
        store_name: "OldShop".into(),
        ..Default::default()
    }]);
    app.state.editors.store_editor.filtered_stores = vec![(
        0,
        Store {
            store_name: "OldShop".into(),
            ..Default::default()
        },
    )];

    let _task = store::handle(
        StoreEditorMessage::FieldChanged(0, "store_name".into(), "NewShop".into()),
        &mut app,
    );

    assert_eq!(
        app.state.editors.store_editor.catalog.as_ref().unwrap()[0].store_name,
        "NewShop"
    );
    #[cfg(feature = "iced_test")]
    assert_recorded_edit(
        &mut app,
        _task,
        "CharacterInGame/STORE.DB",
        0,
        "store_name",
        "OldShop",
        "NewShop",
    );
}

#[test]
fn store_editor_does_not_record_without_session() {
    let mut app = app_without_recording();
    app.state.editors.store_editor.catalog = Some(vec![Store {
        store_name: "OldShop".into(),
        ..Default::default()
    }]);
    app.state.editors.store_editor.filtered_stores = vec![(
        0,
        Store {
            store_name: "OldShop".into(),
            ..Default::default()
        },
    )];

    let task = store::handle(
        StoreEditorMessage::FieldChanged(0, "store_name".into(), "NewShop".into()),
        &mut app,
    );

    assert_eq!(
        task.units(),
        0,
        "store editor should NOT record without session"
    );
    assert_eq!(
        app.state.editors.store_editor.catalog.as_ref().unwrap()[0].store_name,
        "NewShop"
    );
}

// ============================================================================
// npc_ref  (tab-based multi-file editor, representative of all 5)
// ============================================================================

#[test]
fn npc_ref_editor_records_when_session_active() {
    let mut app = app_with_recording();
    let tab_id = TabId::NONE.as_usize(); // Workspace has no active tab -> sentinel

    app.state.editors.npc_ref_editor.editors.insert(
        tab_id,
        MultiFileEditorState {
            file_list: vec![],
            current_file: Some(PathBuf::from("NpcInGame/Npccat1.ref")),
            editor: GenericEditorState {
                catalog: Some(vec![NPC {
                    name: "OldNPC".into(),
                    ..Default::default()
                }]),
                filtered: vec![(
                    0,
                    NPC {
                        name: "OldNPC".into(),
                        ..Default::default()
                    },
                )],
                ..Default::default()
            },
        },
    );
    app.state
        .editors
        .npc_ref_editor
        .spreadsheets
        .insert(tab_id, SpreadsheetState::new());
    app.state.shared_game_path = "/game".into();

    let _task = npc_ref::handle(
        NpcRefEditorMessage::FieldChanged(0, "name".into(), "NewNPC".into()),
        &mut app,
    );

    assert_eq!(
        app.state
            .editors
            .npc_ref_editor
            .editors
            .get(&tab_id)
            .unwrap()
            .editor
            .catalog
            .as_ref()
            .unwrap()[0]
            .name,
        "NewNPC",
        "field value updated"
    );
    #[cfg(feature = "iced_test")]
    assert_recorded_edit(
        &mut app,
        _task,
        "NpcInGame/Npccat1.ref",
        0,
        "name",
        "OldNPC",
        "NewNPC",
    );
}

#[test]
fn npc_ref_editor_does_not_record_without_session() {
    let mut app = app_without_recording();
    let tab_id = TabId::NONE.as_usize();

    app.state.editors.npc_ref_editor.editors.insert(
        tab_id,
        MultiFileEditorState {
            file_list: vec![],
            current_file: Some(PathBuf::from("NpcInGame/Npccat1.ref")),
            editor: GenericEditorState {
                catalog: Some(vec![NPC {
                    name: "OldNPC".into(),
                    ..Default::default()
                }]),
                filtered: vec![(
                    0,
                    NPC {
                        name: "OldNPC".into(),
                        ..Default::default()
                    },
                )],
                ..Default::default()
            },
        },
    );
    app.state
        .editors
        .npc_ref_editor
        .spreadsheets
        .insert(tab_id, SpreadsheetState::new());
    app.state.shared_game_path = "/game".into();

    let task = npc_ref::handle(
        NpcRefEditorMessage::FieldChanged(0, "name".into(), "NewNPC".into()),
        &mut app,
    );

    assert_eq!(
        task.units(),
        0,
        "npc_ref tab editor should NOT record without session"
    );
}

#[test]
fn npc_ref_editor_no_recording_when_captured_context_missing() {
    let mut app = app_with_recording();
    // Do NOT insert an editor — capture_field_recording_context returns None

    let task = npc_ref::handle(
        NpcRefEditorMessage::FieldChanged(0, "name".into(), "NewNPC".into()),
        &mut app,
    );

    assert_eq!(
        task.units(),
        0,
        "should NOT record when no MultiFileEditorState is present"
    );
}

// ============================================================================
// RecordingObserved — debounce generation mechanics
// ============================================================================

fn make_key(file_path: &str, record_id: u32, field: &str) -> RecordingKey {
    RecordingKey {
        file_path: file_path.into(),
        record_id,
        field: field.into(),
    }
}

fn make_observed(key: RecordingKey, old: &str, new: &str) -> ObservedAction {
    ObservedAction {
        key,
        old: Value::String(old.into()),
        new: Value::String(new.into()),
    }
}

#[test]
fn recording_observed_bumps_generation_one_edit() {
    let mut app = app_with_recording();
    assert_eq!(app.state.recording.as_ref().unwrap().next_generation, 0);

    let _task = mod_packager::handle(
        ModPackagerMessage::RecordingObserved(make_observed(
            make_key("test.db", 0, "name"),
            "old",
            "new",
        )),
        &mut app,
    );

    assert_eq!(app.state.recording.as_ref().unwrap().next_generation, 1);
    assert_eq!(app.state.recording.as_ref().unwrap().pending.len(), 1);
}

#[test]
fn recording_observed_accumulates_distinct_keys() {
    let mut app = app_with_recording();
    let keys = ["name", "desc", "price"];

    for field in keys.iter() {
        let _task = mod_packager::handle(
            ModPackagerMessage::RecordingObserved(make_observed(
                make_key("test.db", 0, field),
                "old",
                "new",
            )),
            &mut app,
        );
    }

    assert_eq!(
        app.state.recording.as_ref().unwrap().pending.len(),
        3,
        "three distinct keys accumulate"
    );
    assert_eq!(
        app.state.recording.as_ref().unwrap().next_generation,
        3,
        "generation bumped per observed edit"
    );
}

#[test]
fn recording_observed_distinct_record_ids_are_distinct_keys() {
    let mut app = app_with_recording();

    for id in 0..5 {
        let _task = mod_packager::handle(
            ModPackagerMessage::RecordingObserved(make_observed(
                make_key("test.db", id, "name"),
                "old",
                "new",
            )),
            &mut app,
        );
    }

    assert_eq!(
        app.state.recording.as_ref().unwrap().pending.len(),
        5,
        "different record_ids produce different keys"
    );
}

#[test]
fn recording_observed_distinct_file_paths_are_distinct_keys() {
    let mut app = app_with_recording();

    let _task = mod_packager::handle(
        ModPackagerMessage::RecordingObserved(make_observed(
            make_key("weaponItem.db", 0, "name"),
            "old",
            "new",
        )),
        &mut app,
    );
    let _task = mod_packager::handle(
        ModPackagerMessage::RecordingObserved(make_observed(
            make_key("Monster.db", 0, "name"),
            "old",
            "new",
        )),
        &mut app,
    );

    assert_eq!(
        app.state.recording.as_ref().unwrap().pending.len(),
        2,
        "different file paths produce different keys"
    );
}

#[test]
fn recording_observed_same_key_updates_in_place() {
    let mut app = app_with_recording();
    let key = make_key("test.db", 0, "name");

    // First edit: old→new1
    let _task = mod_packager::handle(
        ModPackagerMessage::RecordingObserved(make_observed(key.clone(), "original", "new1")),
        &mut app,
    );
    assert_eq!(app.state.recording.as_ref().unwrap().next_generation, 1);

    // Second edit: same key, new2 (supersedes)
    let _task = mod_packager::handle(
        ModPackagerMessage::RecordingObserved(make_observed(key.clone(), "original", "new2")),
        &mut app,
    );
    assert_eq!(app.state.recording.as_ref().unwrap().next_generation, 2);

    // original_old is preserved from the first insert; latest_new is the latest value
    let pending = app.state.recording.as_ref().unwrap().pending.get(&key);
    assert!(pending.is_some(), "entry still in pending");
    let pending = pending.unwrap();
    assert_eq!(
        pending.original_old,
        Value::String("original".into()),
        "original_old preserved across rapid edits"
    );
    assert_eq!(
        pending.latest_new,
        Value::String("new2".into()),
        "latest_new is the most recent value"
    );
    assert_eq!(pending.generation, 2, "generation matches latest edit");
    assert_eq!(
        app.state.recording.as_ref().unwrap().pending.len(),
        1,
        "only one entry for the key"
    );
}

// ============================================================================
// RecordingDebounceFired — stale timer detection & flush
// ============================================================================

#[test]
fn recording_debounce_fired_stale_generation_dropped() {
    let mut app = app_with_recording();
    let key = make_key("test.db", 0, "name");

    // Insert pending entry with gen=2 (simulate rapid edits)
    let _task = mod_packager::handle(
        ModPackagerMessage::RecordingObserved(make_observed(key.clone(), "old", "new")),
        &mut app,
    );
    // Generation is now 1

    // Fire with stale generation 0 (which is < current gen 1, so stale)
    let stale_task = mod_packager::handle(
        ModPackagerMessage::RecordingDebounceFired {
            key: key.clone(),
            generation: 0,
        },
        &mut app,
    );

    assert_eq!(
        stale_task.units(),
        0,
        "stale timer dropped — no task produced"
    );
    // Entry still in pending (not removed by stale timer)
    assert!(
        app.state
            .recording
            .as_ref()
            .unwrap()
            .pending
            .contains_key(&key),
        "stale timer does not remove pending entry"
    );
}

#[test]
fn recording_debounce_fired_matching_generation_produces_task() {
    let mut app = app_with_recording();
    let key = make_key("test.db", 0, "name");

    // Insert a pending entry
    let _task = mod_packager::handle(
        ModPackagerMessage::RecordingObserved(make_observed(key.clone(), "old", "new")),
        &mut app,
    );
    let gen_value = app.state.recording.as_ref().unwrap().next_generation; // 1

    // Fire with matching generation — should produce a flush task
    let _flush_task = mod_packager::handle(
        ModPackagerMessage::RecordingDebounceFired {
            key: key.clone(),
            generation: gen_value,
        },
        &mut app,
    );
    // Pending entry removed before the async task runs
    assert!(
        !app.state
            .recording
            .as_ref()
            .unwrap()
            .pending
            .contains_key(&key),
        "pending entry removed during flush"
    );
}

#[test]
fn recording_debounce_fired_nonexistent_key_is_noop() {
    let mut app = app_with_recording();

    let task = mod_packager::handle(
        ModPackagerMessage::RecordingDebounceFired {
            key: make_key("nonexistent.db", 99, "never_set"),
            generation: 0,
        },
        &mut app,
    );

    assert_eq!(task.units(), 0, "nonexistent key — no task produced");
}

#[test]
fn recording_debounce_fired_multiple_distinct_keys() {
    let mut app = app_with_recording();
    let key_a = make_key("a.db", 0, "name");
    let key_b = make_key("b.db", 0, "name");

    let _ = mod_packager::handle(
        ModPackagerMessage::RecordingObserved(make_observed(key_a.clone(), "old", "new")),
        &mut app,
    );
    let _ = mod_packager::handle(
        ModPackagerMessage::RecordingObserved(make_observed(key_b.clone(), "old", "new")),
        &mut app,
    );

    // Flush key_a — only key_a removed, key_b stays
    let _task = mod_packager::handle(
        ModPackagerMessage::RecordingDebounceFired {
            key: key_a.clone(),
            generation: 1,
        },
        &mut app,
    );

    assert!(
        !app.state
            .recording
            .as_ref()
            .unwrap()
            .pending
            .contains_key(&key_a),
        "key_a removed from pending"
    );
    assert!(
        app.state
            .recording
            .as_ref()
            .unwrap()
            .pending
            .contains_key(&key_b),
        "key_b still pending"
    );
    assert_eq!(
        app.state.recording.as_ref().unwrap().pending.len(),
        1,
        "only key_b remains"
    );
}

#[test]
fn recording_debounce_fired_without_session_is_noop() {
    let mut app = app_without_recording();

    let task = mod_packager::handle(
        ModPackagerMessage::RecordingDebounceFired {
            key: make_key("test.db", 0, "name"),
            generation: 0,
        },
        &mut app,
    );

    assert_eq!(task.units(), 0, "no-op when no recording session");
}

// ============================================================================
// RecordingObserved — no-session guard
// ============================================================================

#[test]
fn recording_observed_without_session_is_noop() {
    let mut app = app_without_recording();

    let task = mod_packager::handle(
        ModPackagerMessage::RecordingObserved(make_observed(
            make_key("test.db", 0, "name"),
            "old",
            "new",
        )),
        &mut app,
    );

    assert_eq!(task.units(), 0, "no-op when no recording session");
}

// ============================================================================
// Flush no-op suppression (pending.original_old == pending.latest_new)
// ============================================================================

#[test]
fn recording_debounce_fired_noop_edit_discarded() {
    let mut app = app_with_recording();
    let key = make_key("test.db", 0, "name");

    // Insert pending where old == new (user typed something then reverted)
    let _ = mod_packager::handle(
        ModPackagerMessage::RecordingObserved(make_observed(key.clone(), "same", "same")),
        &mut app,
    );
    let gen_value = app.state.recording.as_ref().unwrap().next_generation;

    // Flush with matching generation — should detect old==new and discard
    let task = mod_packager::handle(
        ModPackagerMessage::RecordingDebounceFired {
            key: key.clone(),
            generation: gen_value,
        },
        &mut app,
    );

    assert_eq!(task.units(), 0, "no-op edit discarded — no flush task");
    assert!(
        !app.state
            .recording
            .as_ref()
            .unwrap()
            .pending
            .contains_key(&key),
        "no-op entry removed from pending"
    );
}

// ============================================================================
// StopRecording — lifecycle
// ============================================================================

#[test]
fn recording_stop_recording_clears_session() {
    let mut app = app_with_recording();

    let _task = mod_packager::handle(ModPackagerMessage::StopRecording, &mut app);

    assert!(app.state.recording.is_none(), "session cleared after stop");
}

#[test]
fn recording_stop_recording_tracks_committed_count() {
    let mut app = app_with_recording();
    // Simulate previous committed persist
    app.state.recording.as_mut().unwrap().recorded_count = 5;

    let _task = mod_packager::handle(ModPackagerMessage::StopRecording, &mut app);

    assert!(app.state.recording.is_none());
    assert!(
        app.state
            .editors
            .mod_packager_editor
            .status_msg
            .contains("5"),
        "status message includes committed count"
    );
}

#[test]
fn recording_stop_recording_no_session_does_not_set_status() {
    let mut app = app_without_recording();

    let _task = mod_packager::handle(ModPackagerMessage::StopRecording, &mut app);

    assert!(app.state.recording.is_none(), "recording remains None");
    assert!(
        app.state.editors.mod_packager_editor.status_msg.is_empty(),
        "no status message when no session"
    );
}

#[test]
fn recording_stop_recording_clears_session_with_pending_entries() {
    let mut app = app_with_recording();

    // Add a pending entry
    let _ = mod_packager::handle(
        ModPackagerMessage::RecordingObserved(make_observed(
            make_key("test.db", 0, "name"),
            "old",
            "new",
        )),
        &mut app,
    );
    assert_eq!(app.state.recording.as_ref().unwrap().pending.len(), 1);

    let _task = mod_packager::handle(ModPackagerMessage::StopRecording, &mut app);

    // Session is cleared
    assert!(app.state.recording.is_none(), "session cleared");
    // Status message mentions the mod name
    let msg = &app.state.editors.mod_packager_editor.status_msg;
    assert!(msg.contains("Test Mod"), "status mentions mod name: {msg}");
}

// ============================================================================
// StartRecording — lifecycle
// ============================================================================

#[test]
fn recording_start_recording_without_workspace_shows_error() {
    let mut app = app_with_recording();
    // Ensure workspace_root is None
    app.state.editors.mod_packager_editor.workspace_root = None;

    let task = mod_packager::handle(
        ModPackagerMessage::StartRecording("test_mod".into()),
        &mut app,
    );

    assert_eq!(task.units(), 0, "no task when workspace is missing");
    assert!(
        app.state
            .editors
            .mod_packager_editor
            .status_msg
            .contains("Open a workspace first"),
        "shows error message"
    );
}

#[test]
fn recording_start_recording_initializes_session() {
    let mut app = App::test_new(Workspace::new());
    app.state.editors.mod_packager_editor.workspace_root = Some("/tmp/ws".into());
    // Add a mod so the name can be resolved
    use dispel_core::modding::{InstalledMod, ModManifest};
    app.state.editors.mod_packager_editor.mods = vec![InstalledMod {
        slug: "test_mod".into(),
        manifest: ModManifest {
            manifest_version: 1,
            name: "Test Mod".into(),
            version: String::new(),
            author: String::new(),
            description: String::new(),
            dependencies: vec![],
            load_order_hint: None,
        },
        change_count: 0,
        enabled: true,
    }];

    let _task = mod_packager::handle(
        ModPackagerMessage::StartRecording("test_mod".into()),
        &mut app,
    );

    // StartRecording returns Task::none() when there is no prior recording
    // session that needs flushing — the new session captures edits going forward.

    let session = app.state.recording.as_ref().expect("session initialized");
    assert_eq!(session.mod_slug, "test_mod");
    assert_eq!(session.mod_name, "Test Mod");
    assert_eq!(session.recorded_count, 0);
    assert!(session.pending.is_empty());
    assert_eq!(session.next_generation, 0);
    assert_eq!(session.workspace_root, std::path::PathBuf::from("/tmp/ws"));
    assert!(
        app.state
            .editors
            .mod_packager_editor
            .status_msg
            .contains("Recording into"),
        "status confirms recording"
    );
}

// ============================================================================
// RecordingPersisted — result handling
// ============================================================================

#[test]
fn recording_persisted_ok_increments_count() {
    let mut app = app_with_recording();
    assert_eq!(app.state.recording.as_ref().unwrap().recorded_count, 0);

    let task = mod_packager::handle(ModPackagerMessage::RecordingPersisted(Ok(0)), &mut app);

    assert_eq!(task.units(), 0, "RecordingPersisted returns no task");
    assert_eq!(
        app.state.recording.as_ref().unwrap().recorded_count,
        1,
        "recorded_count incremented"
    );
}

#[test]
fn recording_persisted_pruned_sets_status_warning() {
    let mut app = app_with_recording();

    let task = mod_packager::handle(ModPackagerMessage::RecordingPersisted(Ok(3)), &mut app);

    assert_eq!(task.units(), 0);
    let status = &app.state.editors.mod_packager_editor.status_msg;
    assert!(
        status.contains('3'),
        "warning names the dropped count: {status}"
    );
    assert!(
        status.contains("dropped"),
        "warning says edits were dropped: {status}"
    );
    assert_eq!(
        app.state.recording.as_ref().unwrap().recorded_count,
        1,
        "a pruned persist still counts as recorded"
    );
}

#[test]
fn recording_persisted_without_prune_leaves_status_untouched() {
    let mut app = app_with_recording();

    let _task = mod_packager::handle(ModPackagerMessage::RecordingPersisted(Ok(0)), &mut app);

    assert!(
        app.state.editors.mod_packager_editor.status_msg.is_empty(),
        "no warning when nothing was pruned"
    );
}

#[test]
fn recording_persisted_error_sets_status() {
    let mut app = app_with_recording();

    let task = mod_packager::handle(
        ModPackagerMessage::RecordingPersisted(Err("disk full".into())),
        &mut app,
    );

    assert_eq!(task.units(), 0);
    assert!(
        app.state
            .editors
            .mod_packager_editor
            .status_msg
            .contains("disk full"),
        "status shows error"
    );
}

// ============================================================================
// chdata  (standard macro-generated editor)
// ============================================================================

#[test]
fn chdata_editor_records_when_session_active() {
    let mut app = app_with_recording();
    app.state.editors.chdata_editor.catalog = Some(vec![dispel_core::ChData {
        warrior_strength: 10,
        ..Default::default()
    }]);
    let record = app.state.editors.chdata_editor.catalog.as_ref().unwrap()[0].clone();
    app.state.editors.chdata_editor.filtered = vec![(0, record)];

    let _task = crate::editors::chdata::handle(
        crate::editors::chdata::ChDataEditorMessage::FieldChanged(
            0,
            "warrior_strength".into(),
            "15".into(),
        ),
        &mut app,
    );

    assert_eq!(
        app.state.editors.chdata_editor.catalog.as_ref().unwrap()[0].warrior_strength,
        15,
        "field value updated"
    );
    #[cfg(feature = "iced_test")]
    assert_recorded_edit(
        &mut app,
        _task,
        "CharacterInGame/ChData.db",
        0,
        "warrior_strength",
        "10",
        "15",
    );
}

// ============================================================================
// party_level_db  (custom two-tier editor)
// ============================================================================

#[test]
fn party_level_db_editor_records_when_session_active() {
    let mut app = app_with_recording();
    // Set up the outer NPC catalog with a selected NPC
    app.state.editors.party_level_db_editor.catalog = Some(vec![dispel_core::PartyLevelNpc {
        npc_index: 0,
        records: vec![dispel_core::PartyLevelRecord {
            level: 1,
            strength: 10,
            ..Default::default()
        }],
    }]);
    app.state.editors.party_level_db_editor.selected_npc_idx = Some(0);

    // Set up the inner level editor with a matching record
    app.state.editors.party_level_db_level_editor.catalog =
        Some(vec![dispel_core::PartyLevelRecord {
            level: 1,
            strength: 10,
            ..Default::default()
        }]);
    let record = app
        .state
        .editors
        .party_level_db_level_editor
        .catalog
        .as_ref()
        .unwrap()[0]
        .clone();
    app.state.editors.party_level_db_level_editor.state.filtered = vec![(0, record)];

    let _task = crate::editors::party_level_db::handle(
        crate::editors::party_level_db::PartyLevelDbEditorMessage::FieldChanged(
            0,
            "strength".into(),
            "20".into(),
        ),
        &mut app,
    );

    assert_eq!(
        app.state
            .editors
            .party_level_db_level_editor
            .catalog
            .as_ref()
            .unwrap()[0]
            .strength,
        20,
        "field value updated"
    );
    #[cfg(feature = "iced_test")]
    assert_recorded_edit(
        &mut app,
        _task,
        "NpcInGame/PrtLevel.db",
        0,
        "strength",
        "10",
        "20",
    );
}

#[test]
fn party_level_db_no_recording_when_value_unchanged() {
    let mut app = app_with_recording();
    app.state.editors.party_level_db_editor.catalog = Some(vec![dispel_core::PartyLevelNpc {
        npc_index: 0,
        records: vec![dispel_core::PartyLevelRecord {
            level: 1,
            strength: 10,
            ..Default::default()
        }],
    }]);
    app.state.editors.party_level_db_editor.selected_npc_idx = Some(0);

    app.state.editors.party_level_db_level_editor.catalog =
        Some(vec![dispel_core::PartyLevelRecord {
            level: 1,
            strength: 10,
            ..Default::default()
        }]);
    let record = app
        .state
        .editors
        .party_level_db_level_editor
        .catalog
        .as_ref()
        .unwrap()[0]
        .clone();
    app.state.editors.party_level_db_level_editor.state.filtered = vec![(0, record)];

    let task = crate::editors::party_level_db::handle(
        crate::editors::party_level_db::PartyLevelDbEditorMessage::FieldChanged(
            0,
            "strength".into(),
            "10".into(),
        ),
        &mut app,
    );

    assert_eq!(
        task.units(),
        0,
        "party_level_db should NOT record when value unchanged"
    );
}

#[test]
fn party_level_db_no_recording_when_no_npc_selected() {
    let mut app = app_with_recording();
    // Do NOT set selected_npc_idx — capture returns None

    app.state.editors.party_level_db_level_editor.catalog =
        Some(vec![dispel_core::PartyLevelRecord {
            level: 1,
            strength: 10,
            ..Default::default()
        }]);
    let record = app
        .state
        .editors
        .party_level_db_level_editor
        .catalog
        .as_ref()
        .unwrap()[0]
        .clone();
    app.state.editors.party_level_db_level_editor.state.filtered = vec![(0, record)];

    let task = crate::editors::party_level_db::handle(
        crate::editors::party_level_db::PartyLevelDbEditorMessage::FieldChanged(
            0,
            "strength".into(),
            "20".into(),
        ),
        &mut app,
    );

    assert_eq!(
        task.units(),
        0,
        "party_level_db should NOT record when no NPC selected"
    );
}

// ============================================================================
// Whole-file recording reports cap pruning
// ============================================================================

#[test]
fn record_file_replace_reports_pruned_count() {
    use crate::editors::mod_packager::recording::{prune_warning, record_file_replace};
    use dispel_core::modding::{ChangeAction, ChangeOp, HISTORY_CAP, ModManifest, Modding};

    let base = tempfile::tempdir().expect("temp dir created");
    let ws_root = base.path().join("ws");
    let game_dir = base.path().join("game");
    let relative = "Map/test.map";
    let file_path = game_dir.join(relative);
    std::fs::create_dir_all(file_path.parent().unwrap()).expect("game dir created");
    let vanilla = vec![7u8; 128];
    std::fs::write(&file_path, &vanilla).expect("original file written");

    let pipeline = Modding::open(&ws_root, &game_dir).expect("modding facade opened");
    let slug = pipeline
        .create_mod(ModManifest::new("full changelog"))
        .expect("mod created");

    let mut current = vanilla.clone();
    current[0] = 42;
    assert_eq!(
        record_file_replace(&ws_root, &game_dir, &slug, relative, &current).unwrap(),
        0,
        "no edits are pruned while the changelog has room"
    );
    assert!(prune_warning(0).is_none());

    // Bring the changelog right up to the cap before the next whole-file save.
    while pipeline.changelog(&slug).unwrap().len() < HISTORY_CAP {
        let idx = pipeline.changelog(&slug).unwrap().len();
        pipeline
            .append(
                &slug,
                ChangeAction::new(
                    format!("Map/filler{idx}.map"),
                    ChangeOp::FileReplace {
                        content: vec![idx as u8],
                    },
                ),
            )
            .expect("filler action appended");
    }

    current[1] = 43;
    let pruned =
        record_file_replace(&ws_root, &game_dir, &slug, relative, &current).expect("record ok");
    assert_eq!(pruned, 1, "the oldest edit was dropped at the cap");
    assert!(
        prune_warning(pruned).unwrap().contains(&pruned.to_string()),
        "callers can surface the count in the shared warning"
    );

    let log = pipeline.changelog(&slug).unwrap();
    assert_eq!(log.len(), HISTORY_CAP, "the cap is still enforced");
    assert!(
        log.actions().iter().any(|a| a.file_path == relative),
        "the new whole-file action was recorded"
    );
    assert!(
        !log.actions()
            .iter()
            .any(|a| a.file_path == "Map/filler0.map"),
        "the oldest filler action was the one dropped"
    );
}

// ============================================================================
// fog_data — whole-file recorder (save-time `record_file_replace`)
// ============================================================================

/// Create a self-contained fogdata.dat stand-in. The table is a fixed-size
/// byte array, so a zero-filled file is a valid input and the tests no longer
/// skip silently when user-supplied fixtures are absent.
fn write_fogdata(game_dir: &Path) -> PathBuf {
    use dispel_core::map::fogdata::EXPECTED_LEN;
    let dir = game_dir.join("ExtraInGame");
    std::fs::create_dir_all(&dir).expect("game dir created");
    let path = dir.join("fogdata.dat");
    std::fs::write(&path, vec![0u8; EXPECTED_LEN]).expect("fogdata written");
    path
}

#[test]
fn fog_data_editor_records_file_replace_on_save_when_session_active() {
    use crate::editors::fog_data::{self, FogDataEditorState};
    use dispel_core::map::fogdata::MAX_FACTOR;
    use dispel_core::modding::{ModManifest, Workspace as ModWorkspace};

    // Temp mod workspace + temp "game dir" holding a generated table.
    let base = tempfile::tempdir().expect("temp dir created");
    let ws_root = base.path().join("ws");
    let game_dir = base.path().join("game");
    let fog_path = write_fogdata(&game_dir);

    let ws = ModWorkspace::open(ws_root.clone()).expect("workspace opened");
    let slug = ws
        .create_mod(ModManifest::new("fog recording test"))
        .expect("mod created");

    // Load the copy and dirty it with one edit.
    let mut state = FogDataEditorState::load_from_path(&fog_path);
    assert!(state.error.is_none(), "fixture must parse cleanly");
    assert!(state.paint_factor(0, MAX_FACTOR), "edit applied");

    // Save through the real async path with recording params wired up,
    // mirroring what `FogDataMessage::Save` dispatches.
    let params = fog_data::RecordingParams {
        workspace_root: ws_root.clone(),
        game_path: game_dir.clone(),
        mod_slug: slug.clone(),
        relative_path: "ExtraInGame/fogdata.dat".into(),
    };
    let rt = tokio::runtime::Runtime::new().unwrap();
    let outcome = rt.block_on(fog_data::save_fog_data(
        fog_path.clone(),
        state.fog.clone(),
        Some(params),
    ));

    let (status, recording_error) = outcome.expect("save succeeded");
    assert!(
        status.contains("Saved"),
        "status reports the save: {status}"
    );
    assert!(
        recording_error.is_none(),
        "recording must succeed: {recording_error:?}"
    );

    // The changelog must now contain a recorded change for fogdata.dat.
    let pkg = ws.read_mod(&slug).expect("mod readable");
    assert!(
        !pkg.changes.is_empty(),
        "save recorded a change into the mod changelog"
    );
    assert!(
        pkg.changes
            .actions()
            .iter()
            .any(|a| a.file_path == "ExtraInGame/fogdata.dat"),
        "recorded action targets fogdata.dat"
    );
}

#[test]
fn fog_data_editor_save_without_session_writes_file_only() {
    use crate::editors::fog_data::{self, FogDataEditorState};
    use dispel_core::map::fogdata::MAX_FACTOR;

    let base = tempfile::tempdir().expect("temp dir created");
    let game_dir = base.path().join("game");
    let fog_path = write_fogdata(&game_dir);

    let mut state = FogDataEditorState::load_from_path(&fog_path);
    assert!(state.paint_factor(1, MAX_FACTOR), "edit applied");

    let rt = tokio::runtime::Runtime::new().unwrap();
    let outcome = rt.block_on(fog_data::save_fog_data(
        fog_path.clone(),
        state.fog.clone(),
        None, // no recording session active
    ));
    let (status, recording_error) = outcome.expect("save succeeded");
    assert!(status.contains("Saved"));
    assert!(recording_error.is_none());
    // No session → no recording side effects; only the file write happened.
    let round_trip = base.path().join("roundtrip.dat");
    state
        .fog
        .as_ref()
        .unwrap()
        .save_file(&round_trip)
        .expect("re-encode ok");
    assert_eq!(
        std::fs::read(&fog_path).unwrap(),
        std::fs::read(&round_trip).unwrap(),
        "edited table persisted to disk"
    );
}

#[test]
fn test_switch_game_path_stops_recording() {
    use crate::message::Message;
    use crate::message::startpage::StartPageMessage;

    let previous_game = tempfile::tempdir().expect("temp dir");
    let next_game = tempfile::tempdir().expect("temp dir");

    let mut app = app_with_recording();
    app.state.workspace.game_path = Some(previous_game.path().to_path_buf());
    app.start_page_input = next_game.path().to_string_lossy().to_string();

    let _task = app.update(Message::StartPage(StartPageMessage::Continue));

    assert!(
        app.state.recording.is_none(),
        "a session tied to the old game path must not survive a game switch"
    );
}
