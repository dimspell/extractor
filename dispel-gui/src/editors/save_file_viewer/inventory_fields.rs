//! Editable numeric fields of the inventory item records, per category.
//!
//! Name/description strings stay read-only (they are raw-byte-preserved
//! buffers on write), as do the reserved words. Everything else is edited
//! through the same string get/set idiom as the character stats.

use dispel_core::references::save_file::{
    InventoryData, InventoryEditItem, InventoryEventItem, InventoryHealItem, InventoryMiscItem,
    InventoryWeaponItem,
};

use super::state::InventoryCategory;

macro_rules! define_item_fields {
    ($( $cat:ident => $vec:ident : $ty:ty { $( $name:ident : $t:ty => $label:expr ),* $(,)? } ),* $(,)?) => {
        /// Editable fields of a category as `(field name, display label)`.
        pub fn fields(cat: InventoryCategory) -> &'static [(&'static str, &'static str)] {
            match cat {
                $( InventoryCategory::$cat => &[$((stringify!($name), $label)),*], )*
            }
        }

        /// Read a numeric field of the item at `idx`. `None` for unknown fields.
        pub fn get_item_field(
            inv: &InventoryData,
            cat: InventoryCategory,
            idx: usize,
            name: &str,
        ) -> Option<String> {
            match cat {
                $(
                    InventoryCategory::$cat => {
                        let item: &$ty = inv.$vec.get(idx)?;
                        match name {
                            $( stringify!($name) => Some(item.$name.to_string()), )*
                            _ => None,
                        }
                    }
                )*
            }
        }

        /// Parse `value` and assign it to the named field of the item at `idx`.
        pub fn set_item_field(
            inv: &mut InventoryData,
            cat: InventoryCategory,
            idx: usize,
            name: &str,
            value: &str,
        ) -> Result<(), String> {
            match cat {
                $(
                    InventoryCategory::$cat => {
                        let item: &mut $ty = inv.$vec.get_mut(idx)
                            .ok_or_else(|| format!("no {cat:?} item at index {idx}"))?;
                        match name {
                            $(
                                stringify!($name) => {
                                    item.$name = value.parse::<$t>().map_err(|_| {
                                        format!("{} expects a {} value, got \"{}\"", $label, stringify!($t), value)
                                    })?;
                                    Ok(())
                                }
                            )*
                            _ => Err(format!("unknown item field \"{name}\"")),
                        }
                    }
                )*
            }
        }

        /// Number of item records in the category.
        pub fn item_count(inv: &InventoryData, cat: InventoryCategory) -> usize {
            match cat {
                $( InventoryCategory::$cat => inv.$vec.len(), )*
            }
        }

        /// Append a default record of the category; returns its index.
        pub fn push_default_item(inv: &mut InventoryData, cat: InventoryCategory) -> usize {
            match cat {
                $( InventoryCategory::$cat => {
                    inv.$vec.push(<$ty>::default());
                    inv.$vec.len() - 1
                } )*
            }
        }

        /// Remove the record at `idx`; returns its undo envelope, or `None`.
        pub fn remove_item(
            inv: &mut InventoryData,
            cat: InventoryCategory,
            idx: usize,
        ) -> Option<String> {
            match cat {
                $(
                    InventoryCategory::$cat => {
                        if idx >= inv.$vec.len() { return None; }
                        let removed = inv.$vec.remove(idx);
                        Some(serde_json::json!({
                            "cat": format!("{cat:?}"),
                            "record": removed,
                        }).to_string())
                    }
                )*
            }
        }

        /// Insert a previously removed record back at `idx`.
        pub fn insert_item(inv: &mut InventoryData, cat: InventoryCategory, idx: usize, data: &str) -> Result<(), String> {
            #[derive(serde::Deserialize)]
            struct Envelope<T> { cat: String, record: T }
            match cat {
                $(
                    InventoryCategory::$cat => {
                        let env: Envelope<$ty> = serde_json::from_str(data)
                            .map_err(|e| format!("bad undo payload: {e}"))?;
                        if env.cat != format!("{cat:?}") {
                            return Err("undo payload category mismatch".into());
                        }
                        let at = idx.min(inv.$vec.len());
                        inv.$vec.insert(at, env.record);
                        Ok(())
                    }
                )*
            }
        }

        /// The record at `idx` as a JSON undo envelope.
        pub fn item_envelope(inv: &InventoryData, cat: InventoryCategory, idx: usize) -> Option<String> {
            match cat {
                $(
                    InventoryCategory::$cat => inv.$vec.get(idx).map(|r| {
                        serde_json::json!({ "cat": format!("{cat:?}"), "record": r }).to_string()
                    }), )*
                }
        }
    };
}

