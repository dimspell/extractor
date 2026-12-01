use iced::mouse::Interaction;
use iced::widget::{Column, button, container, mouse_area, text};
use iced::{Element, Fill};

use crate::components::filter::{self, ColumnFilterAction, FilterBarExtras, GlobalFilterMode};
use crate::editors::save_file_viewer::message::{
    SaveFileViewerMessage, TableFilterAction, TableKey,
};
use crate::editors::save_file_viewer::state::{JournalSection, SaveFileViewerState};
use crate::message::Message;
use crate::message::MessageExt;
use crate::style;
use gui_widgets::components::modal;
use gui_widgets::{RowFlags, TableWidget};

/// Journal section: header panel, sub-tabs (Main/Side/Trade) + table per section.
pub fn view<'a>(state: &'a SaveFileViewerState) -> Element<'a, Message> {
    let header_panel = match state.save_file.as_ref() {
        Some(save) => {
            use crate::editors::save_file_viewer::helpers::{label_row, section_header};
            let header = &save.journal.header;
            let marker = &header.map_marker_discovery;
            let flags: Vec<String> = marker
                .layer_0
                .iter()
                .chain(marker.layer_1.iter())
                .chain(marker.layer_2.iter())
                .map(|flag| flag.to_string())
                .collect();
            iced::widget::Column::new()
                .push(section_header("Journal Header"))
                .push(label_row("View mode", header.is_world_map_open.to_string()))
                .push(label_row(
                    "Selected layer",
                    header.selected_map_layer.to_string(),
                ))
                .push(label_row(
                    "Active section",
                    header.active_section.to_string(),
                ))
                .push(label_row(
                    "First visible",
                    format!("{:?}", header.section_first_visible_entries),
                ))
                .push(label_row(
                    "Selected rows",
                    format!("{:?}", header.section_selected_entries),
                ))
                .push(label_row(
                    "Entry counts",
                    format!("{:?}", header.section_entry_counts),
                ))
                .push(label_row("Marker flags", flags.join(" ")))
                .spacing(2)
                .padding(8)
        }
        None => iced::widget::Column::new(),
    };

    // Sub-tab bar
    let sections = [
        (JournalSection::Main, "Main"),
        (JournalSection::Side, "Side"),
        (JournalSection::Trade, "Trade"),
    ];

    let mut tab_bar = iced::widget::Row::new().spacing(4).padding(8);
    for (section, label) in &sections {
        let is_active = *section == state.journal_section;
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

    // Table for the active section
    let section = state.journal_section;
    let display_cache = state.journal_display_caches.get(&section);
    let filtered_indices = state.journal_filtered_indices.get(&section);
    let ts = state.journal_table_states.get(&section);
    let is_resizing = state.resizing.as_ref().is_some_and(|d| {
        matches!(d.key, crate::editors::save_file_viewer::message::TableKey::Journal(s) if s == section)
    });

    let paragraph_cache = state.paragraph_cache.clone();
    let table: Element<'a, Message> = match (display_cache, filtered_indices, ts) {
        (Some(cache), Some(indices), Some(ts)) if !cache.is_empty() => {
            // Build columns from the section's default layout, then apply the
            // per-table width overrides, active sort state, and filter badges.
            let mut columns = section.default_columns();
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

            let selected = ts.selected_orig;
            let filter = &ts.filter;
            let is_highlight = filter.filter_mode == GlobalFilterMode::Highlight;
            let highlighted = &filter.highlighted_indices;
            let current_highlight = filter.current_highlight_orig_idx();
            let row_flags = move |visible_idx: usize| -> RowFlags {
                let orig = indices.get(visible_idx).copied();
                RowFlags {
                    selected: orig == selected,
                    highlighted: is_highlight
                        && orig.map(|o| highlighted.contains(&o)).unwrap_or(false),
                    current_highlight: is_highlight && orig == current_highlight,
                }
            };

            let key = TableKey::Journal(section);
            let msg_fn = move |action: TableFilterAction| {
                Message::save_file_viewer(SaveFileViewerMessage::TableFilter { key, action })
            };
            let filter_msg_fn = move |action: ColumnFilterAction| msg_fn(action.into());

            let table = TableWidget::new(
                cache,
                indices,
                columns,
                0.0,
                row_flags,
                22.0,
                paragraph_cache.clone(),
            )
            .table_state(&ts.table_state)
            .on_select(move |visible_idx| {
                Message::save_file_viewer(SaveFileViewerMessage::JournalTableSelect {
                    section,
                    visible_idx,
                })
            })
            .on_sort(move |col| {
                Message::save_file_viewer(SaveFileViewerMessage::JournalTableSort { section, col })
            })
            .on_start_resize(move |col| {
                Message::save_file_viewer(SaveFileViewerMessage::JournalTableStartResize {
                    section,
                    col,
                })
            })
            .on_reset_column_width(move |col| {
                Message::save_file_viewer(SaveFileViewerMessage::JournalTableResetColumnWidth {
                    section,
                    col,
                })
            })
            .on_scroll(move |x, y, vh| {
                Message::save_file_viewer(SaveFileViewerMessage::JournalTableScroll {
                    section,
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

            // While resizing this table, capture cursor moves / release across
            // the whole table area so the drag isn't interrupted.
            let table_elem: Element<'a, Message> = if is_resizing {
                mouse_area(table)
                    .on_move(move |p| {
                        Message::save_file_viewer(SaveFileViewerMessage::TableResizeCursor(p.x))
                    })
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
                cache.len(),
                indices.len(),
                filter_msg_fn,
                FilterBarExtras {
                    export_csv: Some(Message::save_file_viewer(SaveFileViewerMessage::ExportCsv(
                        TableKey::Journal(section),
                    ))),
                    ..FilterBarExtras::default()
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
        }
        _ => container(text("No entries")).width(Fill).padding(16).into(),
    };

    Column::<Message>::new()
        .push(header_panel)
        .push(tab_bar)
        .push(table)
        .into()
}
