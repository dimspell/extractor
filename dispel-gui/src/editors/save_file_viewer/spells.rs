use iced::widget::{Column, Row, container, text, text_input};
use iced::{Element, Fill};

use crate::editors::save_file_viewer::inspector;
use crate::editors::save_file_viewer::message::{SaveFileViewerMessage, TableKey};
use crate::editors::save_file_viewer::state::SaveFileViewerState;
use crate::message::{Message, MessageExt};

/// Spells section: the learned-spells table (one row per spell slot,
/// slot = spell id − 1) with the inspector aside on row select.
pub fn view<'a>(state: &'a SaveFileViewerState) -> Element<'a, Message> {
    if state.save_file.is_none() {
        return container(text("No save file loaded"))
            .width(Fill)
            .height(Fill)
            .padding(16)
            .into();
    }
    if state.spells_cache.is_empty() {
        return container(text("No spells"))
            .width(Fill)
            .height(Fill)
            .padding(16)
            .into();
    }

    // Selected-spell UI index input (spell-bar position) above the
    // table, applied per keystroke.
    let mut header = Row::<Message>::new().spacing(12).padding([8, 8]);
    if let Some(save) = state.save_file.as_ref() {
        let value =
            crate::editors::save_file_viewer::spell_fields::get_ui_index(&save.character_identity);
        header = header
            .push(text("Selected spell (UI index)").size(12))
            .push(
                text_input("", value)
                    .on_input(|v| {
                        Message::save_file_viewer(
                            SaveFileViewerMessage::SelectedSpellUiIndexChanged { value: v },
                        )
                    })
                    .padding(4)
                    .size(12)
                    .width(iced::Length::Fixed(110.0)),
            );
    }

    let body: Element<'a, Message> = if state.show_inspector && state.viewer_pane_state.is_some() {
        pane_grid_view(state)
    } else {
        spells_table(state)
    };

    Column::<Message>::new().push(header).push(body).into()
}

/// Table | Inspector pane grid, wired like `view_spreadsheet`.
fn pane_grid_view<'a>(state: &'a SaveFileViewerState) -> Element<'a, Message> {
    crate::editors::save_file_viewer::helpers::table_inspector_pane_grid(
        state,
        |s| spells_table(s),
        move |s| inspector::table_inspector(s, TableKey::Spells),
    )
}

/// The learned-spells table with its filter bar.
fn spells_table<'a>(state: &'a SaveFileViewerState) -> Element<'a, Message> {
    crate::editors::save_file_viewer::helpers::build_table(
        state,
        TableKey::Spells,
        crate::components::filter::FilterBarExtras::default(),
        iced::Fill,
    )
}
