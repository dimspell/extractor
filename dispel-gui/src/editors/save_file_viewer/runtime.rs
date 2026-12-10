use iced::widget::{Column, Row, button, container, scrollable, text};
use iced::{Element, Fill};

use crate::editors::save_file_viewer::helpers::{labeled_input, section_header};
use crate::editors::save_file_viewer::inspector;
use crate::editors::save_file_viewer::message::{SaveFileViewerMessage, TableKey};
use crate::editors::save_file_viewer::runtime_fields::{self, RUNTIME_FIELDS};
use crate::editors::save_file_viewer::state::{
    PostEventTableKind, RuntimeSubView, SaveFileSection, SaveFileViewerState,
};
use crate::message::Message;
use crate::message::MessageExt;
use crate::style;

/// Runtime section: sub-view tabs (Overview / Waypoints / Camera Shake /
/// Walk Decals). The walk decal tables of the post-events block live here
/// because they are stamped by the player's walk steps. The Overview
/// sub-tab is editable: one `text_input` per runtime scalar (like the Stats
/// section). The Waypoints sub-tab is the waypoint table with the Inspector
/// aside (spreadsheet idiom). The Camera Shake sub-tab edits the post-events
/// screen-shake scalars.
pub fn view<'a>(state: &'a SaveFileViewerState) -> Element<'a, Message> {
    let mut sub_buttons = Row::<Message>::new().spacing(4).padding(iced::Padding {
        top: 8.0,
        right: 8.0,
        bottom: 0.0,
        left: 8.0,
    });
    for sub in RuntimeSubView::all() {
        let is_active = state.runtime_sub_view == *sub;
        let mut btn = button(text(sub.label()).size(12));
        if is_active {
            btn = btn.style(style::active_tab_button);
        } else {
            btn = btn.style(style::tab_button);
        }
        sub_buttons = sub_buttons.push(
            btn.on_press(Message::save_file_viewer(
                SaveFileViewerMessage::SelectRuntimeSubView(*sub),
            ))
            .padding([4, 8]),
        );
    }

    if state.runtime_sub_view == RuntimeSubView::WalkDecals {
        let kinds = PostEventTableKind::home_kinds(SaveFileSection::Runtime);
        let active = state.active_walk_kind;
        let buttons =
            crate::editors::save_file_viewer::post_event_view::kind_buttons(state, kinds, active);
        let body = crate::editors::save_file_viewer::post_event_view::body(state, active);
        return Column::<Message>::new()
            .push(sub_buttons)
            .push(buttons)
            .push(body)
            .into();
    }

    if state.runtime_sub_view == RuntimeSubView::Waypoints {
        return Column::<Message>::new()
            .push(sub_buttons)
            .push(waypoints_view(state))
            .into();
    }

    if state.runtime_sub_view == RuntimeSubView::CameraShake {
        return Column::<Message>::new()
            .push(sub_buttons)
            .push(camera_shake_view(state))
            .into();
    }

    // Overview: the editable runtime scalar field grid.
    Column::<Message>::new()
        .push(sub_buttons)
        .push(overview_content(state))
        .into()
}

/// Waypoints sub-tab body: the waypoint table with the Inspector aside in a
/// pane grid (like `view_spreadsheet`), or the bare table.
fn waypoints_view<'a>(state: &'a SaveFileViewerState) -> Element<'a, Message> {
    let header = section_header(&format!("Waypoints ({})", state.waypoint_cache.len()));
    if state.show_inspector && state.viewer_pane_state.is_some() {
        let grid = crate::editors::save_file_viewer::helpers::table_inspector_pane_grid(
            state,
            waypoint_table,
            move |s| inspector::table_inspector(s, TableKey::Waypoints),
        );
        Column::<Message>::new().push(header).push(grid).into()
    } else {
        Column::<Message>::new()
            .push(header)
            .push(waypoint_table(state))
            .into()
    }
}