define_item_fields! {
    Weapon => weapon_items: InventoryWeaponItem {
        base_price: u32 => "Base Price",
        weapon_item_id: u32 => "Weapon Item ID",
        health_points: i16 => "HP",
        mana_points: i16 => "MP",
        strength: i16 => "Strength",
        agility: i16 => "Agility",
        wisdom: i16 => "Wisdom",
        constitution: i16 => "Constitution",
        to_dodge: i16 => "Dodge",
        to_hit: i16 => "Hit",
        attack: i16 => "Attack",
        defense: i16 => "Defense",
        magical_strength: i16 => "Magical Strength",
        modification_budget: i16 => "Modification Budget",
        weapon_proc: i32 => "Weapon Proc",
        req_strength: i32 => "Req Strength",
        req_agility: i32 => "Req Agility",
        req_wisdom: i32 => "Req Wisdom",
        req_constitution: i32 => "Req Constitution",
        item_category: u32 => "Item Category",
        inventory_instance_id: u32 => "Instance ID",
    },
    Heal => heal_items: InventoryHealItem {
        base_price: u32 => "Base Price",
        heal_item_id: u32 => "Heal Item ID",
        health_points: i16 => "HP",
        mana_points: i16 => "MP",
        restore_full_health: u8 => "Restore Full HP",
        restore_full_mana: u8 => "Restore Full MP",
        poison_heal: u8 => "Cure Poison",
        cures_paralysis: u8 => "Cure Paralysis",
        polimorph_heal: u8 => "Cure Polymorph",
        item_category: u16 => "Item Category",
        inventory_record_index: u16 => "Record Index",
    },
    Edit => edit_items: InventoryEditItem {
        base_price: u32 => "Base Price",
        edit_item_id: u32 => "Edit Item ID",
        health_points: i16 => "HP",
        mana_points: i16 => "MP",
        strength: i16 => "Strength",
        agility: i16 => "Agility",
        wisdom: i16 => "Wisdom",
        constitution: i16 => "Constitution",
        to_dodge: i16 => "Dodge",
        to_hit: i16 => "Hit",
        offense: i16 => "Offense",
        defense: i16 => "Defense",
        magical_power: i16 => "Magical Power",
        modification_cost: i16 => "Modification Cost",
        modifies_item: u8 => "Modifies Item",
        additional_effect: i16 => "Additional Effect",
        item_category: u16 => "Item Category",
        inventory_record_index: u16 => "Record Index",
    },
    Event => event_items: InventoryEventItem {
        base_price: u32 => "Base Price",
        event_item_id: u32 => "Event Item ID",
        item_category: u16 => "Item Category",
        inventory_record_index: u16 => "Record Index",
    },
    Misc => misc_items: InventoryMiscItem {
        base_price: u32 => "Base Price",
        rune_mark_x: i32 => "Rune Mark X",
        rune_mark_y: i32 => "Rune Mark Y",
        rune_mark_map_id: u32 => "Rune Mark Map ID",
        misc_item_id: u32 => "Misc Item ID",
        item_category: u16 => "Item Category",
        inventory_record_index: u16 => "Record Index",
        inventory_instance_id: u32 => "Instance ID",
    },
}

