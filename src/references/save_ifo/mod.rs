// Save-slot metadata index extraction and serialization for Dispel RPG.

pub mod swap;

pub use swap::{SavTail, SlotSummary, summarize_slots, swap_slots};

use crate::references::extractor::Extractor;
use byteorder::{LittleEndian, ReadBytesExt, WriteBytesExt};
use serde::{Deserialize, Serialize};
use std::io::{Read, Write};

/// Total size of a `Save.ifo` file in bytes (6 × 32-byte slots + 32-byte tail).
pub const SAVE_IFO_SIZE: usize = 224;
/// Number of save slots described by the file.
pub const SLOT_COUNT: usize = 6;

/// Metadata index for the six save slots (`0.sav` … `5.sav`).
///
/// Reads file: `Save.ifo` (game root directory)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SaveIfo {
    /// Per-slot metadata; always exactly [`SLOT_COUNT`] entries.
    pub slots: Vec<SaveSlotInfo>,
    /// The game version as a float, e.g. 1.30.
    pub game_version: f32,
    /// Key of this session's payload inside the `game.tmp` append-log.
    pub all_map_ini_id: u32,
    /// Map/world id that was active when the game was last saved.
    pub entrance_row_index: u32,
    /// Reserved word; observed zero in all known files.
    pub reserved: u32,
    /// Per-journal record strides used when traversing `game.tmp`.
    pub journal_strides: [u32; 4],
}

impl Default for SaveIfo {
    fn default() -> Self {
        Self {
            slots: vec![SaveSlotInfo::default(); SLOT_COUNT],
            game_version: 0.0,
            all_map_ini_id: 0,
            entrance_row_index: 0,
            reserved: 0,
            journal_strides: [0; 4],
        }
    }
}

/// Metadata for a single save slot.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SaveSlotInfo {
    /// Never written by the game; zero in all known samples.
    pub reserved: [u8; 12],
    pub month: u32,
    pub day: u32,
    pub hour: u32,
    pub minute: u32,
    /// Byte 0: slot occupied flag; bytes 1..3: padding (preserved verbatim).
    pub flags: [u8; 4],
}

impl SaveSlotInfo {
    pub fn is_occupied(&self) -> bool {
        self.flags[0] != 0
    }
}

impl SaveIfo {
    /// Parse a `Save.ifo` from binary data.
    pub fn parse(data: &[u8]) -> std::io::Result<Self> {
        if data.len() != SAVE_IFO_SIZE {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!(
                    "Save.ifo must be exactly {} bytes, got {} bytes",
                    SAVE_IFO_SIZE,
                    data.len()
                ),
            ));
        }

        let mut cursor = std::io::Cursor::new(data);

        let mut slots = Vec::with_capacity(SLOT_COUNT);
        for _ in 0..SLOT_COUNT {
            let mut reserved = [0u8; 12];
            cursor.read_exact(&mut reserved)?;
            let month = cursor.read_u32::<LittleEndian>()?;
            let day = cursor.read_u32::<LittleEndian>()?;
            let hour = cursor.read_u32::<LittleEndian>()?;
            let minute = cursor.read_u32::<LittleEndian>()?;
            let mut flags = [0u8; 4];
            cursor.read_exact(&mut flags)?;
            slots.push(SaveSlotInfo {
                reserved,
                month,
                day,
                hour,
                minute,
                flags,
            });
        }

        let game_version = cursor.read_f32::<LittleEndian>()?;
        let all_map_ini_id = cursor.read_u32::<LittleEndian>()?;
        let entrance_row_index = cursor.read_u32::<LittleEndian>()?;
        let reserved = cursor.read_u32::<LittleEndian>()?;
        let mut journal_strides = [0u32; 4];
        for count in journal_strides.iter_mut() {
            *count = cursor.read_u32::<LittleEndian>()?;
        }

        if slots.len() != SLOT_COUNT {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!(
                    "Save.ifo must contain exactly {} slot records, got {}",
                    SLOT_COUNT,
                    slots.len()
                ),
            ));
        }

        Ok(SaveIfo {
            slots,
            game_version,
            all_map_ini_id,
            entrance_row_index,
            reserved,
            journal_strides,
        })
    }

    /// Serialize to its binary representation.
    pub fn write_to<W: Write>(&self, writer: &mut W) -> std::io::Result<()> {
        if self.slots.len() != SLOT_COUNT {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                format!(
                    "Save.ifo must contain exactly {} slot records, got {}",
                    SLOT_COUNT,
                    self.slots.len()
                ),
            ));
        }
        for slot in &self.slots {
            writer.write_all(&slot.reserved)?;
            writer.write_u32::<LittleEndian>(slot.month)?;
            writer.write_u32::<LittleEndian>(slot.day)?;
            writer.write_u32::<LittleEndian>(slot.hour)?;
            writer.write_u32::<LittleEndian>(slot.minute)?;
            writer.write_all(&slot.flags)?;
        }
        writer.write_f32::<LittleEndian>(self.game_version)?;
        writer.write_u32::<LittleEndian>(self.all_map_ini_id)?;
        writer.write_u32::<LittleEndian>(self.entrance_row_index)?;
        writer.write_u32::<LittleEndian>(self.reserved)?;
        for count in &self.journal_strides {
            writer.write_u32::<LittleEndian>(*count)?;
        }
        Ok(())
    }
}

impl Extractor for SaveIfo {
    fn parse<R: Read + std::io::Seek>(reader: &mut R, _len: u64) -> std::io::Result<Vec<Self>> {
        let mut data = Vec::new();
        reader.read_to_end(&mut data)?;
        Ok(vec![SaveIfo::parse(&data)?])
    }

    fn to_writer<W: Write>(records: &[Self], writer: &mut W) -> std::io::Result<()> {
        if records.len() != 1 {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "SaveIfo can only serialize one record at a time",
            ));
        }
        records[0].write_to(writer)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_renamed_tail_keys_keep_bytes() {
        let ifo = SaveIfo {
            all_map_ini_id: 0x1111_2222,
            entrance_row_index: 0x3333_4444,
            ..Default::default()
        };
        let mut original = Vec::new();
        ifo.write_to(&mut original).unwrap();

        let value = serde_json::json!({
            "slots": ifo.slots,
            "game_version": ifo.game_version,
            "all_map_ini_id": ifo.all_map_ini_id,
            "entrance_row_index": ifo.entrance_row_index,
            "reserved": ifo.reserved,
            "journal_strides": ifo.journal_strides,
        });
        let renamed: SaveIfo = serde_json::from_value(value).unwrap();

        let mut output = Vec::new();
        renamed.write_to(&mut output).unwrap();
        assert_eq!(output, original);
    }

    #[test]
    fn test_journal_strides_key_deserializes() {
        let mut value = serde_json::to_value(SaveIfo::default()).unwrap();
        let object = value.as_object_mut().unwrap();
        object.insert(
            "journal_strides".to_string(),
            serde_json::json!([11, 22, 33, 44]),
        );
        let ifo: SaveIfo = serde_json::from_value(value).unwrap();
        assert_eq!(ifo.journal_strides, [11, 22, 33, 44]);
    }
}
