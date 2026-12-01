use std::path::Path;

use rusqlite::{Connection, Result, params};
use serde::{Deserialize, Serialize};

use crate::references::extractor::Extractor;
use dispel_macros::{Extractor, Localizable, RecordLayout, RecordPatcher};

/// MiscItem.db - Miscellaneous Items
///
/// Stores definitions, stats, and prices for generic miscellaneous items.
///
/// Reads file: `CharacterInGame/MiscItem.db`
///
/// # Binary Format
///
/// - **Encoding**: Little-endian for all numeric values
/// - **Text Encoding**: WINDOWS-1250 for `name` (30 bytes) and `description` (202 bytes)
/// - **Record Size**: 256 bytes (4 + 30 + 202 + 20)
/// - **Header**: 4-byte i32 record count, followed by records
///
/// ```text
/// +--------------------------------------+
/// | MiscItem.db - Misc Items          |
/// +--------------------------------------+
/// | Encoding: Binary (Little-Endian)     |
/// | Text Encoding: WINDOWS-1250           |
/// | Record Size: 256 bytes               |
/// | Header: 4-byte record count          |
/// +--------------------------------------+
/// | [Header]                             |
/// | - record_count: i32                  |
/// +--------------------------------------+
/// | [Record 1] - 256 bytes               |
/// | - id: i32 (auto-generated)           |
/// | - name: 30 bytes (WINDOWS-1250)    |
/// | - description: 202 bytes (WINDOWS...) |
/// | - base_price: i32                    |
/// | - rune_mark_x: u32                   |
/// | - rune_mark_y: u32                   |
/// | - rune_mark_map_id: u32              |
/// | - unassigned_word: u32               |
/// | - runtime_record_index_slot: i32     |
/// +--------------------------------------+
/// | [Record 2]                           |
/// | ... (same structure) ...             |
/// +--------------------------------------+
/// ```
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
#[extractor(property_item_size = 256)]
#[patcher(filename = "MiscItem.db")]
pub struct MiscItem {
    /// Numeric tracking index.
    #[extractor(id)]
    pub id: i32,
    /// Translated string asset ID for naming the object.
    #[extractor(string(encoding = "WINDOWS-1250", size = 30))]
    #[translatable(encoding = "WINDOWS-1250", max_bytes = 30)]
    pub name: String,
    /// Tooltip string explaining use.
    #[extractor(string(encoding = "EUC-KR", size = 202))]
    #[translatable(encoding = "EUC-KR", max_bytes = 202)]
    pub description: String,
    /// Value retrieved when standard bartering.
    #[extractor(primitive(type = "i32"))]
    pub base_price: i32,
    /// Rune mark X coordinate.
    #[extractor(primitive(type = "u32"))]
    pub rune_mark_x: u32,
    /// Rune mark Y coordinate.
    #[extractor(primitive(type = "u32"))]
    pub rune_mark_y: u32,
    /// Map id stored with the rune mark.
    #[extractor(primitive(type = "u32"))]
    pub rune_mark_map_id: u32,
    /// Fourth tail word. No meaning is known for it.
    #[extractor(primitive(type = "u32"))]
    pub unassigned_word: u32,
    /// On-disk slot at offset `0xFC` for the runtime record index.
    ///
    /// During database loading, the game unconditionally replaces this value
    /// with the sequential index of the record. Its on-disk value therefore is
    /// not an item attribute, but is retained to preserve exact file bytes.
    #[extractor(primitive(type = "i32"))]
    pub runtime_record_index_slot: i32,
}

pub fn read_misc_item_db(source_path: &Path) -> std::io::Result<Vec<MiscItem>> {
    MiscItem::read_file(source_path)
}

pub fn save_misc_items(conn: &mut Connection, misc_items: &[MiscItem]) -> Result<()> {
    let tx = conn.transaction()?;
    {
        let mut stmt = tx.prepare(crate::database::insert_sql("misc_items"))?;
        for item in misc_items {
            stmt.execute(params![
                item.id,
                item.name,
                item.description,
                item.base_price,
                item.rune_mark_x,
                item.rune_mark_y,
                item.rune_mark_map_id,
                item.unassigned_word,
                item.runtime_record_index_slot,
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

    fn item_bytes(name: &str, base_price: i32) -> Vec<u8> {
        let mut rec = Vec::with_capacity(256);
        let mut name_buf = [0u8; 30];
        name_buf[..name.len().min(29)].copy_from_slice(&name.as_bytes()[..name.len().min(29)]);
        rec.extend_from_slice(&name_buf);
        rec.extend(vec![0u8; 202]); // description (zeroed = empty)
        rec.extend_from_slice(&base_price.to_le_bytes());
        rec.extend_from_slice(&[0xA5; 16]); // reserved bytes
        rec.extend_from_slice(&0x1234_5678i32.to_le_bytes()); // runtime index slot
        rec
    }

    #[test]
    fn parse_single_item() {
        let mut data = 1i32.to_le_bytes().to_vec();
        data.extend(item_bytes("Torch", 15));
        assert_eq!(data.len(), 260);

        let mut c = Cursor::new(&data[..]);
        let items = MiscItem::parse(&mut c, data.len() as u64).unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].name, "Torch");
        assert_eq!(items[0].base_price, 15);
        assert_eq!(items[0].rune_mark_x, u32::from_ne_bytes([0xA5; 4]));
        assert_eq!(items[0].rune_mark_y, u32::from_ne_bytes([0xA5; 4]));
        assert_eq!(items[0].rune_mark_map_id, u32::from_ne_bytes([0xA5; 4]));
        assert_eq!(items[0].unassigned_word, u32::from_ne_bytes([0xA5; 4]));
        assert_eq!(items[0].runtime_record_index_slot, 0x1234_5678);
    }

    #[test]
    fn test_misc_reserved_tail_exposes_four_words() {
        let mut data = 1i32.to_le_bytes().to_vec();
        let mut rec = item_bytes("Invented Charm", 7);
        rec[236..240].copy_from_slice(&0x1111_2222u32.to_le_bytes());
        rec[240..244].copy_from_slice(&0x3333_4444u32.to_le_bytes());
        rec[244..248].copy_from_slice(&0x5555_6666u32.to_le_bytes());
        rec[248..252].copy_from_slice(&0x7777_8888u32.to_le_bytes());
        data.extend(rec);

        let mut cursor = Cursor::new(&data[..]);
        let items = MiscItem::parse(&mut cursor, data.len() as u64).unwrap();
        let json = serde_json::to_value(&items[0]).unwrap();
        let object = json.as_object().unwrap();

        assert_eq!(object["rune_mark_x"], 0x1111_2222u32);
        assert_eq!(object["rune_mark_y"], 0x3333_4444u32);
        assert_eq!(object["rune_mark_map_id"], 0x5555_6666u32);
        assert_eq!(object["unassigned_word"], 0x7777_8888u32);
        assert!(!object.contains_key("reserved_bytes"));
    }

    #[test]
    fn serialize_round_trip() {
        let mut data = 1i32.to_le_bytes().to_vec();
        data.extend(item_bytes("Torch", 15));
        let mut c = Cursor::new(&data[..]);
        let records = MiscItem::parse(&mut c, data.len() as u64).unwrap();
        let mut out = Vec::new();
        MiscItem::to_writer(&records, &mut out).unwrap();
        assert_eq!(out, data);
    }
}
