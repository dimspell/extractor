use std::io::{BufRead, BufReader, Read, Seek, Write};
use std::path::Path;

use encoding_rs::EUC_KR;
use encoding_rs_io::DecodeReaderBytesBuilder;
use rusqlite::{Connection, Result, params};
use serde::{Deserialize, Serialize};

use crate::references::enums::{InventoryItem, ItemTypeId};
use crate::references::extractor::Extractor;

/// Stores map placement data for drawn items/objects.
///
/// The struct uses an `InventoryItem` field that stores the raw encoded i32 value.
///
/// Reads file: `Ref/DRAWITEM.ref`
///
/// # Contents
///
/// ```text
/// ; Comment line
/// (map_id,x_coord,y_coord,item_id)
/// (1,5,10,1001)
/// (1,6,11,1002)
/// ...
/// ```
///
/// # Field Definitions
///
/// - `map_id`: Target map identifier
/// - `x_coord`: Tile X coordinate (isometric)
/// - `y_coord`: Tile Y coordinate (isometric)
/// - `item_id`: Encoded item/object identifier
///
/// # Special Values
///
/// - Lines starting with `;` are comments
/// - Parenthesized CSV format
/// - Coordinates use isometric tile system
///
/// # Storage Formats
///
/// - File format: Encoded i32 (for compatibility with game files)
/// - Memory (`DrawItem` struct): `item: InventoryItem` (raw i32 encoding)
/// - Database: Separate columns (`item_id: INTEGER`, `item_type: INTEGER`, `item_raw: INTEGER`)
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DrawItem {
    /// Target map for placement (a reference to the AllMap.ini).
    pub map_id: i32,
    /// Tile X coordinate.
    pub x_coord: i32,
    /// Tile Y coordinate.
    pub y_coord: i32,
    /// Encoded item (i32: low byte = item_id, second byte = item_type).
    pub item: InventoryItem,
}

impl Extractor for DrawItem {
    fn parse<R: Read + Seek>(reader: &mut R, _len: u64) -> std::io::Result<Vec<Self>> {
        let decoded = DecodeReaderBytesBuilder::new()
            .encoding(Some(EUC_KR))
            .build(reader.by_ref());
        let buf_reader = BufReader::new(decoded);
        let mut draw_items: Vec<DrawItem> = Vec::new();
        for line in buf_reader.lines().map_while(std::io::Result::ok) {
            if line.starts_with(";") {
                continue;
            }

            let parts: Vec<&str> = line
                .trim_start_matches("(")
                .trim_end_matches(")")
                .split(",")
                .collect();
            if parts.len() < 4 {
                continue;
            }

            // A bad column makes the row unusable; skip it rather than
            // aborting the whole scan on user-editable text.
            let (Some(map_id), Some(x_coord), Some(y_coord), Some(encoded_item_id)) = (
                parts[0].trim().parse::<i32>().ok(),
                parts[1].trim().parse::<i32>().ok(),
                parts[2].trim().parse::<i32>().ok(),
                parts[3].trim().parse::<i32>().ok(),
            ) else {
                continue;
            };

            draw_items.push(DrawItem {
                map_id,
                x_coord,
                y_coord,
                item: encoded_item_id.into(),
            });
        }
        Ok(draw_items)
    }

    fn to_writer<W: Write>(records: &[Self], writer: &mut W) -> std::io::Result<()> {
        for record in records {
            let encoded_item_id = record.item.raw();

            let line = format!(
                "({},{},{},{})\r\n",
                record.map_id, record.x_coord, record.y_coord, encoded_item_id
            );
            let (cow, _, _) = EUC_KR.encode(&line);
            writer.write_all(&cow)?;
        }
        Ok(())
    }
}

pub fn read_draw_items(source_path: &Path) -> std::io::Result<Vec<DrawItem>> {
    DrawItem::read_file(source_path)
}

pub fn save_draw_items(conn: &mut Connection, draw_items: &[DrawItem]) -> Result<()> {
    let tx = conn.transaction()?;
    {
        let mut stmt = tx.prepare(crate::database::insert_sql("draw_items"))?;
        for draw_item in draw_items {
            stmt.execute(params![
                draw_item.map_id,
                draw_item.x_coord,
                draw_item.y_coord,
                draw_item.item.item_id() as i32,
                u8::from(draw_item.item.item_type().unwrap_or(ItemTypeId::NoItem)) as i32,
                draw_item.item.raw(),
            ])?;
        }
    }
    tx.commit()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::references::enums::ItemTypeId;
    use std::io::Cursor;

    #[test]
    fn parse_entry() {
        // encoded_item_id bytes: [item_id=5, item_type=2(Healing), 0, 0]
        // as little-endian i32: 5 + 2*256 = 517
        let data = b"(1,10,20,517)\n";
        let mut c = Cursor::new(data.as_ref());
        let items = DrawItem::parse(&mut c, data.len() as u64).unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].map_id, 1);
        assert_eq!(items[0].x_coord, 10);
        assert_eq!(items[0].y_coord, 20);
        assert_eq!(items[0].item.item_id(), 5);
        assert_eq!(items[0].item.item_type(), Some(ItemTypeId::Healing));
    }

    #[test]
    fn parse_skips_comments_and_short_lines() {
        let data = b"; comment\n(2,3,4,1)\n";
        let mut c = Cursor::new(data.as_ref());
        let items = DrawItem::parse(&mut c, data.len() as u64).unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].map_id, 2);
        assert_eq!(items[0].item.item_id(), 1);
        assert_eq!(items[0].item.item_type(), Some(ItemTypeId::NoItem)); // byte[1]=0 → no match → NoItem
    }

    #[test]
    fn test_parse_skips_row_with_non_numeric_column() {
        let data = b"(1,10,20,MistvaleInvalid)\n(2,30,40,517)\n";
        let mut c = Cursor::new(data.as_ref());
        let items =
            DrawItem::parse(&mut c, data.len() as u64).expect("a bad column must not panic");
        assert_eq!(items.len(), 1, "only the well-formed row survives");
        assert_eq!(items[0].map_id, 2);
        assert_eq!(items[0].item.raw(), 517);
    }

    #[test]
    fn serialize_round_trip() {
        let data = b"(1,10,20,517)\r\n";
        let mut c = Cursor::new(data.as_ref());
        let records = DrawItem::parse(&mut c, data.len() as u64).unwrap();
        let mut out = Vec::new();
        DrawItem::to_writer(&records, &mut out).unwrap();
        let mut c2 = Cursor::new(out.as_slice());
        let records2 = DrawItem::parse(&mut c2, out.len() as u64).unwrap();
        assert_eq!(records.len(), records2.len());
        assert_eq!(records[0].map_id, records2[0].map_id);
        assert_eq!(records[0].x_coord, records2[0].x_coord);
        assert_eq!(records[0].item.raw(), records2[0].item.raw());
    }

    #[test]
    fn test_no_item_type_serializes_raw_decimal() {
        let item = InventoryItem::new(ItemTypeId::NoItem, 5);
        assert_eq!(item.raw(), 65285);
        let record = DrawItem {
            map_id: 1,
            x_coord: 10,
            y_coord: 20,
            item,
        };
        let mut out = Vec::new();
        DrawItem::to_writer(&[record], &mut out).unwrap();
        assert_eq!(String::from_utf8(out).unwrap(), "(1,10,20,65285)\r\n");
    }
}
