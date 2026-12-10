//! Dedicated view for the active map viewport stored in a save file.
//!
//! Both sub-views are editable with the per-keystroke idiom: the Detail
//! sub-view has one `text_input` per viewport scalar plus an input row per
//! camera boundary tile, and the Cells sub-view is a spreadsheet table with
//! the Inspector aside for the selected cell.

use crate::editors::save_file_viewer::helpers::{labeled_input, section_header};
use crate::editors::save_file_viewer::inspector;
use crate::editors::save_file_viewer::message::{SaveFileViewerMessage, TableKey};
use crate::editors::save_file_viewer::state::{SaveFileViewerState, ViewportSubView};
use crate::editors::save_file_viewer::viewport_fields::{self, VIEWPORT_FIELDS};
use crate::message::Message;
use crate::message::MessageExt;
use crate::style;
use iced::widget::{Column, Row, button, container, scrollable, text, text_input};
use iced::{Element, Fill, Length};

pub fn view<'a>(state: &'a SaveFileViewerState) -> Element<'a, Message> {
    // The tab row stays visible in every sub-view; the Map sub-tab hosts
    // the preview instead of replacing the whole section.
    let tabs = iced::widget::Row::new()
        .push(sub_tab(state, ViewportSubView::Detail, "Detail"))
        .push(sub_tab(state, ViewportSubView::Cells, "Cells"))
        .push(sub_tab(state, ViewportSubView::Map, "Map"))
        .spacing(4)
        .padding(8);

    let body: Element<'a, Message> = match state.viewport_sub_view {
        ViewportSubView::Detail => detail_view(state),
        ViewportSubView::Cells => cells_view(state),
        ViewportSubView::Map => map_view(state),
    };
    Column::new().push(tabs).push(body).into()
}

/// Map sub-tab body: the rendered preview, a loading note while the async
/// map load is in flight, or a load button when nothing is loaded yet.
fn map_view<'a>(state: &'a SaveFileViewerState) -> Element<'a, Message> {
    match state.map_preview.as_ref() {
        Some(preview) => crate::editors::save_file_viewer::map_preview::view_preview(preview),
        None if state.show_preview => container(text("Loading map preview..."))
            .width(Fill)
            .height(Fill)
            .padding(16)
            .into(),
        None => {
            let load_btn = button(text("Load Preview").size(13))
                .on_press(Message::save_file_viewer(
                    SaveFileViewerMessage::TogglePreview,
                ))
                .padding([6, 12]);
            container(
                Column::new()
                    .push(text("Map preview not loaded"))
                    .push(load_btn)
                    .spacing(8),
            )
            .width(Fill)
            .height(Fill)
            .padding(16)
            .into()
        }
    }
}

fn sub_tab<'a>(
    state: &SaveFileViewerState,
    kind: ViewportSubView,
    label: &'static str,
) -> Element<'a, Message> {
    let mut btn = button(text(label).size(12));
    if state.viewport_sub_view == kind {
        btn = btn.style(style::active_tab_button);
    } else {
        btn = btn.style(style::tab_button);
    }
    btn.on_press(Message::save_file_viewer(
        SaveFileViewerMessage::SelectViewportSubView(kind),
    ))
    .padding([4, 8])
    .into()
}

/// One editable field row: a `text_input` bound to the model value that
/// applies every keystroke (invalid input snaps back to the stored value).
fn input_row<'a>(
    label: &'static str,
    value: String,
    on_input: impl Fn(String) -> Message + 'a,
) -> Element<'a, Message> {
    labeled_input(label, value, on_input)
}

fn detail_view<'a>(state: &'a SaveFileViewerState) -> Element<'a, Message> {
    let Some(save) = state.save_file.as_ref() else {
        return container(text("No viewport data loaded"))
            .width(Fill)
            .height(Fill)
            .padding(16)
            .into();
    };
    let viewport = &save.map_viewport_state;

    let mut body = Column::new()
        .push(section_header("Saved Viewport Detail"))
        .spacing(4)
        .padding(12);

    for (field, label) in VIEWPORT_FIELDS {
        let value = viewport_fields::get(viewport, field).unwrap_or_default();
        let field_name = field.to_string();
        body = body.push(input_row(label, value, move |v| {
            Message::save_file_viewer(SaveFileViewerMessage::ViewportScalarChanged {
                field: field_name.clone(),
                value: v,
            })
        }));
    }

    body = body
        .push(text(format!("Cached cells: {}", viewport.cells.len())).size(12))
        .push(section_header("Boundary Tiles"));
    for (index, tile) in viewport.camera_boundary_tiles.iter().enumerate() {
        let mut row = Row::new()
            .spacing(8)
            .push(text(format!("Tile {}", index + 1)).width(60));
        for (field, label) in viewport_fields::BOUNDARY_FIELDS {
            let value = viewport_fields::get_boundary(tile, field).unwrap_or_default();
            let field_name = field.to_string();
            row = row.push(text(*label).size(11)).push(
                text_input("", value)
                    .on_input(move |v| {
                        Message::save_file_viewer(SaveFileViewerMessage::ViewportBoundaryChanged {
                            index,
                            field: field_name.clone(),
                            value: v,
                        })
                    })
                    .padding(4)
                    .size(11)
                    .width(Length::Fixed(90.0)),
            );
        }
        body = body.push(row);
    }

    scrollable(body).height(Fill).into()
}

fn cells_view<'a>(state: &'a SaveFileViewerState) -> Element<'a, Message> {
    if state.viewport_cell_cache.is_empty() {
        return container(text("No cached viewport cells"))
            .width(Fill)
            .height(Fill)
            .padding(16)
            .into();
    }

    if state.show_inspector && state.viewer_pane_state.is_some() {
        crate::editors::save_file_viewer::helpers::table_inspector_pane_grid(
            state,
            cell_table,
            move |s| inspector::table_inspector(s, TableKey::ViewportCells),
        )
    } else {
        cell_table(state)
    }
}

/// Viewport cells table: one row per cached screen-to-map lookup cell.
/// Selecting a row opens the Inspector aside with the cell's fields.
fn cell_table<'a>(state: &'a SaveFileViewerState) -> Element<'a, Message> {
    crate::editors::save_file_viewer::helpers::build_table(
        state,
        TableKey::ViewportCells,
        crate::components::filter::FilterBarExtras::default(),
        iced::Fill,
    )
}
