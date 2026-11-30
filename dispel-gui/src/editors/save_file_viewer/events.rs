use iced::mouse::Interaction;
use iced::widget::{container, mouse_area, text};
use iced::{Element, Fill};

use crate::components::filter::{self, ColumnFilterAction, FilterBarExtras, GlobalFilterMode};
use crate::editors::save_file_viewer::message::{
    SaveFileViewerMessage, TableFilterAction, TableKey,
};
use crate::editors::save_file_viewer::state::{SaveFileViewerState, events_default_columns};
use crate::message::Message;
use crate::message::MessageExt;
use gui_widgets::components::modal;
use gui_widgets::{RowFlags, TableWidget};

use crate::editors::save_file_viewer::helpers::{label_row, read_only_table, section_header};
use crate::editors::save_file_viewer::state::EventsSubView;
use crate::style;

/// Render the decoded session state under Events.
fn session_view<'a>(state: &'a SaveFileViewerState) -> Element<'a, Message> {
    use iced::widget::{Column, scrollable};

    let Some(save) = state.save_file.as_ref() else {
        return container(text("No session state loaded"))
            .width(Fill)
            .padding(16)
            .into();
    };
    let events = &save.post_events;
    let mut body = Column::<Message>::new()
        .push(section_header("Events Session State"))
        .push(label_row(
            "Shake",
            format!(
                "active {} · frames {}",
                events.shake_active, events.shake_frames_remaining
            ),
        ))
        .push(section_header("Walk Milestones"))
        .push(read_only_table(
            &state.walk_milestone_cache,
            &state.walk_milestone_indices,
            crate::editors::save_file_viewer::state::walk_milestone_columns(),
            state.paragraph_cache.clone(),
        ))
        .push(section_header("Walk Completions"))
        .push(read_only_table(
            &state.walk_completion_cache,
            &state.walk_completion_indices,
            crate::editors::save_file_viewer::state::walk_completion_columns(),
            state.paragraph_cache.clone(),
        ))
        .push(section_header("Companion Status"))
        .spacing(4)
        .padding(12);

    for (index, value) in events
        .recruitable_companion_world_presence
        .iter()
        .enumerate()
    {
        body = body.push(label_row(
            format!("Companion {}", index + 1),
            value.to_string(),
        ));
    }
    scrollable(body).height(Fill).into()
}

