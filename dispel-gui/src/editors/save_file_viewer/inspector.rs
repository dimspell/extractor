//! Inspector aside panel for the viewer's editable tables, mirroring
//! `view/editor/spreadsheet/view/inspector.rs`: a header with a close button,
//! then one label + full-width input per field of the selected row.
//!
//! Every table shares [`table_inspector`]; the per-table field lists live in
//! `row_edit`. Inputs bind to the model values and apply every keystroke
//! through `TableFieldChanged`, exactly like the standard editors'
//! `FieldChanged`.

use iced::widget::{Column, button, column, container, row, scrollable, text, text_input};
use iced::{Element, Fill, Length};

use crate::components::utils::horizontal_space;
use crate::editors::save_file_viewer::message::{SaveFileViewerMessage, TableKey};
use crate::editors::save_file_viewer::row_edit;
use crate::editors::save_file_viewer::state::SaveFileViewerState;
use crate::editors::save_file_viewer::update::filter::table_state_ref;
use crate::message::{Message, MessageExt};
use crate::style;
use gui_widgets::lucide::{LUCIDE_FONT, icon_char};
use lucide_icons::Icon;

/// Header ("Inspector" + close X) around the scrollable field list, styled
/// like the spreadsheet inspector.
fn inspector_shell<'a>(fields: Column<'a, Message>) -> Element<'a, Message> {
    let header = container(
        row![
            text("Inspector").size(13),
            horizontal_space(),
            button(text(icon_char(Icon::X)).font(LUCIDE_FONT).size(11))
                .on_press(Message::save_file_viewer(
                    SaveFileViewerMessage::CloseInspector
                ))
                .style(style::browse_button)
                .padding([2, 6]),
        ]
        .align_y(iced::Alignment::Center)
        .padding([6, 10]),
    )
    .width(Fill)
    .style(style::spreadsheet_header);

    let scroll = scrollable(fields).height(Length::Fill);

    container(column![header, scroll])
        .width(Fill)
        .height(Fill)
        .style(style::sidebar_container)
        .into()
}

/// Inspector for the selected row of any viewer table: one label + full-width
/// input per editable field, applying every keystroke through
/// `TableFieldChanged`.
pub fn table_inspector<'a>(state: &'a SaveFileViewerState, key: TableKey) -> Element<'a, Message> {
    let mut fields = column![].spacing(6).padding([8, 12]);

    let selected = table_state_ref(state, key).and_then(|ts| ts.selected_orig);
    let Some(save) = state.save_file.as_ref() else {
        return inspector_shell(
            fields.push(
                text("No save file loaded")
                    .size(12)
                    .style(style::subtle_text),
            ),
        );
    };
    let Some(idx) = selected else {
        return inspector_shell(
            fields.push(
                text("Click a row to inspect")
                    .size(12)
                    .style(style::subtle_text),
            ),
        );
    };

    fields = fields.push(
        text(format!("{} row #{idx}", key.label()))
            .size(12)
            .style(style::section_header),
    );
    for (name, label) in row_edit::row_fields(save, key) {
        let value = row_edit::row_get(save, key, idx, &name);
        let input = text_input("", value)
            .on_input(move |v| {
                Message::save_file_viewer(SaveFileViewerMessage::TableFieldChanged {
                    key,
                    field: name.clone(),
                    value: v,
                })
            })
            .padding(4)
            .size(11)
            .width(Length::Fill);
        fields =
            fields.push(column![text(label).size(11).style(style::subtle_text), input].spacing(4));
    }

    inspector_shell(fields)
}

#[cfg(all(test, feature = "iced_test"))]
mod tests {
    use super::*;
    use crate::editors::save_file_viewer::state::{
        InventoryCategory, SlotTableKind, TableInteractionState,
    };
    use iced_test::simulator;

    fn state_with_selected_heal_item() -> SaveFileViewerState {
        let mut save = dispel_core::SaveFile::default();
        save.inventory
            .heal_items
            .push(dispel_core::references::save_file::InventoryHealItem {
                base_price: 50,
                ..Default::default()
            });
        let mut state = SaveFileViewerState {
            save_file: Some(save),
            ..Default::default()
        };
        state.inventory_table_states.insert(
            InventoryCategory::Heal,
            TableInteractionState {
                selected_orig: Some(0),
                ..Default::default()
            },
        );
        state
    }

    #[test]
    fn test_table_inspector_renders_header_and_field_inputs() {
        let state = state_with_selected_heal_item();
        let element: Element<'_, Message> =
            table_inspector(&state, TableKey::Inventory(InventoryCategory::Heal));
        let mut ui = simulator(element);
        assert!(ui.find("Inspector").is_ok(), "panel header renders");
        assert!(ui.find("Base Price").is_ok());
        assert!(ui.find("Heal Item ID").is_ok());
        assert!(ui.find("50").is_ok(), "the selected record's value renders");
    }

    #[test]
    fn test_table_inspector_without_selection_prompts_to_click_a_row() {
        let state = SaveFileViewerState {
            save_file: Some(dispel_core::SaveFile::default()),
            ..Default::default()
        };
        let element: Element<'_, Message> =
            table_inspector(&state, TableKey::Inventory(InventoryCategory::Heal));
        let mut ui = simulator(element);
        assert!(ui.find("Click a row to inspect").is_ok());
    }

    #[test]
    fn test_table_inspector_renders_slot_field_inputs() {
        use dispel_core::references::save_file::EquipmentSlot;
        let mut save = dispel_core::SaveFile::default();
        save.inventory_slots.equipped_equipment = vec![EquipmentSlot::default(); 12];
        save.inventory_slots.equipped_equipment[8].weapon_catalog_index = 125;
        let mut state = SaveFileViewerState {
            save_file: Some(save),
            ..Default::default()
        };
        state.slot_table_states.insert(
            SlotTableKind::Equipment,
            TableInteractionState {
                selected_orig: Some(8),
                ..Default::default()
            },
        );
        let element: Element<'_, Message> =
            table_inspector(&state, TableKey::Slot(SlotTableKind::Equipment));
        let mut ui = simulator(element);
        assert!(ui.find("Inspector").is_ok());
        assert!(ui.find("Item Catalog Index").is_ok());
        assert!(ui.find("125").is_ok());
    }
}
