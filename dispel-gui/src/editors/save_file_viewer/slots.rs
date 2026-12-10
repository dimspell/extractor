use iced::widget::{Column, Row, button, container, scrollable, text};
use iced::{Alignment, Element, Fill, Length};

use crate::editors::save_file_viewer::inspector;
use crate::editors::save_file_viewer::message::{SaveFileViewerMessage, TableKey};
use crate::editors::save_file_viewer::slot_fields::EQUIPMENT_SLOT_LABELS;
use crate::editors::save_file_viewer::state::{SaveFileViewerState, SlotTableKind};
use crate::message::Message;
use crate::message::MessageExt;
use crate::style;
use gui_widgets::lucide::{LUCIDE_FONT, icon_char};
use lucide_icons::Icon;

/// Inventory → Slots sub-view: kind buttons + collapsible slot grid +
/// TableWidget per slot table (equipment / belt / inventory placement).
pub fn view<'a>(state: &'a SaveFileViewerState) -> Element<'a, Message> {
    let active = state.slot_kind;

    // Kind buttons row
    let mut buttons = Row::<Message>::new().spacing(4).padding(8);
    for kind in SlotTableKind::all() {
        let is_active = active == Some(*kind);
        let count = state
            .slot_display_caches
            .get(kind)
            .map(|c| c.len())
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
                SaveFileViewerMessage::SelectSlotKind(*kind),
            ))
            .padding([4, 8]),
        );
    }

    // Content: collapsible slot grid + table, or table + inspector aside in
    // a pane grid when a row is selected (like the standard spreadsheet
    // editors).
    let body: Element<'a, Message> = match active {
        Some(kind) => {
            if state.show_inspector && state.viewer_pane_state.is_some() {
                slot_pane_grid(state, kind)
            } else {
                let mut col = Column::<Message>::new().spacing(8);
                col = col.push(slot_panel(state, kind));
                col.push(slot_table(state, kind)).into()
            }
        }
        None => container(text("Select a slot table above"))
            .width(Fill)
            .height(Fill)
            .padding(16)
            .into(),
    };

    Column::<Message>::new().push(buttons).push(body).into()
}

/// Table | Inspector pane grid for a slot table, wired like
/// `view_spreadsheet`. The Table pane also carries the slot grid (paperdoll /
/// belt / placement) above the table.
fn slot_pane_grid<'a>(state: &'a SaveFileViewerState, kind: SlotTableKind) -> Element<'a, Message> {
    crate::editors::save_file_viewer::helpers::table_inspector_pane_grid(
        state,
        move |s| {
            let mut col = Column::<Message>::new().spacing(8);
            col = col.push(slot_panel(s, kind));
            col.push(slot_table(s, kind)).into()
        },
        move |s| inspector::table_inspector(s, TableKey::Slot(kind)),
    )
}

/// Collapsible panel hosting the slot grid (paperdoll / belt / placement)
/// above its character table. The header button toggles visibility through
/// `ToggleSlotGrid`; the grid's own title is dropped in favor of the header.
fn slot_panel<'a>(state: &'a SaveFileViewerState, kind: SlotTableKind) -> Element<'a, Message> {
    let expanded = state.slot_grid_expanded.contains(&kind);
    let count = state
        .slot_display_caches
        .get(&kind)
        .map(|c| c.len())
        .unwrap_or(0);
    let arrow = if expanded {
        icon_char(Icon::ChevronDown)
    } else {
        icon_char(Icon::ChevronRight)
    };
    let header = button(
        Row::<Message>::new()
            .push(text(arrow).font(LUCIDE_FONT).size(13))
            .push(
                text(format!("{} ({})", kind.label(), count))
                    .size(14)
                    .style(style::section_header),
            )
            .spacing(8)
            .align_y(Alignment::Center),
    )
    .on_press(Message::save_file_viewer(
        SaveFileViewerMessage::ToggleSlotGrid(kind),
    ))
    .style(style::tab_button)
    .padding([4, 8])
    .width(Fill);

    let mut col = Column::<Message>::new().push(header).spacing(4);
    if expanded && let Some(grid) = slot_grid(state, kind) {
        col = col.push(grid);
    }
    container(col)
        .style(style::panel_container)
        .width(Fill)
        .padding([4, 8])
        .into()
}

/// Visual slot grid shown above a character table: the 12-slot paperdoll for
/// equipment, a single row for the belt, the 3-page grid for placement cells.
fn slot_grid<'a>(
    state: &'a SaveFileViewerState,
    kind: SlotTableKind,
) -> Option<Element<'a, Message>> {
    match kind {
        SlotTableKind::Equipment => Some(equipment_paperdoll(state)),
        SlotTableKind::BeltPotions => Some(belt_row(state)),
        SlotTableKind::InventoryPlacement => Some(placement_grid(state)),
    }
}

