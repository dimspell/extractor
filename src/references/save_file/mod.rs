// Save file extraction and serialization for Dispel RPG.

pub mod character;
mod codec;
mod disk;
pub mod events;
pub mod game_tmp;
pub mod inventory;
pub mod journal;
pub mod map_viewport;
pub mod party_members;
mod reader;
#[cfg(test)]
pub mod tests;
mod writer;

use super::extractor::Extractor;
pub use character::{CharacterData, CharacterIdentity, CharacterState, LearnedSpells};
pub use disk::save_to_disk;
pub use events::{
    DismissedCompanionProgression, EventRecord, PostEventsData, WalkCompletionRecord,
    WalkMilestoneRecord,
};
pub use game_tmp::{
    DrawItemEditItem, DrawItemEventItem, DrawItemHealItem, DrawItemMiscItem, DrawItemWeaponItem,
    ExtraObjectRecord, ExtraObjectTrailerRecord, MapExtraObjectsTrailer, MapSectionData,
    MonsterRecord, NpcRecord,
};
pub use inventory::{
    BeltPotionSlot, EquipmentSlot, InventoryData, InventoryEditItem, InventoryEventItem,
    InventoryHealItem, InventoryMiscItem, InventoryPlacementEntry, InventorySlots,
    InventoryWeaponItem,
};
pub use journal::{JournalData, JournalEntry, JournalHeader, WorldMapMarkerDiscovery};
pub use map_viewport::{
    MapTileReference, MapViewportCell, MapViewportRect, MapViewportState, PostMapsData,
};
pub use party_members::PartyMember;
use serde::{Deserialize, Serialize};
use std::io::{Read, Seek, Write};

/// Complete save file structure.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SaveFile {
    /// Stored byte count of the copied journal blob (first 4 bytes of the file).
    /// It is authoritative and is emitted verbatim on write.
    pub game_tmp_blob_size: u32,
    /// Per-map world state.
    pub maps: Vec<MapSectionData>,
    /// Opaque preserve-only bytes between the parsed maps and the stored blob
    /// boundary. The reader captures them and the writer emits them verbatim.
    #[serde(default)]
    pub game_tmp_blob_tail: Vec<u8>,
    /// Unknown data between maps and sprite paths.
    pub post_maps: PostMapsData,
    /// Fixed-size serialized isometric map viewport state.
    pub map_viewport_state: MapViewportState,
    /// Character sprite paths.
    pub sprite_paths: Vec<String>,
    /// Character attributes, stats, and map position.
    pub character: CharacterData,
    /// Items grouped by inventory category.
    pub inventory: InventoryData,
    /// Character runtime state (serials, action/movement/teleport state,
    /// stat bonuses, position).
    pub character_state: CharacterState,
    /// Character name, class, and spell-bar state.
    pub character_identity: CharacterIdentity,
    /// Equipment, belt, and inventory placement state.
    pub inventory_slots: InventorySlots,
    /// One flag per learned spell.
    pub learned_spells: LearnedSpells,
    /// Serialized party-member count.
    pub party_members_count: u32,
    /// Recruited party members.
    pub party_members: Vec<PartyMember>,
    /// Event scripts.
    pub events: Vec<EventRecord>,
    /// Unknown data between events and journal.
    pub post_events: PostEventsData,
    /// Journal entries.
    pub journal: JournalData,
    /// Opaque preserve-only bytes after the fixed journal block. The reader
    /// captures them and the writer appends them without a length prefix.
    #[serde(default)]
    pub post_journal_bytes: Vec<u8>,
    /// Original bytes of the four fixed-width sprite path buffers.
    #[serde(default)]
    pub sprite_path_bytes: Vec<Vec<u8>>,
    /// Original bytes of the 11-byte player name buffer.
    #[serde(default)]
    pub player_name_bytes: Vec<u8>,
    /// Original bytes of the 20-byte player class name buffer.
    #[serde(default)]
    pub player_class_name_bytes: Vec<u8>,
    /// Original bytes of the 260-byte event script name buffers.
    #[serde(default)]
    pub event_script_name_bytes: Vec<Vec<u8>>,
}

impl SaveFile {
    /// Parse a complete save file from binary data.
    pub fn parse(data: &[u8]) -> std::io::Result<Self> {
        reader::SaveReader::new(data).read()
    }

    /// Serialize this save to its binary representation.
    pub fn write_to<W: Write>(&self, writer: &mut W) -> std::io::Result<()> {
        writer::SaveWriter::new(self, writer).write()
    }

    /// Validate serialized save bytes by re-parsing them and checking the
    /// serialize/parse fixpoint: the bytes must parse (parse runs the shared
    /// consistency validation), and re-serializing the parsed model must
    /// parse again. Byte equality with the input is deliberately NOT
    /// required — runtime-zeroed fields make real saves differ from their
    /// own serialization. Returns the reparsed model on success.
    pub fn validate_serialized(data: &[u8]) -> std::io::Result<SaveFile> {
        let save = SaveFile::parse(data)?;
        let mut reserialized = Vec::with_capacity(data.len());
        save.write_to(&mut reserialized)?;
        SaveFile::parse(&reserialized)?;
        Ok(save)
    }
}

impl Extractor for SaveFile {
    fn parse<R: Read + Seek>(reader: &mut R, _len: u64) -> std::io::Result<Vec<Self>> {
        let mut data = Vec::new();
        reader.read_to_end(&mut data)?;
        Ok(vec![SaveFile::parse(&data)?])
    }

    fn to_writer<W: Write>(records: &[Self], writer: &mut W) -> std::io::Result<()> {
        if records.len() != 1 {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "SaveFile can only serialize one record at a time",
            ));
        }
        records[0].write_to(writer)
    }
}
