use iced::Element;
use iced::widget::{Column, container, scrollable, text};

use crate::editors::save_file_viewer::helpers::{label_row, labeled_input, section_header};
use crate::editors::save_file_viewer::message::SaveFileViewerMessage;
use crate::editors::save_file_viewer::overview_fields::{self, FIELDS};
use crate::editors::save_file_viewer::state::SaveFileViewerState;
use crate::message::{Message, MessageExt};

/// Overview card: read-only character summary (stats are edited in the Stats
/// tab) plus editable identity / position / sprite-path / post-maps fields.
/// Each input binds to the model value and applies every keystroke via
/// `OverviewFieldChanged`; invalid input snaps back to the stored value.
pub fn view<'a>(state: &'a SaveFileViewerState) -> Element<'a, Message> {
    let sf = match state.save_file.as_ref() {
        Some(sf) => sf,
        None => return container(text("No save file loaded")).into(),
    };

    let mut col = Column::new()
        .push(section_header("Character Overview"))
        .push(label_row("Level", sf.character.level.to_string()))
        .push(label_row("Gold", sf.character.gold.to_string()))
        .push(label_row(
            "HP",
            format!("{}/{}", sf.character.hp_current, sf.character.hp_maximum),
        ))
        .push(label_row(
            "MP",
            format!("{}/{}", sf.character.mp_current, sf.character.mp_maximum),
        ))
        .push(text("(stats are edited in the Stats tab)").size(11))
        .spacing(4);

    let groups: &[(&str, &[&str])] = &[
        (
            "Player Identity",
            &[
                "overview:identity:player_name",
                "overview:identity:base_class_id",
                "overview:identity:rank_title",
                "overview:identity:selected_spell_ui_index",
            ],
        ),
        (
            "Position & Spell",
            &[
                "overview:character:character_position_x",
                "overview:character:character_position_y",
                "overview:character:selected_spell_id",
            ],
        ),
        (
            "Sprite Paths",
            &[
                "overview:sprite_path:0",
                "overview:sprite_path:1",
                "overview:sprite_path:2",
                "overview:sprite_path:3",
            ],
        ),
        (
            "Save Metadata",
            &[
                "overview:post_maps:game_version",
                "overview:post_maps:current_allmap_id",
                "overview:post_maps:entrance_row_index",
                "overview:post_maps:avatar_layer_index",
                "overview:post_maps:monster_record_stride",
                "overview:post_maps:npc_record_stride",
                "overview:post_maps:spell_state_stride",
                "overview:post_maps:extra_record_stride",
                "overview:post_maps:journal_block_count",
                "overview:map_ids",
            ],
        ),
    ];

    for (header, fields) in groups {
        col = col.push(section_header(header));
        for field in *fields {
            let Some(label) = FIELDS.iter().find(|(f, _)| f == field).map(|(_, l)| *l) else {
                continue;
            };
            let value = overview_fields::get(sf, field).unwrap_or_default();
            col = col.push(input_row(field, label, &value));
        }
    }

    scrollable(col.spacing(4).padding(16)).into()
}

/// One overview field row: a `text_input` bound to the model value that
/// applies every keystroke via `OverviewFieldChanged`.
fn input_row<'a>(field: &'static str, label: &'static str, value: &str) -> Element<'a, Message> {
    let field_name = field.to_string();
    labeled_input(label, value.to_string(), move |v| {
        Message::save_file_viewer(SaveFileViewerMessage::OverviewFieldChanged {
            field: field_name.clone(),
            value: v,
        })
    })
}