/// Paperdoll view of the 12 equipment slots as two rows of six labeled cells.
fn equipment_paperdoll<'a>(state: &'a SaveFileViewerState) -> Element<'a, Message> {
    let Some(save) = state.save_file.as_ref() else {
        return container(text("Equipment data is unavailable")).into();
    };
    let cells = &save.inventory_slots.equipped_equipment;
    let selected = state
        .slot_table_states
        .get(&SlotTableKind::Equipment)
        .and_then(|t| t.selected_orig);

    let mut content = Column::<Message>::new()
        .push(text(
            "Slot order follows the equipped-equipment array in the save data. Click a cell to select its row in the table below.",
        ).size(12))
        .spacing(6)
        .padding(12);

    for chunk in 0..2 {
        let mut row = Row::<Message>::new().spacing(4);
        for col in 0..6 {
            let index = chunk * 6 + col;
            let label = EQUIPMENT_SLOT_LABELS.get(index).copied().unwrap_or("?");
            let summary = match cells.get(index) {
                Some(c) => format!(
                    "item {} · inst {}",
                    c.weapon_catalog_index, c.weapon_inventory_instance_id
                ),
                None => "missing".to_string(),
            };
            let mut cell = button(text(format!("{index}. {label}\n{summary}")).size(10))
                .width(Length::Fixed(120.0))
                .padding(4);
            cell = if selected == Some(index) {
                cell.style(style::active_tab_button)
            } else {
                cell.style(style::tab_button)
            };
            row = row.push(cell.on_press(Message::save_file_viewer(
                SaveFileViewerMessage::TableSelect {
                    key: TableKey::Slot(SlotTableKind::Equipment),
                    visible_idx: index,
                },
            )));
        }
        content = content.push(row);
    }
    container(content).into()
}

/// Single row of the six belt potion slots.
fn belt_row<'a>(state: &'a SaveFileViewerState) -> Element<'a, Message> {
    let Some(save) = state.save_file.as_ref() else {
        return container(text("Belt data is unavailable")).into();
    };
    let cells = &save.inventory_slots.belt_potions;
    let selected = state
        .slot_table_states
        .get(&SlotTableKind::BeltPotions)
        .and_then(|t| t.selected_orig);

    let mut row = Row::<Message>::new().spacing(4);
    for (index, cell_data) in cells.iter().enumerate() {
        let summary = format!(
            "cat {} · item {} · x {} · y {}",
            cell_data.item_category,
            cell_data.item_catalog_index,
            cell_data.icon_x,
            cell_data.icon_y,
        );
        let mut cell = button(text(format!("#{index}\n{summary}")).size(10))
            .width(Length::Fixed(120.0))
            .padding(4);
        cell = if selected == Some(index) {
            cell.style(style::active_tab_button)
        } else {
            cell.style(style::tab_button)
        };
        row = row.push(cell.on_press(Message::save_file_viewer(
            SaveFileViewerMessage::TableSelect {
                key: TableKey::Slot(SlotTableKind::BeltPotions),
                visible_idx: index,
            },
        )));
    }

    Column::<Message>::new()
        .push(row)
        .spacing(6)
        .padding(12)
        .into()
}

/// Render the 189 placement records in their inferred on-disk grid order.
///
/// The save serializer writes 21 consecutive 180-byte blocks. Each block
/// holds nine 20-byte cells, yielding `[3 pages][7 columns][9 rows]`.
/// The blocks are stored column-major, while this view renders conventional rows.
fn placement_grid<'a>(state: &'a SaveFileViewerState) -> Element<'a, Message> {
    const PAGES: usize = 3;
    const COLUMNS: usize = 7;
    const ROWS: usize = 9;
    const CELLS_PER_PAGE: usize = ROWS * COLUMNS;

    let Some(save) = state.save_file.as_ref() else {
        return container(text("Inventory placement data is unavailable"))
            .width(Fill)
            .height(Fill)
            .padding(16)
            .into();
    };
    let cells = &save.inventory_slots.inventory_placement;
    let selected = state
        .slot_table_states
        .get(&SlotTableKind::InventoryPlacement)
        .and_then(|table| table.selected_orig);

    let mut content = Column::<Message>::new()
        .push(text(
            "Save order: 3 pages × 7 columns × 9 rows (column-major). Each cell shows its item reference and placement values. Click a cell to select its row in the table below.",
        ).size(12))
        .spacing(8)
        .padding(12);

    for page in 0..PAGES {
        let mut page_content = Column::<Message>::new()
            .push(text(format!("Page {}", page + 1)).size(14))
            .spacing(3);

        for row_index in 0..ROWS {
            let mut row_content = Row::<Message>::new().spacing(3);
            for column_index in 0..COLUMNS {
                let index = page * CELLS_PER_PAGE + column_index * ROWS + row_index;
                let cell_label = match cells.get(index) {
                    Some(cell) => format!(
                        "#{index} [p{} c{} r{}]\ntype {} · def {}\nx {} · y {} · inst {}",
                        page + 1,
                        column_index + 1,
                        row_index + 1,
                        cell.item_category,
                        cell.item_catalog_index,
                        cell.icon_x,
                        cell.icon_y,
                        cell.item_instance_index,
                    ),
                    None => format!(
                        "#{index} [p{} c{} r{}]\nmissing",
                        page + 1,
                        column_index + 1,
                        row_index + 1,
                    ),
                };
                let mut cell_button = button(text(cell_label).size(10))
                    .width(Length::Fixed(108.0))
                    .height(Length::Fixed(62.0))
                    .padding(3);
                cell_button = if selected == Some(index) {
                    cell_button.style(style::active_tab_button)
                } else {
                    cell_button.style(style::tab_button)
                };
                row_content = row_content.push(cell_button.on_press(Message::save_file_viewer(
                    SaveFileViewerMessage::TableSelect {
                        key: TableKey::Slot(SlotTableKind::InventoryPlacement),
                        visible_idx: index,
                    },
                )));
            }
            page_content = page_content.push(row_content);
        }
        content = content.push(container(page_content).padding(8));
    }

    scrollable(content).height(Length::Fixed(470.0)).into()
}

/// TableWidget for one slot table, wired like the other viewer tables.
fn slot_table<'a>(state: &'a SaveFileViewerState, kind: SlotTableKind) -> Element<'a, Message> {
    crate::editors::save_file_viewer::helpers::build_table(
        state,
        TableKey::Slot(kind),
        crate::components::filter::FilterBarExtras::default(),
        iced::Fill,
    )
}
