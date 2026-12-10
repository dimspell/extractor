use iced::widget::{container, text};
use iced::{Element, Fill};

use crate::components::filter::{self, ColumnFilterAction};
use crate::editors::save_file_viewer::inspector;
use crate::editors::save_file_viewer::message::{SaveFileViewerMessage, TableKey};
use crate::editors::save_file_viewer::state::SaveFileViewerState;
use crate::message::Message;
use crate::message::MessageExt;
use gui_widgets::components::modal;

/// Events section: the event script table (with the Inspector aside when a
/// row is selected). The former session sub-view (screen-shake scalars)
/// moved to Runtime → Camera Shake.
pub fn view<'a>(state: &'a SaveFileViewerState) -> Element<'a, Message> {
    let n = state.events_filtered_indices.len();
    if n == 0 {
        return container(text("No events"))
            .width(Fill)
            .height(Fill)
            .padding(16)
            .into();
    }

    // Table alone, or table + inspector aside in a pane grid (the same
    // layout as the standard spreadsheet editors).
    let body: Element<'a, Message> = if state.show_inspector && state.viewer_pane_state.is_some() {
        scripts_pane_grid(state)
    } else {
        scripts_content(state)
    };

    if let Some(col) = filter_active_column(state) {
        let filter_msg_fn = move |action: ColumnFilterAction| {
            Message::save_file_viewer(SaveFileViewerMessage::TableFilter {
                key: TableKey::Events,
                action: action.into(),
            })
        };
        let modal_content = filter::build_column_filter_modal(
            col,
            &state.events_table_state.filter.column_filter_search,
            &state.events_table_state.filter.column_filter_options,
            &state.events_table_state.filter.column_filters,
            filter_msg_fn,
        );
        modal::modal(
            body,
            modal_content,
            move || filter_msg_fn(ColumnFilterAction::CloseColumnFilterModal),
            0.5,
        )
    } else {
        body
    }
}

fn filter_active_column(state: &SaveFileViewerState) -> Option<usize> {
    state.events_table_state.filter.active_column_filter
}

/// Table | Inspector pane grid for the events script table, wired like
/// `view_spreadsheet`.
fn scripts_pane_grid<'a>(state: &'a SaveFileViewerState) -> Element<'a, Message> {
    crate::editors::save_file_viewer::helpers::table_inspector_pane_grid(
        state,
        |s| scripts_content(s),
        move |s| inspector::table_inspector(s, TableKey::Events),
    )
}

/// The events script table with its filter bar.
fn scripts_content<'a>(state: &'a SaveFileViewerState) -> Element<'a, Message> {
    crate::editors::save_file_viewer::helpers::build_table(
        state,
        TableKey::Events,
        crate::components::filter::FilterBarExtras::default(),
        iced::Fill,
    )
}
