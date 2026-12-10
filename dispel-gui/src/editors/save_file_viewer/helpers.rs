//! Shared UI helpers for the save file viewer sections.

use iced::mouse::Interaction;
use iced::widget::{Column, Row, container, mouse_area, pane_grid, text, text_input};
use iced::{Element, Fill, Length};

use crate::components::filter::{self, ColumnFilterAction, FilterBarExtras, GlobalFilterMode};
use crate::editors::save_file_viewer::message::{
    SaveFileViewerMessage, TableFilterAction, TableKey,
};
use crate::editors::save_file_viewer::state::{
    SaveFileViewerState, ViewerPaneContent, columns_for_key,
};
use crate::editors::save_file_viewer::update::filter::{table_rows_indices_ref, table_state_ref};
use crate::message::{Message, MessageExt};
use gui_widgets::components::modal;
use gui_widgets::{RowFlags, TableWidget};

/// Section header label (e.g. "Core Attributes", "Combat Stats").
pub fn section_header(label: &str) -> Element<'static, Message> {
    container(text(label.to_string()).size(16))
        .padding([8, 0])
        .width(Fill)
        .into()
}

/// A key-value row with fixed-width label.
pub fn label_row(key: impl Into<String>, value: impl Into<String>) -> Element<'static, Message> {
    Row::new()
        .push(text(key.into()).width(150))
        .push(text(value.into()))
        .spacing(8)
        .into()
}

/// One labeled edit row: fixed-width label + `text_input` applying every
/// keystroke through `on_input` (the per-keystroke idiom shared by all
/// editable sections).
pub fn labeled_input<'a>(
    label: impl Into<String>,
    value: String,
    on_input: impl Fn(String) -> Message + 'a,
) -> Element<'a, Message> {
    Row::new()
        .push(text(label.into()).width(200))
        .push(text_input("", value).on_input(on_input).padding(4).size(12))
        .spacing(8)
        .into()
}

/// Table | Inspector pane grid wired like `view_spreadsheet`: the Table pane
/// renders `table`, the Inspector pane renders `inspector`, and the shared
/// pane state / click / resize messages are handled here.
pub fn table_inspector_pane_grid<'a>(
    state: &'a SaveFileViewerState,
    table: impl Fn(&'a SaveFileViewerState) -> Element<'a, Message> + 'a,
    inspector: impl Fn(&'a SaveFileViewerState) -> Element<'a, Message> + 'a,
) -> Element<'a, Message> {
    let Some(ps) = &state.viewer_pane_state else {
        return table(state);
    };
    let pg = pane_grid::PaneGrid::new(ps, move |_id, pane, _maximized| {
        let content: Element<'a, Message> = match pane {
            ViewerPaneContent::Table => table(state),
            ViewerPaneContent::Inspector => inspector(state),
        };
        pane_grid::Content::new(content)
    })
    .on_click(|pane| Message::save_file_viewer(SaveFileViewerMessage::ViewerPaneClicked(pane)))
    .on_resize(4, |event| {
        Message::save_file_viewer(SaveFileViewerMessage::ViewerPaneResized(event))
    })
    .width(Fill)
    .height(Fill);
    pg.into()
}

/// Placeholder shown when a table has no rows to display.
fn empty_table<'a>() -> Element<'a, Message> {
    container(text("(empty)"))
        .width(Fill)
        .height(Fill)
        .padding(16)
        .into()
}

