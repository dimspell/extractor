use iced::widget::{Column, Row, button, container, text};
use iced::{Element, Fill};

use crate::editors::save_file_viewer::inspector;
use crate::editors::save_file_viewer::message::{SaveFileViewerMessage, TableKey};
use crate::editors::save_file_viewer::state::{
    InventoryCategory, InventorySubView, SaveFileViewerState,
};
use crate::message::Message;
use crate::message::MessageExt;
use crate::style;

/// Inventory section: sub-view switcher (Items / Slots). The Slots sub-view
/// hosts the paperdoll / belt / placement slot tables (all inventory data).
pub fn view<'a>(state: &'a SaveFileViewerState) -> Element<'a, Message> {
    let mut sub_buttons = Row::<Message>::new().spacing(4).padding(iced::Padding {
        top: 8.0,
        right: 8.0,
        bottom: 0.0,
        left: 8.0,
    });
    for sub in InventorySubView::all() {
        let is_active = state.inventory_sub_view == *sub;
        let mut btn = button(text(sub.label()).size(12));
        if is_active {
            btn = btn.style(style::active_tab_button);
        } else {
            btn = btn.style(style::tab_button);
        }
        sub_buttons = sub_buttons.push(
            btn.on_press(Message::save_file_viewer(
                SaveFileViewerMessage::SelectInventorySubView(*sub),
            ))
            .padding([4, 8]),
        );
    }

    if state.inventory_sub_view == InventorySubView::Slots {
        return Column::<Message>::new()
            .push(sub_buttons)
            .push(crate::editors::save_file_viewer::slots::view(state))
            .into();
    }

    let categories = [
        InventoryCategory::Weapon,
        InventoryCategory::Heal,
        InventoryCategory::Edit,
        InventoryCategory::Event,
        InventoryCategory::Misc,
    ];

    let active = state.inventory_category;

    // Category buttons row
    let mut buttons = Row::<Message>::new().spacing(4).padding(8);
    for cat in &categories {
        let is_active = active == Some(*cat);
        let count = state
            .inventory_display_caches
            .get(cat)
            .map(|c| c.len())
            .unwrap_or(0);
        let label = format!("{} ({})", cat.label(), count);
        let mut btn = button(text(label).size(12));
        if is_active {
            btn = btn.style(style::active_tab_button);
        } else {
            btn = btn.style(style::tab_button);
        }
        buttons = buttons.push(
            btn.on_press(Message::save_file_viewer(
                SaveFileViewerMessage::SelectCategory(*cat),
            ))
            .padding([4, 8]),
        );
    }

    // Content: the table alone, or table + inspector aside in a pane grid
    // (the same layout as the standard spreadsheet editors).
    let body: Element<'a, Message> = match active {
        Some(cat) => {
            if state.show_inspector && state.viewer_pane_state.is_some() {
                pane_grid_view(state, cat)
            } else {
                inventory_table(state, cat)
            }
        }
        None => container(text("Select a category above"))
            .width(Fill)
            .height(Fill)
            .padding(16)
            .into(),
    };

    Column::<Message>::new()
        .push(sub_buttons)
        .push(buttons)
        .push(body)
        .into()
}

/// Table | Inspector pane grid, wired like `view_spreadsheet`.
fn pane_grid_view<'a>(
    state: &'a SaveFileViewerState,
    cat: InventoryCategory,
) -> Element<'a, Message> {
    crate::editors::save_file_viewer::helpers::table_inspector_pane_grid(
        state,
        move |s| inventory_table(s, cat),
        move |s| inspector::table_inspector(s, TableKey::Inventory(cat)),
    )
}

/// The inventory table of one category, with add/remove buttons in the
/// filter bar.
fn inventory_table<'a>(
    state: &'a SaveFileViewerState,
    cat: InventoryCategory,
) -> Element<'a, Message> {
    let selected = state
        .inventory_table_states
        .get(&cat)
        .and_then(|t| t.selected_orig);
    crate::editors::save_file_viewer::helpers::build_table(
        state,
        TableKey::Inventory(cat),
        crate::components::filter::FilterBarExtras {
            add: Some(Message::save_file_viewer(
                SaveFileViewerMessage::InventoryAddItem(cat),
            )),
            remove: selected.map(|_| {
                Message::save_file_viewer(SaveFileViewerMessage::InventoryRemoveSelected(cat))
            }),
            ..crate::components::filter::FilterBarExtras::default()
        },
        iced::Fill,
    )
}
