use iced::widget::{Column, Row, container, scrollable, text};
use iced::{Element, Fill};

use crate::editors::save_file_viewer::SaveFileViewerMessage;
use crate::editors::save_file_viewer::edit_fields::{self, STAT_FIELDS};
use crate::editors::save_file_viewer::helpers::{labeled_input, section_header};
use crate::editors::save_file_viewer::state::SaveFileViewerState;
use crate::message::{Message, MessageExt};

/// 2-column grid of the editable character-stat fields.
pub fn view<'a>(state: &'a SaveFileViewerState) -> Element<'a, Message> {
    let sf = match state.save_file.as_ref() {
        Some(sf) => sf,
        None => return container(text("No save file loaded")).into(),
    };

    let sections: &[(&str, &[&str])] = &[
        (
            "Core Attributes",
            &[
                "strength",
                "agility",
                "wisdom",
                "constitution",
                "karma",
                "hp_current",
                "hp_maximum",
                "mp_current",
                "mp_maximum",
                "experience",
                "level",
                "unspent_stat_points",
                "gold",
            ],
        ),
        (
            "Combat Stats",
            &[
                "offense",
                "defense",
                "dodge_rate",
                "hit_rate",
                "magic_power",
                "attack_modifier",
            ],
        ),
        (
            "Skills",
            &[
                "swords_proficiency_seed",
                "axes_proficiency_seed",
                "bows_proficiency_seed",
                "polearms_proficiency_seed",
                "wizardry_proficiency_seed",
            ],
        ),
        (
            "Weapon Skills",
            &[
                "swords_level",
                "swords_experience",
                "axes_level",
                "axes_experience",
                "archery_level",
                "archery_experience",
                "polearm_level",
                "polearm_experience",
                "magic_level",
                "magic_experience",
                "holy_magic_level",
                "holy_magic_experience",
                "dark_magic_level",
                "dark_magic_experience",
            ],
        ),
    ];

    let mut col = Column::new();
    for (header, fields) in sections {
        let pairs: Vec<(&'static str, &'static str, String)> = fields
            .iter()
            .filter_map(|name| {
                let label = STAT_FIELDS
                    .iter()
                    .find(|(n, _)| n == name)
                    .map(|(_, l)| *l)?;
                let value = edit_fields::get_stat_field(&sf.character, name)?;
                Some((*name, label, value))
            })
            .collect();
        col = col.push(section_header(header)).push(grid_block(&pairs));
    }

    scrollable(col.spacing(8).padding(16)).into()
}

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

/// One stat row: a `text_input` bound to the model value that applies every
/// keystroke via `StatFieldChanged` (the standard spreadsheet idiom — no
/// separate commit step; invalid input snaps back to the stored value).
fn cell_row<'a>(field: &'static str, label: &'static str, value: &str) -> Element<'a, Message> {
    let field_name = field.to_string();
    labeled_input(label, value.to_string(), move |v| {
        Message::save_file_viewer(SaveFileViewerMessage::StatFieldChanged {
            field: field_name.clone(),
            value: v,
        })
    })
}
