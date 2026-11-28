//! Roundtrip audit of every select box the GUI renders.
//!
//! Enum fields are enumerated from the real wire values of their record enums;
//! lookup and composite fields are exercised with invented catalogs that both
//! contain and omit the displayed id. Each label must survive `set_field` /
//! `get_field` and be visible in the spreadsheet inspector and the map editor.

use std::collections::HashMap;
use std::fmt::{Debug, Display};

use iced::widget::combo_box;

use dispel_core::references::enums::WireValue;
use dispel_core::{
    BooleanFlag, DialogOwner, DialogType, DialogueScript, DrawItem, EditItem, EditItemEffect,
    EditItemModification, Event, EventNpcRef, EventType, ExtraObjectType, ExtraRef, HealItem,
    HealItemFlag, MagicSpell, MagicType, Map, MapLighting, Monster, MonsterAiType, MonsterRef,
    MonsterSpawn, NPC, NpcInteractionMode, NpcLookingDirection, NpcMovementMode, NpcRoleResult,
    SmallRange0to3, TargetSelectionFlag,
};

use super::common::{activate_select_option, filter_select, select_shows, select_values};
use crate::components::composite_item::ItemOption;
use crate::components::editable::{EditableRecord, FieldDescriptor, FieldKind};
use crate::editors::map_editor::MapEditorMessage;
use crate::editors::map_editor::message::SelectedEntity;
use crate::editors::map_editor::view::fields;
use crate::message::{EditorMessage, Message, SystemMessage};
use crate::view::editor::spreadsheet::message::SpreadsheetMessage;
use crate::view::editor::spreadsheet::view::inspector::build_inspector_field;

static EMPTY_COMBO: std::sync::LazyLock<combo_box::State<ItemOption>> =
    std::sync::LazyLock::new(|| combo_box::State::new(Vec::new()));

fn combo_options(entries: &[(String, String)]) -> combo_box::State<ItemOption> {
    combo_box::State::new(
        entries
            .iter()
            .map(|(key, label)| ItemOption {
                key: key.clone(),
                label: label.clone(),
            })
            .collect(),
    )
}

/// The formatting protocol of a field's get path.
trait LabelFormat<E> {
    fn label(value: &E) -> String;
}

struct DebugFormat;
struct DisplayFormat;

impl<E: Debug> LabelFormat<E> for DebugFormat {
    fn label(value: &E) -> String {
        format!("{value:?}")
    }
}

impl<E: Display> LabelFormat<E> for DisplayFormat {
    fn label(value: &E) -> String {
        value.to_string()
    }
}

struct MagicSchoolFormat;

impl LabelFormat<MagicType> for MagicSchoolFormat {
    fn label(value: &MagicType) -> String {
        match value {
            MagicType::Fire | MagicType::Water | MagicType::Earth | MagicType::Air => {
                format!("{value:?} (no proficiency)")
            }
            _ => format!("{value:?}"),
        }
    }
}

/// Wire widths used by the enum fields under audit.
trait WireScan: Copy {
    fn scan() -> Vec<Self>;
}

impl WireScan for i32 {
    fn scan() -> Vec<Self> {
        (-1..=512).collect()
    }
}

impl WireScan for i16 {
    fn scan() -> Vec<Self> {
        (-1..=512).collect()
    }
}

impl WireScan for u8 {
    fn scan() -> Vec<Self> {
        (0..=255).collect()
    }
}

impl WireScan for u32 {
    fn scan() -> Vec<Self> {
        (0..=512).collect()
    }
}

fn wire_labels<E, W, Fmt>(_format: Fmt) -> Vec<String>
where
    E: WireValue<W> + Default,
    W: WireScan,
    Fmt: LabelFormat<E>,
{
    let mut labels: Vec<String> = W::scan()
        .into_iter()
        .filter_map(|wire| <E as WireValue<W>>::from_wire_checked(wire))
        .map(|value| Fmt::label(&value))
        .collect();
    labels.sort();
    labels.dedup();
    labels
}