/// Build one of the viewer's spreadsheet tables, fully wired from its
/// `TableKey`: filter bar (CSV export always wired; `bar_extras` carries
/// optional add/remove buttons), row select / sort / resize / scroll,
/// highlight row flags, resize-drag capture, and the column-filter modal.
/// Every viewer table uses this so all of them behave identically.
pub fn build_table<'a>(
    state: &'a SaveFileViewerState,
    key: TableKey,
    bar_extras: FilterBarExtras,
    height: Length,
) -> Element<'a, Message> {
    let ts = table_state_ref(state, key);
    let is_resizing = state.resizing.as_ref().is_some_and(|d| d.key == key);

    // Columns from the key's default layout, with the per-table width
    // overrides, active sort state, and column-filter badges applied.
    let mut columns = columns_for_key(key);
    if let Some(ts) = ts {
        for (c, w) in columns.iter_mut().zip(&ts.column_widths) {
            c.width_px = *w;
        }
        if let Some(sc) = ts.sort_column
            && let Some(c) = columns.get_mut(sc)
        {
            c.sort = Some(ts.sort_ascending);
        }
        for (i, c) in columns.iter_mut().enumerate() {
            c.has_filter = ts.filter.column_filters.contains_key(&i);
        }
    }

    let Some((rows, indices)) = table_rows_indices_ref(state, key) else {
        return empty_table();
    };
    if rows.is_empty() {
        return empty_table();
    }

    let selected = ts.and_then(|t| t.selected_orig);
    let (is_highlight, highlighted, current_highlight) = match ts {
        Some(ts) => {
            let f = &ts.filter;
            (
                f.filter_mode == GlobalFilterMode::Highlight,
                Some(&f.highlighted_indices),
                f.current_highlight_orig_idx(),
            )
        }
        None => (false, None, None),
    };
    let row_flags = move |visible_idx: usize| -> RowFlags {
        let orig = indices.get(visible_idx).copied();
        RowFlags {
            selected: orig == selected,
            highlighted: is_highlight
                && orig
                    .map(|o| highlighted.map(|h| h.contains(&o)).unwrap_or(false))
                    .unwrap_or(false),
            current_highlight: is_highlight && orig == current_highlight,
        }
    };

    let msg_fn = move |action: TableFilterAction| {
        Message::save_file_viewer(SaveFileViewerMessage::TableFilter { key, action })
    };
    let filter_msg_fn = move |action: ColumnFilterAction| msg_fn(action.into());

    let mut table = TableWidget::new(
        rows,
        indices,
        columns,
        0.0, // no separate id column
        row_flags,
        22.0,
        state.paragraph_cache.clone(),
    )
    .on_select(move |visible_idx| {
        Message::save_file_viewer(SaveFileViewerMessage::TableSelect { key, visible_idx })
    })
    .on_sort(move |col| Message::save_file_viewer(SaveFileViewerMessage::TableSort { key, col }))
    .on_start_resize(move |col| {
        Message::save_file_viewer(SaveFileViewerMessage::TableStartResize { key, col })
    })
    .on_reset_column_width(move |col| {
        Message::save_file_viewer(SaveFileViewerMessage::TableResetColumnWidth { key, col })
    })
    .on_scroll(move |x, y, viewport_height| {
        Message::save_file_viewer(SaveFileViewerMessage::TableScroll {
            key,
            x,
            y,
            viewport_height,
        })
    })
    .on_open_filter(move |col| msg_fn(TableFilterAction::OpenColumnFilter(col)))
    .on_clear_filter(move |col| msg_fn(TableFilterAction::ClearColumnFilter(col)))
    .on_quick_filter(move |col, value| msg_fn(TableFilterAction::QuickFilter(col, value)))
    .on_next_highlight(move || msg_fn(TableFilterAction::NextHighlight))
    .on_prev_highlight(move || msg_fn(TableFilterAction::PrevHighlight));

    if let Some(ts) = ts {
        table = table.table_state(&ts.table_state);
    }

    // While resizing this table, capture cursor moves / release across the
    // whole table area so the drag isn't interrupted by the inner widget.
    let table_elem: Element<'a, Message> = if is_resizing {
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

    let content: Element<'a, Message> = if let Some(filter) = ts.map(|t| &t.filter) {
        let filter_bar = filter::build_filter_bar(
            filter.filter_mode,
            &filter.filter_query,
            filter.is_active(),
            &filter.highlighted_indices,
            filter.current_highlight_pos,
            rows.len(),
            indices.len(),
            filter_msg_fn,
            FilterBarExtras {
                export_csv: Some(Message::save_file_viewer(SaveFileViewerMessage::ExportCsv(
                    key,
                ))),
                ..bar_extras
            },
        );
        let wrapped = Column::<Message>::new()
            .push(filter_bar)
            .push(table_elem)
            .spacing(8);

        if let Some(col) = filter.active_column_filter {
            let modal_content = filter::build_column_filter_modal(
                col,
                &filter.column_filter_search,
                &filter.column_filter_options,
                &filter.column_filters,
                filter_msg_fn,
            );
            modal::modal(
                wrapped,
                modal_content,
                move || filter_msg_fn(ColumnFilterAction::CloseColumnFilterModal),
                0.5,
            )
        } else {
            wrapped.into()
        }
    } else {
        table_elem
    };

    container(content).height(height).into()
}
