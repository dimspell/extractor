use std::path::Path;

use rusqlite::{Connection, Result, params};
use serde::{Deserialize, Serialize};

use crate::references::enums::{EditItemEffect, EditItemModification};
use crate::references::extractor::Extractor;
use dispel_macros::Extractor;
use dispel_macros::Localizable;
use dispel_macros::RecordLayout;
use dispel_macros::RecordPatcher;

/// EditItem.db - Modifiable Base Items
///
/// Stores definitions for modifiable base items with stat modifications.
///
/// Reads file: `CharacterInGame/EditItem.db`
///
/// # Binary Format
///
/// - **Encoding**: Little-endian for all numeric values
/// - **Text Encoding**: WINDOWS-1250 for `name` (30 bytes) and `description` (202 bytes)
/// - **Record Size**: 268 bytes
/// - **Header**: 4-byte i32 record count, followed by records
#[derive(
    Debug,
    Clone,
    Default,
    PartialEq,
    Serialize,
    Deserialize,
    Extractor,
    Localizable,
    RecordPatcher,
    RecordLayout,
)]
#[extractor(property_item_size = 268)]
#[patcher(filename = "EditItem.db")]
pub struct EditItem {
    /// Iteration tracking for editor modifications.
    #[extractor(index)]
    pub index: i32,
    /// Asset identifier string.
    #[extractor(string(encoding = "WINDOWS-1250", size = 30))]
    #[translatable(encoding = "WINDOWS-1250", max_bytes = 30)]
    pub name: String,
    /// Standard inventory tool-tip.
    #[extractor(string(encoding = "WINDOWS-1250", size = 202))]
    #[translatable(encoding = "WINDOWS-1250", max_bytes = 202)]
    pub description: String,
    /// Economic valuation offset.
    #[extractor(primitive(type = "i32"))]
    pub base_price: i32,
    /// Slot word stored as zero in the file; not an item property.
    /// Keep the stored value when editing a record.
    #[extractor(primitive(type = "u32"))]
    pub runtime_item_id: u32,
    /// Unknown field.
    /// Base additive metric for derived vitality.
    #[extractor(primitive(type = "i16"))]
    pub health_points: i16,
    /// Spell scaling base factor.
    #[extractor(primitive(type = "i16"))]
    pub mana_points: i16,
    /// Stat adjustment logic constant.
    #[extractor(primitive(type = "i16"))]
    pub strength: i16,
    /// Physical tracking parameter limit.
    #[extractor(primitive(type = "i16"))]
    pub agility: i16,
    /// Mind attribute modifier block.
    #[extractor(primitive(type = "i16"))]
    pub wisdom: i16,
    /// Core status alignment tracking.
    #[extractor(primitive(type = "i16"))]
    pub constitution: i16,
    /// Raw deflection parameter.
    #[extractor(primitive(type = "i16"))]
    pub to_dodge: i16,
    /// Base hit resolution constant.
    #[extractor(primitive(type = "i16"))]
    pub to_hit: i16,
    /// Flat output augmentation rating.
    #[extractor(primitive(type = "i16"))]
    pub offense: i16,
    /// Armor calculation pool scaling rating.
    #[extractor(primitive(type = "i16"))]
    pub defense: i16,
    /// Magical power bonus.
    #[extractor(primitive(type = "i16"))]
    pub magical_power: i16,
    /// Budget charged against the weapon's remaining modification budget.
    #[extractor(primitive(type = "i16"))]
    pub modification_cost: i16,
    /// Reserved byte. Always zero by default; purpose unknown.
    #[extractor(primitive(type = "u8"))]
    pub reserved_byte: u8,
    /// Flag specifying if behavior mutates.
    #[extractor(enum_from_u8(type = "EditItemModification"))]
    pub modifies_item: EditItemModification,
    /// Extra effect. Value 2 heals the wearer from the target's current health.
    #[extractor(enum_from_i16(type = "EditItemEffect"))]
    pub additional_effect: EditItemEffect,
}