fn descriptor_of<R: EditableRecord>(name: &'static str) -> &'static FieldDescriptor {
    R::field_descriptors()
        .iter()
        .find(|desc| desc.name == name)
        .unwrap_or_else(|| panic!("missing descriptor for {name}"))
}

fn captured_field_changed(_: usize, _: String, _: String) -> Message {
    Message::System(SystemMessage::DismissError)
}

fn captured_spreadsheet(msg: SpreadsheetMessage) -> Message {
    match msg {
        SpreadsheetMessage::InspectorFieldChanged(idx, name, value) => {
            Message::Editor(EditorMessage::Weapon(
                crate::editors::weapon::WeaponEditorMessage::FieldChanged(idx, name, value),
            ))
        }
        _ => Message::System(SystemMessage::DismissError),
    }
}

fn render_both(
    desc: &FieldDescriptor,
    value: &str,
    lookups: &HashMap<String, Vec<(String, String)>>,
    combo_state: &combo_box::State<ItemOption>,
    expected: &str,
) {
    let empty = HashMap::new();
    let inspector = build_inspector_field(
        desc,
        value.to_string(),
        0,
        lookups,
        None,
        captured_field_changed,
        &empty,
        combo_state,
        captured_spreadsheet,
    );
    let shown = select_values(inspector);
    assert!(
        shown.iter().any(|value| value == expected),
        "inspector for {} must render {expected:?}, got {shown:?}",
        desc.name
    );
    assert!(
        shown.iter().all(|value| !value.trim().is_empty()),
        "inspector for {} must never render a blank selection, got {shown:?}",
        desc.name
    );

    let row = fields::inspector_field_row(
        desc.label,
        desc.name,
        &desc.kind,
        value,
        0,
        SelectedEntity::Npc(0),
        lookups,
        combo_state,
    );
    let shown = select_values(row);
    assert!(
        shown.iter().any(|value| value == expected),
        "map editor row for {} must render {expected:?}, got {shown:?}",
        desc.name
    );
    assert!(
        shown.iter().all(|value| !value.trim().is_empty()),
        "map editor row for {} must never render a blank selection, got {shown:?}",
        desc.name
    );
}

fn audit_enum<R, E, W, Fmt>(field: &'static str, format: Fmt)
where
    R: EditableRecord,
    E: WireValue<W> + Default,
    W: WireScan,
    Fmt: LabelFormat<E>,
{
    let desc = descriptor_of::<R>(field);
    let FieldKind::Enum { variants } = &desc.kind else {
        panic!("{field} is not an enum field");
    };
    let lookups = HashMap::new();

    for label in wire_labels::<E, W, Fmt>(format) {
        assert!(
            variants.contains(&label.as_str()),
            "{field}: wire label {label:?} is missing from {:?}",
            variants
        );
        let mut record = R::default();
        assert!(
            record.set_field(field, label.clone()),
            "{field}: cannot set {label:?}"
        );
        assert_eq!(
            record.get_field(field),
            label,
            "{field}: get_field disagrees with the rendered label"
        );
        render_both(desc, &label, &lookups, &EMPTY_COMBO, &label);
    }

    // Walk the options themselves so a variant the setter cannot accept, or
    // that renders differently, is caught independently of real wire values.
    for &variant in *variants {
        let mut record = R::default();
        assert!(
            record.set_field(field, variant.to_string()),
            "{field}: option {variant:?} cannot be set"
        );
        assert_eq!(
            record.get_field(field),
            variant,
            "{field}: option {variant:?} does not round-trip to itself"
        );
    }
}

fn inspector_emissions(
    desc: &FieldDescriptor,
    value: &str,
    lookups: &HashMap<String, Vec<(String, String)>>,
    combo_state: &combo_box::State<ItemOption>,
    nth: usize,
    offset: isize,
) -> Vec<String> {
    let empty = HashMap::new();
    let element = build_inspector_field(
        desc,
        value.to_string(),
        0,
        lookups,
        None,
        captured_field_changed,
        &empty,
        combo_state,
        captured_spreadsheet,
    );
    activate_select_option(element, nth, offset)
        .into_iter()
        .filter_map(|message| match message {
            Message::Editor(EditorMessage::Weapon(
                crate::editors::weapon::WeaponEditorMessage::FieldChanged(_, _, value),
            )) => Some(value),
            _ => None,
        })
        .collect()
}

fn map_emissions(
    desc: &FieldDescriptor,
    value: &str,
    lookups: &HashMap<String, Vec<(String, String)>>,
    combo_state: &combo_box::State<ItemOption>,
    offset: isize,
) -> Vec<String> {
    let element = fields::inspector_field_row(
        desc.label,
        desc.name,
        &desc.kind,
        value,
        0,
        SelectedEntity::Npc(0),
        lookups,
        combo_state,
    );
    activate_select_option(element, 0, offset)
        .into_iter()
        .filter_map(|message| match message {
            Message::Editor(EditorMessage::MapEditor(
                crate::editors::map_editor::MapEditorMessage::EntityFieldChanged(_, _, _, value),
            )) => Some(value),
            _ => None,
        })
        .collect()
}

fn audit_lookup<R: EditableRecord>(field: &'static str) {
    let desc = descriptor_of::<R>(field);
    let FieldKind::Lookup(key) = &desc.kind else {
        panic!("{field} is not a lookup field");
    };
    let entries = vec![
        ("7".to_string(), "Invented 7".to_string()),
        ("9".to_string(), "Invented 9".to_string()),
    ];
    let present = HashMap::from([(key.to_string(), entries.clone())]);
    let absent = HashMap::from([(
        key.to_string(),
        vec![("7".to_string(), "Invented 7".to_string())],
    )]);

    render_both(desc, "9", &present, &EMPTY_COMBO, "Invented 9");
    render_both(desc, "9", &absent, &EMPTY_COMBO, "Unknown (9)");

    for emitted in inspector_emissions(desc, "9", &present, &EMPTY_COMBO, 0, 0)
        .into_iter()
        .chain(map_emissions(desc, "9", &present, &EMPTY_COMBO, 0))
    {
        let mut record = R::default();
        assert!(
            record.set_field(field, emitted.clone()),
            "{field}: emitted id {emitted:?} was rejected"
        );
        let stored = record.get_field(field);
        assert_eq!(stored, emitted, "{field}: emitted id did not round-trip");
        render_both(
            desc,
            &stored,
            &present,
            &EMPTY_COMBO,
            &format!("Invented {stored}"),
        );
    }
}

fn audit_composite<R: EditableRecord>(field: &'static str) {
    let desc = descriptor_of::<R>(field);
    let FieldKind::CompositeItem { lookup_key } = &desc.kind else {
        panic!("{field} is not a composite field");
    };
    let present = HashMap::from([(
        lookup_key.to_string(),
        vec![
            ("1:5".to_string(), "Invented Sword".to_string()),
            ("255:15".to_string(), "[-]".to_string()),
        ],
    )]);
    let absent = HashMap::from([(
        lookup_key.to_string(),
        vec![
            ("1:6".to_string(), "Invented Shield".to_string()),
            ("255:15".to_string(), "[-]".to_string()),
        ],
    )]);

    let present_combo = combo_options(present.get(*lookup_key).expect("present items"));
    let absent_combo = combo_options(absent.get(*lookup_key).expect("absent items"));

    render_both(desc, "1:5", &present, &present_combo, "Invented Sword");
    render_both(desc, "1:5", &absent, &absent_combo, "Unknown (1:5)");
    render_both(desc, "1:99", &present, &present_combo, "Unknown (1:99)");
    render_both(desc, "255:255", &present, &present_combo, "[-]");

    for emitted in inspector_emissions(desc, "1:5", &present, &present_combo, 0, 0)
        .into_iter()
        .chain(map_emissions(desc, "1:5", &present, &present_combo, 0))
        .chain(inspector_emissions(
            desc,
            "255:255",
            &present,
            &present_combo,
            0,
            -1,
        ))
        .chain(map_emissions(desc, "255:255", &present, &present_combo, -1))
    {
        let mut record = R::default();
        assert!(
            record.set_field(field, emitted.clone()),
            "{field}: emitted key {emitted:?} was rejected"
        );
        let stored = record.get_field(field);
        assert_eq!(stored, emitted, "{field}: emitted key did not round-trip");
        let expected = if emitted.starts_with("255:") {
            "[-]"
        } else {
            "Invented Sword"
        };
        render_both(desc, &stored, &present, &present_combo, expected);
    }
}

#[test]
fn test_every_enum_field_round_trips_through_both_views() {
    audit_enum::<Monster, MonsterAiType, i32, _>("ai_type", DisplayFormat);
    audit_enum::<MonsterSpawn, BooleanFlag, i32, _>("persistent", DisplayFormat);
    audit_enum::<MonsterSpawn, BooleanFlag, i32, _>("burrow", DisplayFormat);
    audit_enum::<DialogueScript, DialogType, i32, _>("dialog_type", DisplayFormat);
    audit_enum::<DialogueScript, DialogOwner, i32, _>("dialog_owner", DisplayFormat);
    audit_enum::<ExtraRef, ExtraObjectType, u8, _>("object_type", DebugFormat);
    audit_enum::<ExtraRef, BooleanFlag, i32, _>("requires_key", DisplayFormat);
    audit_enum::<ExtraRef, SmallRange0to3, i32, _>("footprint_width", DisplayFormat);
    audit_enum::<ExtraRef, SmallRange0to3, i32, _>("footprint_height", DisplayFormat);
    for field in [
        "is_quest_element",
        "post_activation_tile_flag",
        "post_activation_footprint_mode",
        "alternate_render_mode",
        "active_overlay_enabled",
        "map_object_active",
    ] {
        audit_enum::<ExtraRef, BooleanFlag, i32, _>(field, DisplayFormat);
    }
    audit_enum::<Map, MapLighting, i32, _>("lighting", DisplayFormat);
    audit_enum::<EventNpcRef, NpcRoleResult, i32, _>("role_result", DebugFormat);
    audit_enum::<EventNpcRef, NpcMovementMode, i32, _>("movement_mode", DebugFormat);
    audit_enum::<EventNpcRef, NpcInteractionMode, i32, _>("interaction_mode", DebugFormat);
    for field in [
        "waypoint1_filled",
        "waypoint2_filled",
        "waypoint3_filled",
        "waypoint4_filled",
    ] {
        audit_enum::<EventNpcRef, BooleanFlag, i32, _>(field, DebugFormat);
    }
    for field in [
        "waypoint1_facing_direction",
        "waypoint2_facing_direction",
        "waypoint3_facing_direction",
        "waypoint4_facing_direction",
    ] {
        audit_enum::<EventNpcRef, NpcLookingDirection, i32, _>(field, DebugFormat);
    }
    audit_enum::<Event, EventType, i32, _>("event_type", DisplayFormat);
    for field in [
        "initial_patrol_countdown",
        "skip_ai_action",
        "force_ai_update",
    ] {
        audit_enum::<MonsterRef, BooleanFlag, i32, _>(field, DisplayFormat);
    }
    for field in [
        "restores_full_health",
        "restores_full_mana",
        "cures_poison",
        "cures_paralysis",
        "cures_polymorph",
    ] {
        audit_enum::<HealItem, HealItemFlag, u8, _>(field, DebugFormat);
    }
    audit_enum::<NPC, NpcRoleResult, i32, _>("role_result", DisplayFormat);
    audit_enum::<NPC, NpcMovementMode, i32, _>("movement_mode", DisplayFormat);
    audit_enum::<NPC, NpcInteractionMode, i32, _>("interaction_mode", DisplayFormat);
    audit_enum::<NPC, BooleanFlag, i32, _>("goto1_filled", DebugFormat);
    audit_enum::<NPC, BooleanFlag, i32, _>("goto2_filled", DebugFormat);
    audit_enum::<NPC, BooleanFlag, i32, _>("goto3_filled", DebugFormat);
    audit_enum::<NPC, BooleanFlag, i32, _>("goto4_filled", DebugFormat);
    for field in [
        "waypoint1_facing_direction",
        "waypoint2_facing_direction",
        "waypoint3_facing_direction",
        "waypoint4_facing_direction",
    ] {
        audit_enum::<NPC, NpcLookingDirection, i32, _>(field, DebugFormat);
    }
    audit_enum::<EditItem, EditItemModification, u8, _>("modifies_item", DebugFormat);
    audit_enum::<EditItem, EditItemEffect, i16, _>("additional_effect", DebugFormat);
    audit_enum::<MagicSpell, MagicType, u32, _>("magic_type", MagicSchoolFormat);
    audit_enum::<MagicSpell, TargetSelectionFlag, u32, _>("requires_target", DebugFormat);
}

#[test]
fn test_store_product_modal_labels_known_and_unknown_types() {
    use crate::editors::store::StoreEditorState;
    use crate::editors::store::view::product_modal;

    let known = StoreEditorState {
        modal_edit_type: 2,
        ..Default::default()
    };
    assert!(
        super::common::select_values(product_modal(&known, &None, &None, &None, &None))
            .iter()
            .any(|value| value == "HealItem")
    );

    let unknown = StoreEditorState {
        modal_edit_type: 9,
        ..Default::default()
    };
    let values = super::common::select_values(product_modal(&unknown, &None, &None, &None, &None));
    assert!(
        values.iter().any(|value| value.contains('9')),
        "an unknown product type must stay visible, got {values:?}"
    );
}

#[test]
fn test_localization_filter_only_survives_a_rescan_that_keeps_its_file() {
    use crate::editors::localization_manager::LocalizationMessage;
    use crate::editors::localization_manager::view::view;
    use crate::message::MessageExt;
    use dispel_core::TextEntry;
    use dispel_core::localization::TextEncoding;

    fn entry(file: &str) -> TextEntry {
        TextEntry {
            file_path: file.to_string(),
            record_id: 0,
            field_name: "name",
            original: "Invented".to_string(),
            translation: String::new(),
            encoding: TextEncoding::Utf8,
            max_bytes: 64,
        }
    }

    let mut app = crate::app::App::test_new(crate::workspace::Workspace::new());
    app.state.editors.localization_manager.entries = vec![entry("Invented/Kept.ini")];
    app.state.editors.localization_manager.filter_file = Some("Invented/Kept.ini".to_string());
    assert!(select_shows(view(&app), "Kept.ini"));

    let _ = app.update(Message::localization(LocalizationMessage::Scanned(
        app.state.shared_game_path.clone(),
        Ok(vec![entry("Invented/Other.ini")]),
    )));
    assert_eq!(app.state.editors.localization_manager.filter_file, None);
    assert!(select_shows(view(&app), "All files"));
}

#[test]
fn test_rescan_to_smaller_catalog_keeps_page_valid() {
    use crate::editors::localization_manager::LocalizationMessage;
    use crate::editors::localization_manager::view::view;
    use crate::message::MessageExt;
    use dispel_core::TextEntry;
    use dispel_core::localization::TextEncoding;

    fn entry(file: &str) -> TextEntry {
        TextEntry {
            file_path: file.to_string(),
            record_id: 0,
            field_name: "name",
            original: "Invented".to_string(),
            translation: String::new(),
            encoding: TextEncoding::Utf8,
            max_bytes: 64,
        }
    }

    let mut app = crate::app::App::test_new(crate::workspace::Workspace::new());
    app.state.editors.localization_manager.entries = (0..300)
        .map(|i| entry(&format!("Invented/Chapter{i}.ini")))
        .collect();
    app.state.editors.localization_manager.page = 1;

    let _ = app.update(Message::localization(LocalizationMessage::Scanned(
        app.state.shared_game_path.clone(),
        Ok(vec![entry("Invented/SmallCatalog.ini")]),
    )));

    // Rendering used to slice [250..500] into a one-entry list and panic.
    let _ = view(&app);
    assert_eq!(
        app.state.editors.localization_manager.page, 0,
        "a rescan must return to the first page"
    );
}

#[test]
fn test_event_script_prefix_options_keep_the_current_prefix() {
    use dispel_core::references::event_scr::{ActionFunction, EventScript, SpriteDefinition};

    let mut script = EventScript::default();
    script.spr_content.push(SpriteDefinition {
        sprite_alias: "InventedAlias".to_string(),
        sprite_file: "Invented.spr".to_string(),
    });
    let current = ActionFunction {
        prefix: Some("InventedAlias".to_string()),
        function_name: "invented_call".to_string(),
        parameters: Vec::new(),
        raw_content: None,
    };
    let options = crate::editors::event_scr::view::build_prefix_options(&script, &current);
    assert!(options.iter().any(|value| value == "InventedAlias"));

    let stale = ActionFunction {
        prefix: Some("GhostPrefix".to_string()),
        function_name: "invented_call".to_string(),
        parameters: Vec::new(),
        raw_content: None,
    };
    let options = crate::editors::event_scr::view::build_prefix_options(&script, &stale);
    assert!(options.iter().any(|value| value == "GhostPrefix"));
}

#[test]
fn test_every_lookup_and_composite_field_round_trips_through_both_views() {
    audit_lookup::<MonsterRef>("monster_db_id");
    audit_composite::<dispel_core::DrawItem>("item");
    audit_composite::<ExtraRef>("required_item");
    audit_composite::<ExtraRef>("required_item2");
    audit_composite::<ExtraRef>("loot_item");
    audit_composite::<MonsterRef>("loot_item_1");
    audit_composite::<MonsterRef>("loot_item_2");
    audit_composite::<MonsterRef>("loot_item_3");
    audit_composite::<NPC>("interaction_result_item");
}

fn inspector_combo_emissions(
    desc: &FieldDescriptor,
    value: &str,
    lookups: &HashMap<String, Vec<(String, String)>>,
    combo_state: &combo_box::State<ItemOption>,
    query: &str,
) -> Vec<String> {
    let empty = HashMap::new();
    let element = build_inspector_field(
        desc,
        value.to_string(),
        0,
        lookups,
        None,
        captured_field_changed,
        &empty,
        combo_state,
        captured_spreadsheet,
    );
    filter_select(element, 0, query)
        .into_iter()
        .filter_map(|message| match message {
            Message::Editor(EditorMessage::Weapon(
                crate::editors::weapon::WeaponEditorMessage::FieldChanged(_, _, value),
            )) => Some(value),
            _ => None,
        })
        .collect()
}

fn map_combo_emissions(
    desc: &FieldDescriptor,
    value: &str,
    lookups: &HashMap<String, Vec<(String, String)>>,
    combo_state: &combo_box::State<ItemOption>,
    query: &str,
) -> Vec<String> {
    let element = fields::inspector_field_row(
        desc.label,
        desc.name,
        &desc.kind,
        value,
        0,
        SelectedEntity::Npc(0),
        lookups,
        combo_state,
    );
    filter_select(element, 0, query)
        .into_iter()
        .filter_map(|message| match message {
            Message::Editor(EditorMessage::MapEditor(MapEditorMessage::EntityFieldChanged(
                _,
                _,
                _,
                value,
            ))) => Some(value),
            _ => None,
        })
        .collect()
}

#[test]
fn test_combo_box_filter_narrows_spreadsheet_inspector_options() {
    let desc = descriptor_of::<DrawItem>("item");
    let FieldKind::CompositeItem { lookup_key } = &desc.kind else {
        panic!("item must be a composite field");
    };
    let entries = vec![
        ("1:5".to_string(), "[Weapon] Invented Sword".to_string()),
        ("2:7".to_string(), "[Healing] Invented Herb".to_string()),
        ("255:15".to_string(), "[-]".to_string()),
    ];
    let lookups = HashMap::from([(lookup_key.to_string(), entries.clone())]);
    let combo = combo_options(&entries);
    let contents = HashMap::new();

    let element = build_inspector_field(
        desc,
        "1:5".into(),
        0,
        &lookups,
        None,
        captured_field_changed,
        &contents,
        &combo,
        captured_spreadsheet,
    );
    assert!(
        select_values(element)
            .iter()
            .any(|value| value == "[Weapon] Invented Sword"),
        "the current item must stay visible before filtering"
    );

    assert_eq!(
        inspector_combo_emissions(desc, "1:5", &lookups, &combo, "herb"),
        vec!["2:7"],
        "typing a label fragment must leave only the matching option"
    );
    assert_eq!(
        inspector_combo_emissions(desc, "1:5", &lookups, &combo, "sword"),
        vec!["1:5"],
        "typing the current label must leave only the current option"
    );
    assert_eq!(
        inspector_combo_emissions(desc, "1:5", &lookups, &combo, "nomatch"),
        Vec::<String>::new(),
        "a query with no matching label must offer nothing to select"
    );
}

#[test]
fn test_combo_box_filter_narrows_map_editor_options() {
    let desc = descriptor_of::<DrawItem>("item");
    let FieldKind::CompositeItem { lookup_key } = &desc.kind else {
        panic!("item must be a composite field");
    };
    let entries = vec![
        ("1:5".to_string(), "[Weapon] Invented Sword".to_string()),
        ("2:7".to_string(), "[Healing] Invented Herb".to_string()),
        ("255:15".to_string(), "[-]".to_string()),
    ];
    let lookups = HashMap::from([(lookup_key.to_string(), entries.clone())]);
    let combo = combo_options(&entries);

    let element = fields::inspector_field_row(
        desc.label,
        desc.name,
        &desc.kind,
        "1:5",
        0,
        SelectedEntity::Npc(0),
        &lookups,
        &combo,
    );
    assert!(
        select_values(element)
            .iter()
            .any(|value| value == "[Weapon] Invented Sword"),
        "the current item must stay visible before filtering"
    );

    assert_eq!(
        map_combo_emissions(desc, "1:5", &lookups, &combo, "herb"),
        vec!["2:7"],
        "the map editor combo box must filter on label text"
    );
    assert_eq!(
        map_combo_emissions(desc, "1:5", &lookups, &combo, "sword"),
        vec!["1:5"],
        "filtering to the current label must emit its exact key"
    );
}

#[test]
fn test_lookup_label_collision_emits_each_own_id() {
    let desc = descriptor_of::<MonsterRef>("monster_db_id");
    let FieldKind::Lookup(key) = &desc.kind else {
        panic!("monster_db_id is not a lookup field");
    };
    let lookups = HashMap::from([(
        key.to_string(),
        vec![("7".to_string(), "Unknown (9)".to_string())],
    )]);

    let emitted = |value: &str, offset: isize| -> Vec<String> {
        let empty = HashMap::new();
        let element = build_inspector_field(
            desc,
            value.to_string(),
            0,
            &lookups,
            None,
            captured_field_changed,
            &empty,
            &EMPTY_COMBO,
            captured_spreadsheet,
        );
        activate_select_option(element, 0, offset)
            .into_iter()
            .filter_map(|message| match message {
                Message::Editor(EditorMessage::Weapon(
                    crate::editors::weapon::WeaponEditorMessage::FieldChanged(_, _, value),
                )) => Some(value),
                _ => None,
            })
            .collect()
    };

    // The missing id 9 is selected as a fallback; re-selecting it must emit 9.
    assert_eq!(emitted("9", 0), vec!["9"]);
    // Moving up reaches the real entry whose display collides with the
    // fallback; selecting it must emit its own id 7.
    assert_eq!(emitted("9", -1), vec!["7"]);
}
