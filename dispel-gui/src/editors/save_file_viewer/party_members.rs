use crate::editors::save_file_viewer::helpers::section_header;
use crate::editors::save_file_viewer::inspector;
use crate::editors::save_file_viewer::message::{SaveFileViewerMessage, TableKey};
use crate::editors::save_file_viewer::state::{
    PartySubView, PostEventTableKind, SaveFileSection, SaveFileViewerState,
};
use crate::message::{Message, MessageExt};
use crate::style;
use iced::Element;
use iced::widget::{Column, Row, button, container, text};

/// Party Members section: sub-view switcher (Members / Companions). The
/// Members sub-view is a spreadsheet table of the recruited members (one row
/// each) with the Inspector aside editing the selected member's fields; the
/// Companions sub-view hosts the world-presence / dismissed-progression
/// tables of the post-events block (party state).
pub fn view<'a>(state: &'a SaveFileViewerState) -> Element<'a, Message> {
    // Sub-view buttons: Members table vs. companion tables.
    let mut sub_buttons = Row::<Message>::new().spacing(4).padding(iced::Padding {
        top: 8.0,
        right: 8.0,
        bottom: 0.0,
        left: 8.0,
    });
    for sub in PartySubView::all() {
        let is_active = state.party_sub_view == *sub;
        let mut btn = button(text(sub.label()).size(12));
        if is_active {
            btn = btn.style(style::active_tab_button);
        } else {
            btn = btn.style(style::tab_button);
        }
        sub_buttons = sub_buttons.push(
            btn.on_press(Message::save_file_viewer(
                SaveFileViewerMessage::SelectPartySubView(*sub),
            ))
            .padding([4, 8]),
        );
    }

    if state.party_sub_view == PartySubView::Companions {
        let kinds = PostEventTableKind::home_kinds(SaveFileSection::PartyMembers);
        let active = state.active_companion_kind;
        let buttons =
            crate::editors::save_file_viewer::post_event_view::kind_buttons(state, kinds, active);
        let body = crate::editors::save_file_viewer::post_event_view::body(state, active);
        return Column::<Message>::new()
            .push(sub_buttons)
            .push(buttons)
            .push(body)
            .into();
    }

    Column::<Message>::new()
        .push(sub_buttons)
        .push(members_view(state))
        .into()
}

/// Members sub-view: the members table (with the Inspector aside when a row
/// is selected).
fn members_view<'a>(state: &'a SaveFileViewerState) -> Element<'a, Message> {
    let header = section_header("Party Members");

    if state.party_display_cache.is_empty() {
        return Column::<Message>::new()
            .push(header)
            .push(container(text("(no party members)")).padding(16))
            .into();
    }

    let body = if state.show_inspector && state.viewer_pane_state.is_some() {
        crate::editors::save_file_viewer::helpers::table_inspector_pane_grid(
            state,
            member_table,
            move |s| inspector::table_inspector(s, TableKey::PartyMembers),
        )
    } else {
        member_table(state)
    };
    Column::<Message>::new().push(header).push(body).into()
}

/// The party members table with its filter bar.
fn member_table<'a>(state: &'a SaveFileViewerState) -> Element<'a, Message> {
    crate::editors::save_file_viewer::helpers::build_table(
        state,
        TableKey::PartyMembers,
        crate::components::filter::FilterBarExtras::default(),
        iced::Fill,
    )
}