pub fn read_edit_item_db(source_path: &Path) -> std::io::Result<Vec<EditItem>> {
    EditItem::read_file(source_path)
}

pub fn save_edit_items(conn: &mut Connection, edit_items: &[EditItem]) -> Result<()> {
    let tx = conn.transaction()?;
    {
        let mut stmt = tx.prepare(crate::database::insert_sql("edit_items"))?;
        for item in edit_items {
            stmt.execute(params![
                item.index,
                item.name,
                item.description,
                item.base_price,
                item.runtime_item_id,
                item.health_points,
                item.mana_points,
                item.strength,
                item.agility,
                item.wisdom,
                item.constitution,
                item.to_dodge,
                item.to_hit,
                item.offense,
                item.defense,
                item.magical_power,
                item.modification_cost,
                item.reserved_byte,
                u8::from(item.modifies_item),
                i16::from(item.additional_effect),
            ])?;
        }
    }
    tx.commit()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    fn item_bytes(name: &str, base_price: i32, runtime_item_id: u32, defense: i16) -> Vec<u8> {
        let mut rec = Vec::with_capacity(268);
        let mut name_buf = [0u8; 30];
        name_buf[..name.len().min(29)].copy_from_slice(&name.as_bytes()[..name.len().min(29)]);
        rec.extend_from_slice(&name_buf);
        rec.extend(vec![0u8; 202]); // description
        rec.extend_from_slice(&base_price.to_le_bytes());
        rec.extend_from_slice(&runtime_item_id.to_le_bytes());
        rec.extend(vec![0u8; 14]); // hp, mp, str, agi, wis, con, dodge i16s
        rec.extend_from_slice(&(0i16).to_le_bytes()); // to_hit
        rec.extend_from_slice(&(0i16).to_le_bytes()); // offense
        rec.extend_from_slice(&defense.to_le_bytes());
        rec.extend(vec![0u8; 8]); // magical_power, item_destroy, pad4+modifies, additional_effect
        rec
    }

    #[test]
    fn parse_single_item() {
        let mut data = 1i32.to_le_bytes().to_vec();
        data.extend(item_bytes("Shield", 200, 7, 15));
        assert_eq!(data.len(), 272);

        let mut c = Cursor::new(&data[..]);
        let items = EditItem::parse(&mut c, data.len() as u64).unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].name, "Shield");
        assert_eq!(items[0].base_price, 200);
        assert_eq!(items[0].runtime_item_id, 7);
        assert_eq!(items[0].defense, 15);
    }

    #[test]
    fn test_modification_cost_and_effect_map_to_named_fields() {
        let mut rec = item_bytes("Shield", 200, 7, 15);
        rec[0x106..0x108].copy_from_slice(&9_i16.to_le_bytes());
        rec[0x10a..0x10c].copy_from_slice(&2_i16.to_le_bytes());
        let mut data = 1_i32.to_le_bytes().to_vec();
        data.extend(rec);

        let mut cursor = Cursor::new(&data[..]);
        let items = EditItem::parse(&mut cursor, data.len() as u64).unwrap();
        assert_eq!(items[0].modification_cost, 9, "cost at 0x106");
        assert_eq!(
            items[0].additional_effect,
            EditItemEffect::HealthLeech,
            "effect value 2 heals the wearer"
        );

        let mut out = Vec::new();
        EditItem::to_writer(&items, &mut out).unwrap();
        assert_eq!(out, data, "cost and effect must keep their wire values");
    }

    #[test]
    fn serialize_round_trip() {
        let mut data = 1i32.to_le_bytes().to_vec();
        data.extend(item_bytes("Shield", 200, 7, 15));
        let mut c = Cursor::new(&data[..]);
        let records = EditItem::parse(&mut c, data.len() as u64).unwrap();
        let mut out = Vec::new();
        EditItem::to_writer(&records, &mut out).unwrap();
        assert_eq!(out, data);
    }
}