/// History field prefix for inventory item edits: `inv:<Category>:<field>`.
pub fn history_field(cat: InventoryCategory, field: &str) -> String {
    format!("inv:{cat:?}:{field}")
}

/// The category encoded in an add/remove history envelope, if any.
pub fn envelope_category(data: &str) -> Option<InventoryCategory> {
    #[derive(serde::Deserialize)]
    struct CatOnly {
        cat: String,
    }
    let cat = serde_json::from_str::<CatOnly>(data).ok()?.cat;
    match cat.as_str() {
        "Weapon" => Some(InventoryCategory::Weapon),
        "Heal" => Some(InventoryCategory::Heal),
        "Edit" => Some(InventoryCategory::Edit),
        "Event" => Some(InventoryCategory::Event),
        "Misc" => Some(InventoryCategory::Misc),
        _ => None,
    }
}

/// Parse a history field back into `(category, field)`.
pub fn parse_history_field(field: &str) -> Option<(InventoryCategory, String)> {
    let rest = field.strip_prefix("inv:")?;
    let (cat, field) = rest.split_once(':')?;
    let cat = match cat {
        "Weapon" => InventoryCategory::Weapon,
        "Heal" => InventoryCategory::Heal,
        "Edit" => InventoryCategory::Edit,
        "Event" => InventoryCategory::Event,
        "Misc" => InventoryCategory::Misc,
        _ => return None,
    };
    Some((cat, field.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_set_round_trip_all_categories() {
        let mut inv = InventoryData::default();
        for cat in [
            InventoryCategory::Weapon,
            InventoryCategory::Heal,
            InventoryCategory::Edit,
            InventoryCategory::Event,
            InventoryCategory::Misc,
        ] {
            let idx = push_default_item(&mut inv, cat);
            assert_eq!(item_count(&inv, cat), 1);
            for (name, _) in fields(cat) {
                let before = get_item_field(&inv, cat, idx, name).unwrap();
                set_item_field(&mut inv, cat, idx, name, "3").unwrap();
                assert_eq!(
                    get_item_field(&inv, cat, idx, name).unwrap(),
                    "3",
                    "{cat:?} {name}"
                );
                set_item_field(&mut inv, cat, idx, name, &before).unwrap();
            }
        }
    }

    #[test]
    fn test_set_rejects_bad_values() {
        let mut inv = InventoryData::default();
        let idx = push_default_item(&mut inv, InventoryCategory::Heal);
        assert!(
            set_item_field(
                &mut inv,
                InventoryCategory::Heal,
                idx,
                "health_points",
                "999999"
            )
            .is_err()
        );
        assert!(set_item_field(&mut inv, InventoryCategory::Heal, idx, "name", "x").is_err());
        assert!(set_item_field(&mut inv, InventoryCategory::Heal, 99, "base_price", "1").is_err());
    }

    #[test]
    fn test_remove_and_insert_item_envelope() {
        let mut inv = InventoryData::default();
        let idx = push_default_item(&mut inv, InventoryCategory::Misc);
        set_item_field(&mut inv, InventoryCategory::Misc, idx, "misc_item_id", "42").unwrap();
        let envelope = item_envelope(&inv, InventoryCategory::Misc, idx).unwrap();
        let removed = remove_item(&mut inv, InventoryCategory::Misc, idx).unwrap();
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&removed).unwrap()["cat"],
            "Misc"
        );
        assert_eq!(item_count(&inv, InventoryCategory::Misc), 0);
        insert_item(&mut inv, InventoryCategory::Misc, 0, &envelope).unwrap();
        assert_eq!(
            get_item_field(&inv, InventoryCategory::Misc, 0, "misc_item_id").unwrap(),
            "42"
        );
    }

    #[test]
    fn test_history_field_round_trip() {
        let f = history_field(InventoryCategory::Weapon, "base_price");
        assert_eq!(
            parse_history_field(&f),
            Some((InventoryCategory::Weapon, "base_price".into()))
        );
        assert_eq!(parse_history_field("gold"), None);
    }
}
