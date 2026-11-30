//! Shared UI helpers for the save file viewer sections.

use iced::widget::{Row, container, text};
use iced::{Element, Fill};

use crate::message::Message;
use gui_widgets::components::paragraph_cache::ParagraphCache;
use gui_widgets::{RowFlags, TableColumn, TableWidget};

/// Render a table whose rows come from the loaded save and never change.
pub fn read_only_table<'a>(
    rows: &'a [Vec<String>],
    indices: &'a [usize],
    columns: Vec<TableColumn>,
    paragraph_cache: ParagraphCache,
) -> Element<'a, Message> {
    TableWidget::new(
        rows,
        indices,
        columns,
        0.0,
        |_| RowFlags::default(),
        22.0,
        paragraph_cache,
    )
    .into()
}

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
