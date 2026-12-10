use iced::Element;
use iced::widget::{Column, Row, button, container, scrollable, text};
use iced::{Fill, Length};

use crate::editors::save_file_viewer::helpers::{labeled_input, section_header};
use crate::editors::save_file_viewer::inspector;
use crate::editors::save_file_viewer::journal_header_fields::{self, HEADER_FIELDS};
use crate::editors::save_file_viewer::message::{SaveFileViewerMessage, TableKey};
use crate::editors::save_file_viewer::state::{JournalSection, SaveFileViewerState};
use crate::message::Message;
use crate::message::MessageExt;
use crate::style;

/// Journal section: tab row (Header / Main / Side / Trade). The Header tab
/// edits the 42-byte journal header with one input per field; the section
/// tabs show the entry table with the Inspector aside for the selected row.
pub fn view<'a>(state: &'a SaveFileViewerState) -> Element<'a, Message> {
    let mut tab_bar = Row::<Message>::new().spacing(4).padding(8);

    let mut header_btn = button(text("Header").size(13));
    if state.journal_show_header {
        header_btn = header_btn.style(style::active_tab_button);
    } else {
        header_btn = header_btn.style(style::tab_button);
    }
    tab_bar = tab_bar.push(
        header_btn
            .on_press(Message::save_file_viewer(
                SaveFileViewerMessage::ShowJournalHeader,
            ))
            .padding([4, 12]),
    );

    let sections = [
        (JournalSection::Main, "Main"),
        (JournalSection::Side, "Side"),
        (JournalSection::Trade, "Trade"),
    ];
    for (section, label) in &sections {
        let is_active = !state.journal_show_header && *section == state.journal_section;
        let mut btn = button(text(*label).size(13));
        if is_active {
            btn = btn.style(style::active_tab_button);
        } else {
            btn = btn.style(style::tab_button);
        }
        tab_bar = tab_bar.push(
            btn.on_press(Message::save_file_viewer(
                SaveFileViewerMessage::SelectJournalSection(*section),
            ))
            .padding([4, 12]),
        );
    }

    let body: Element<'a, Message> = if state.journal_show_header {
        header_view(state)
    } else {
        // Table alone, or table + inspector aside in a pane grid (the same
        // layout as the standard spreadsheet editors).
        let section = state.journal_section;
        if state.show_inspector && state.viewer_pane_state.is_some() {
            journal_pane_grid(state, section)
        } else {
            journal_table(state, section)
        }
    };

    Column::<Message>::new().push(tab_bar).push(body).into()
}

/// Header tab: one editable input per journal-header field, applied per
/// keystroke (invalid input snaps back to the stored value).
fn header_view<'a>(state: &'a SaveFileViewerState) -> Element<'a, Message> {
    let Some(save) = state.save_file.as_ref() else {
        return container(text("No journal data loaded"))
            .width(Fill)
            .height(Fill)
            .padding(16)
            .into();
    };
    let header = &save.journal.header;

    let mut body = Column::new()
        .push(section_header("Journal Header"))
        .spacing(4)
        .padding(12);

    for (field, label) in HEADER_FIELDS {
        let value = journal_header_fields::get(header, field).unwrap_or_default();
        let field_name = field.to_string();
        body = body.push(labeled_input(*label, value, move |v| {
            Message::save_file_viewer(SaveFileViewerMessage::JournalHeaderFieldChanged {
                field: field_name.clone(),
                value: v,
            })
        }));
    }

    scrollable(body).height(Fill).into()
}

/// Table | Inspector pane grid for the active journal sub-section, wired
/// like `view_spreadsheet`.
fn journal_pane_grid<'a>(
    state: &'a SaveFileViewerState,
    section: JournalSection,
) -> Element<'a, Message> {
    crate::editors::save_file_viewer::helpers::table_inspector_pane_grid(
        state,
        move |s| journal_table(s, section),
        move |s| inspector::table_inspector(s, TableKey::Journal(section)),
    )
}

/// The journal table of one sub-section with its filter bar.
fn journal_table<'a>(
    state: &'a SaveFileViewerState,
    section: JournalSection,
) -> Element<'a, Message> {
    crate::editors::save_file_viewer::helpers::build_table(
        state,
        TableKey::Journal(section),
        crate::components::filter::FilterBarExtras::default(),
        Length::Fill,
    )
}