/// Events section: sub-tabs plus either the session view or the script table.
pub fn view<'a>(state: &'a SaveFileViewerState) -> Element<'a, Message> {
    let sub_buttons = iced::widget::Row::new()
        .push({
            let mut btn = iced::widget::button(text("Scripts").size(12));
            if state.events_sub_view == EventsSubView::Scripts {
                btn = btn.style(style::active_tab_button);
            } else {
                btn = btn.style(style::tab_button);
            }
            btn.on_press(Message::save_file_viewer(
                SaveFileViewerMessage::SelectEventsSubView(EventsSubView::Scripts),
            ))
            .padding([4, 8])
        })
        .push({
            let mut btn = iced::widget::button(text("Session").size(12));
            if state.events_sub_view == EventsSubView::Session {
                btn = btn.style(style::active_tab_button);
            } else {
                btn = btn.style(style::tab_button);
            }
            btn.on_press(Message::save_file_viewer(
                SaveFileViewerMessage::SelectEventsSubView(EventsSubView::Session),
            ))
            .padding([4, 8])
        })
        .spacing(4)
        .padding(8);

    if state.events_sub_view == EventsSubView::Session {
        return iced::widget::Column::new()
            .push(sub_buttons)
            .push(session_view(state))
            .into();
    }

    let n = state.events_filtered_indices.len();
    if n == 0 {
        return container(text("No events"))
            .width(Fill)
            .height(Fill)
            .padding(16)
            .into();
    }

    let ts = &state.events_table_state;
    let paragraph_cache = state.paragraph_cache.clone();
    let is_resizing = state.resizing.as_ref().is_some_and(|d| {
        matches!(
            d.key,
            crate::editors::save_file_viewer::message::TableKey::Events
        )
    });
    let filter = &ts.filter;
    let key = TableKey::Events;
    let msg_fn = move |action: TableFilterAction| {
        Message::save_file_viewer(SaveFileViewerMessage::TableFilter { key, action })
    };
    let filter_msg_fn = move |action: ColumnFilterAction| msg_fn(action.into());

    // Build columns from the default layout, then apply the per-table width
    // overrides, active sort state, and column-filter badges.
    let mut columns = events_default_columns();
    for (c, w) in columns.iter_mut().zip(&ts.column_widths) {
        c.width_px = *w;
    }
    for (c, has) in columns
        .iter_mut()
        .enumerate()
        .map(|(i, c)| (c, filter.column_filters.contains_key(&i)))
    {
        c.has_filter = has;
    }
    if let Some(sc) = ts.sort_column
        && let Some(c) = columns.get_mut(sc)
    {
        c.sort = Some(ts.sort_ascending);
    }

    let selected = ts.selected_orig;
    let highlighted = &filter.highlighted_indices;
    let is_highlight = filter.filter_mode == GlobalFilterMode::Highlight;
    let current_highlight = filter.current_highlight_orig_idx();
    let row_flags = move |visible_idx: usize| -> RowFlags {
        let orig = state.events_filtered_indices.get(visible_idx).copied();
        RowFlags {
            selected: orig == selected,
            highlighted: is_highlight && orig.map(|o| highlighted.contains(&o)).unwrap_or(false),
            current_highlight: is_highlight && orig == current_highlight,
        }
    };

    let table = TableWidget::new(
        &state.events_display_cache,
        &state.events_filtered_indices,
        columns,
        0.0, // no separate id col
        row_flags,
        22.0,
        paragraph_cache.clone(),
    )
    .table_state(&ts.table_state)
    .on_select(|visible_idx| {
        Message::save_file_viewer(SaveFileViewerMessage::EventsTableSelect { visible_idx })
    })
    .on_sort(|col| Message::save_file_viewer(SaveFileViewerMessage::EventsTableSort { col }))
    .on_start_resize(|col| {
        Message::save_file_viewer(SaveFileViewerMessage::EventsTableStartResize { col })
    })
    .on_reset_column_width(|col| {
        Message::save_file_viewer(SaveFileViewerMessage::EventsTableResetColumnWidth { col })
    })
    .on_scroll(|x, y, vh| {
        Message::save_file_viewer(SaveFileViewerMessage::EventsTableScroll {
            x,
            y,
            viewport_height: vh,
        })
    })
    .on_open_filter(move |col| msg_fn(TableFilterAction::OpenColumnFilter(col)))
    .on_clear_filter(move |col| msg_fn(TableFilterAction::ClearColumnFilter(col)))
    .on_quick_filter(move |col, value| msg_fn(TableFilterAction::QuickFilter(col, value)))
    .on_next_highlight(move || msg_fn(TableFilterAction::NextHighlight))
    .on_prev_highlight(move || msg_fn(TableFilterAction::PrevHighlight));

    // While resizing this table, capture cursor moves / release across the
    // whole table area so the drag isn't interrupted by the inner widget.
    let table_element: Element<'a, Message> = if is_resizing {
        mouse_area(table)
            .on_move(|p| Message::save_file_viewer(SaveFileViewerMessage::TableResizeCursor(p.x)))
            .on_release(Message::save_file_viewer(
                SaveFileViewerMessage::TableEndResize,
            ))
            .interaction(Interaction::ResizingHorizontally)
            .into()
    } else {
        table.into()
    };

    let filter_bar = filter::build_filter_bar(
        filter.filter_mode,
        &filter.filter_query,
        filter.is_active(),
        &filter.highlighted_indices,
        filter.current_highlight_pos,
        state.events_display_cache.len(),
        state.events_filtered_indices.len(),
        filter_msg_fn,
        FilterBarExtras {
            export_csv: Some(Message::save_file_viewer(SaveFileViewerMessage::ExportCsv(
                TableKey::Events,
            ))),
            ..FilterBarExtras::default()
        },
    );

    let content = iced::widget::column![filter_bar, table_element].spacing(8);

    let with_tabs = iced::widget::Column::new().push(sub_buttons).push(content);
    if let Some(col) = filter.active_column_filter {
        let modal_content = filter::build_column_filter_modal(
            col,
            &filter.column_filter_search,
            &filter.column_filter_options,
            &filter.column_filters,
            filter_msg_fn,
        );
        modal::modal(
            with_tabs,
            modal_content,
            move || filter_msg_fn(ColumnFilterAction::CloseColumnFilterModal),
            0.5,
        )
    } else {
        with_tabs.into()
    }
}
