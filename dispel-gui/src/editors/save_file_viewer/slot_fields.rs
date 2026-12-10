//! Editable slot words of the inventory placement grids (paperdoll, belt,
//! inventory pages), with display labels for the 12 equipment slots.

use dispel_core::references::save_file::{
    BeltPotionSlot, EquipmentSlot, InventoryPlacementEntry, InventorySlots,
};

use super::state::SlotTableKind;

/// Display labels for the 12 paperdoll (equipment) slots, in slot order.
pub static EQUIPMENT_SLOT_LABELS: &[&str] = &[
    "Armor",
    "Trousers",
    "Wrist",
    "Boots",
    "Robe",
    "Plate",
    "Cap",
    "Badge",
    "Weapon",
    "Shield",
    "Two-hand marker",
    "Vestigial",
];

macro_rules! define_slot_fields {
    ($( $kind:ident => $field:ident : $ty:ty { $( $name:ident : $t:ty => $label:expr ),* $(,)? } ),* $(,)?) => {
        /// Editable fields of a slot kind as `(field name, display label)`.
        pub fn fields(kind: SlotTableKind) -> &'static [(&'static str, &'static str)] {
            match kind {
                $( SlotTableKind::$kind => &[$((stringify!($name), $label)),*], )*
            }
        }

        /// Read a slot field as a string.
        pub fn get_slot_field(
            slots: &InventorySlots,
            kind: SlotTableKind,
            idx: usize,
            name: &str,
        ) -> Option<String> {
            match kind {
                $(
                    SlotTableKind::$kind => {
                        let slot: &$ty = slots.$field.get(idx)?;
                        match name {
                            $( stringify!($name) => Some(slot.$name.to_string()), )*
                            _ => None,
                        }
                    }
                )*
            }
        }

        /// Parse `value` and assign it to the named field of the slot at `idx`.
        pub fn set_slot_field(
            slots: &mut InventorySlots,
            kind: SlotTableKind,
            idx: usize,
            name: &str,
            value: &str,
        ) -> Result<(), String> {
            match kind {
                $(
                    SlotTableKind::$kind => {
                        let slot: &mut $ty = slots.$field.get_mut(idx)
                            .ok_or_else(|| format!("no {kind:?} slot at index {idx}"))?;
                        match name {
                            $(
                                stringify!($name) => {
                                    slot.$name = value.parse::<$t>().map_err(|_| {
                                        format!("{} expects a {} value, got \"{}\"", $label, stringify!($t), value)
                                    })?;
                                    Ok(())
                                }
                            )*
                            _ => Err(format!("unknown slot field \"{name}\"")),
                        }
                    }
                )*
            }
        }
    };
}

define_slot_fields! {
    Equipment => equipped_equipment : EquipmentSlot {
        panel_slot_marker: u8 => "Panel Slot Marker",
        weapon_catalog_index: i32 => "Item Catalog Index",
        weapon_inventory_instance_id: i32 => "Inventory Instance ID",
    },
    BeltPotions => belt_potions : BeltPotionSlot {
        item_category: i32 => "Item Category",
        item_catalog_index: i32 => "Item Catalog Index",
        icon_x: i32 => "Icon X",
        icon_y: i32 => "Icon Y",
    },
    InventoryPlacement => inventory_placement : InventoryPlacementEntry {
        item_category: i32 => "Item Category",
        item_catalog_index: i32 => "Item Catalog Index",
        icon_x: i32 => "Icon X",
        icon_y: i32 => "Icon Y",
        item_instance_index: i32 => "Instance Index",
    },
}

/// History field prefix for slot edits: `slot:<Kind>:<index>:<field>`.
pub fn history_field(kind: SlotTableKind, idx: usize, field: &str) -> String {
    format!("slot:{kind:?}:{idx}:{field}")
}

/// Parse a slot history field back into `(kind, index, field)`.
pub fn parse_history_field(field: &str) -> Option<(SlotTableKind, usize, String)> {
    let rest = field.strip_prefix("slot:")?;
    let (kind, rest) = rest.split_once(':')?;
    let (idx, field) = rest.split_once(':')?;
    let kind = match kind {
        "Equipment" => SlotTableKind::Equipment,
        "BeltPotions" => SlotTableKind::BeltPotions,
        "InventoryPlacement" => SlotTableKind::InventoryPlacement,
        _ => return None,
    };
    Some((kind, idx.parse().ok()?, field.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn slots() -> InventorySlots {
        InventorySlots {
            equipped_equipment: vec![EquipmentSlot::default(); 12],
            belt_potions: vec![BeltPotionSlot::default(); 6],
            inventory_placement: vec![InventoryPlacementEntry::default(); 189],
        }
    }

    #[test]
    fn test_equipment_slot_labels_cover_12_slots() {
        assert_eq!(EQUIPMENT_SLOT_LABELS.len(), 12);
    }

    #[test]
    fn test_slot_get_set_round_trip() {
        let mut s = slots();
        for kind in SlotTableKind::all() {
            let count = match kind {
                SlotTableKind::Equipment => 12,
                SlotTableKind::BeltPotions => 6,
                SlotTableKind::InventoryPlacement => 189,
            };
            for (name, _) in fields(*kind) {
                let before = get_slot_field(&s, *kind, 0, name).unwrap();
                // "3" parses for every field type (u8 fields reject "-3").
                set_slot_field(&mut s, *kind, 0, name, "3").unwrap();
                assert_eq!(
                    get_slot_field(&s, *kind, 0, name).unwrap(),
                    "3",
                    "{kind:?} {name}"
                );
                set_slot_field(&mut s, *kind, 0, name, &before).unwrap();
            }
            assert!(set_slot_field(&mut s, *kind, count, "icon_x", "1").is_err());
        }
    }

    #[test]
    fn test_slot_set_rejects_out_of_range() {
        let mut s = slots();
        assert!(
            set_slot_field(
                &mut s,
                SlotTableKind::Equipment,
                0,
                "panel_slot_marker",
                "300"
            )
            .is_err()
        );
        assert!(set_slot_field(&mut s, SlotTableKind::Equipment, 0, "nope", "1").is_err());
    }

    #[test]
    fn test_slot_history_field_round_trip() {
        let f = history_field(SlotTableKind::Equipment, 8, "weapon_catalog_index");
        assert_eq!(
            parse_history_field(&f),
            Some((SlotTableKind::Equipment, 8, "weapon_catalog_index".into()))
        );
        assert_eq!(parse_history_field("gold"), None);
    }
}