/// Field groups of the runtime overview, in display order.
const FIELD_SECTIONS: &[(&str, &[&str])] = &[
    (
        "Item Serials",
        &[
            "event_items_serial",
            "misc_items_serial",
            "edit_items_serial",
            "weapon_items_serial",
            "heal_items_serial",
        ],
    ),
    (
        "Path & Movement",
        &[
            "animation_mode",
            "waypoint_index",
            "waypoint_count",
            "move_requested",
            "click_target_x",
            "click_target_y",
            "store_ui_input_gate",
        ],
    ),
    (
        "Teleport & Warp",
        &[
            "spell_targeting_latch",
            "warp_armed",
            "warp_execute",
            "status_form_sprite_id",
            "teleport_target_x",
            "teleport_target_y",
            "destination_map_id",
        ],
    ),
    (
        "Scripted Move & Titles",
        &[
            "scripted_move_halt_at_arrival",
            "scripted_move_mode",
            "title_tier",
            "self_target_latch",
            "title_attack_bonus",
            "title_defense_bonus",
            "title_accuracy_bonus",
            "title_dodge_bonus",
            "title_magic_bonus",
        ],
    ),
    (
        "Interaction & Latches",
        &[
            "inventory_instance_id_next",
            "ceremony_lock",
            "freeze_latch",
        ],
    ),
    (
        "Action & Animation",
        &[
            "entity_action_state",
            "animation_step_index",
            "animation_step_limit",
        ],
    ),
    (
        "Position & Scratch",
        &[
            "screen_anchor_x",
            "screen_anchor_y",
            "pathfinding_scratch_a",
            "pathfinding_scratch_b",
            "reserved_500",
        ],
    ),
];

/// Camera Shake sub-tab body: the post-events screen-shake scalars, edited
/// per keystroke (same idiom as the Overview fields).
fn camera_shake_view<'a>(state: &'a SaveFileViewerState) -> Element<'a, Message> {
    use crate::editors::save_file_viewer::post_event_fields;

    let Some(save) = state.save_file.as_ref() else {
        return container(text("No save file loaded"))
            .width(Fill)
            .height(Fill)
            .padding(16)
            .into();
    };
    let mut body = Column::<Message>::new()
        .push(section_header("Camera Shake"))
        .spacing(4)
        .padding(12);
    for (name, label) in post_event_fields::SCALAR_FIELDS {
        let value = post_event_fields::get_scalar(&save.post_events, name).unwrap_or_default();
        let field = name.to_string();
        body = body.push(labeled_input(*label, value, move |v| {
            Message::save_file_viewer(SaveFileViewerMessage::PostEventScalarChanged {
                field: field.clone(),
                value: v,
            })
        }));
    }
    scrollable(body).height(Fill).into()
}

/// The Overview body: the editable scalar field grid.
fn overview_content<'a>(state: &'a SaveFileViewerState) -> Element<'a, Message> {
    let Some(save) = state.save_file.as_ref() else {
        return container(text("Character runtime data is unavailable"))
            .width(Fill)
            .height(Fill)
            .padding(16)
            .into();
    };

    let mut body = Column::<Message>::new().spacing(8).padding(12);
    for (header, fields) in FIELD_SECTIONS {
        let pairs: Vec<(&'static str, &'static str, String)> = fields
            .iter()
            .filter_map(|name| {
                let label = RUNTIME_FIELDS
                    .iter()
                    .find(|(n, _)| n == name)
                    .map(|(_, l)| *l)?;
                let value = runtime_fields::get_runtime_field(&save.character_state, name)?;
                Some((*name, label, value))
            })
            .collect();
        body = body.push(section_header(header)).push(grid_block(&pairs));
    }

    scrollable(body).height(Fill).into()
}

/// 2-column grid of editable runtime fields, like the Stats section.
fn grid_block<'a>(pairs: &[(&'static str, &'static str, String)]) -> Element<'a, Message> {
    let mut col_a: Vec<Element<'a, Message>> = Vec::new();
    let mut col_b: Vec<Element<'a, Message>> = Vec::new();
    for (i, (field, label, value)) in pairs.iter().enumerate() {
        let entry = cell_row(field, label, value);
        if i % 2 == 0 {
            col_a.push(entry);
        } else {
            col_b.push(entry);
        }
    }
    Row::new()
        .push(Column::new().spacing(4).width(Fill).extend(col_a))
        .push(Column::new().spacing(4).width(Fill).extend(col_b))
        .spacing(32)
        .into()
}

/// One runtime field row: a `text_input` bound to the model value that
/// applies every keystroke via `RuntimeFieldChanged` (invalid input snaps
/// back to the stored value).
fn cell_row<'a>(field: &'static str, label: &'static str, value: &str) -> Element<'a, Message> {
    let field_name = field.to_string();
    labeled_input(label, value.to_string(), move |v| {
        Message::save_file_viewer(SaveFileViewerMessage::RuntimeFieldChanged {
            field: field_name.clone(),
            value: v,
        })
    })
}

/// The waypoint table of the Runtime → Waypoints sub-tab.
fn waypoint_table<'a>(state: &'a SaveFileViewerState) -> Element<'a, Message> {
    crate::editors::save_file_viewer::helpers::build_table(
        state,
        TableKey::Waypoints,
        crate::components::filter::FilterBarExtras::default(),
        iced::Length::Fixed(220.0),
    )
}
