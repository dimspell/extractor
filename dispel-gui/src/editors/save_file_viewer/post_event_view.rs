//! Shared rendering for the `post_events` tables (walk decal tracks and
//! companion tables), hosted by their domain section: Runtime (walk
//! decals) and Party Members (companions). Table + inspector-aside pane
//! grid, like `view_spreadsheet`.

use iced::Element;
use iced::widget::{Row, button, text};

use crate::editors::save_file_viewer::inspector;
use crate::editors::save_file_viewer::message::SaveFileViewerMessage;
use crate::editors::save_file_viewer::state::{PostEventTableKind, SaveFileViewerState};
use crate::message::{Message, MessageExt};
use crate::style;

/// Row of kind buttons for the post-event tables of one home section.
pub fn kind_buttons<'a>(
    state: &'a SaveFileViewerState,
    kinds: &[PostEventTableKind],
    active: PostEventTableKind,
) -> Row<'a, Message> {
    let mut buttons = Row::<Message>::new().spacing(4).padding(8);
    for kind in kinds {
        let is_active = active == *kind;
        let count = state
            .save_file
            .as_ref()
            .map(|save| {
                crate::editors::save_file_viewer::post_event_fields::table_row_count(
                    &save.post_events,
                    *kind,
                )
            })
            .unwrap_or(0);
        let label = format!("{} ({})", kind.label(), count);
        let mut btn = button(text(label).size(12));
        if is_active {
            btn = btn.style(style::active_tab_button);
        } else {
            btn = btn.style(style::tab_button);
        }
        buttons = buttons.push(
            btn.on_press(Message::save_file_viewer(
                SaveFileViewerMessage::SelectPostEventKind(*kind),
            ))
            .padding([4, 8]),
        );
    }
    buttons
}

/// Table alone, or Table | Inspector pane grid for one post-event table.
pub fn body<'a>(state: &'a SaveFileViewerState, kind: PostEventTableKind) -> Element<'a, Message> {
    if state.show_inspector && state.viewer_pane_state.is_some() {
        crate::editors::save_file_viewer::helpers::table_inspector_pane_grid(
            state,
            move |s| table(s, kind),
            move |s| inspector::table_inspector(s, kind.table_key()),
        )
    } else {
        table(state, kind)
    }
}

/// TableWidget for one post-event table, wired like the other viewer tables.
pub fn table<'a>(
    state: &'a SaveFileViewerState,
    kind: crate::editors::save_file_viewer::state::PostEventTableKind,
) -> Element<'a, Message> {
    crate::editors::save_file_viewer::helpers::build_table(
        state,
        kind.table_key(),
        crate::components::filter::FilterBarExtras::default(),
        iced::Fill,
    )
}
