use super::SaveFile;
use super::character::{
    CharacterData, CharacterIdentity, CharacterState, LearnedSpells, read_sprite_paths,
};
use super::codec::{self, CountWidth, Positioned};
use super::events::{PostEventsData, read_events};
use super::game_tmp::read_maps;
use super::inventory::{InventoryData, InventorySlots};
use super::journal::JournalData;
use super::map_viewport::{MapViewportState, PostMapsData};
use super::party_members::read_party_members;
use byteorder::{LittleEndian, ReadBytesExt};
use std::io::{Cursor, Read};

pub(super) struct SaveReader<'a> {
    reader: Positioned<Cursor<&'a [u8]>>,
    len: u64,
}

impl<'a> SaveReader<'a> {
    pub(super) fn new(data: &'a [u8]) -> Self {
        Self {
            reader: Positioned::new(Cursor::new(data)),
            len: data.len() as u64,
        }
    }

    pub(super) fn read(mut self) -> std::io::Result<SaveFile> {
        let jump_addr_after_maps =
            self.section("header", |reader| reader.read_u32::<LittleEndian>())?;
        let journal_block_count = self.section("map count", |reader| {
            codec::read_count(reader, CountWidth::U32)
        })? as u32;
        let maps = self.section("maps", |reader| read_maps(reader, journal_block_count))?;

        let maps_end = self.reader.position();
        let boundary = jump_addr_after_maps as u64;
        let gap = boundary.checked_sub(maps_end).ok_or_else(|| {
            std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!("stored blob length {jump_addr_after_maps} ends before the map data at {maps_end}"),
            )
        })?;
        if gap > self.len.saturating_sub(maps_end) {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!("stored blob length {jump_addr_after_maps} exceeds the save file"),
            ));
        }
        let mut game_tmp_blob_tail = vec![0u8; gap as usize];
        self.section("blob tail", |reader| {
            reader.read_exact(&mut game_tmp_blob_tail)
        })?;

        let post_maps = self.section("post-maps", |reader| {
            PostMapsData::read_from(reader, journal_block_count)
        })?;
        let map_viewport_state = self.section("map viewport", MapViewportState::read_from)?;
        let (sprite_paths, sprite_path_bytes) = self.section("sprite paths", read_sprite_paths)?;
        let character = self.section("character stats", CharacterData::read_from)?;
        let inventory = self.section("inventory", InventoryData::read_from)?;
        let character_state = self.section("character state", CharacterState::read_from)?;
        let (character_identity, player_name_bytes, player_class_name_bytes) =
            self.section("character identity", CharacterIdentity::read_from)?;
        let inventory_slots = self.section("inventory slots", InventorySlots::read_from)?;
        let learned_spells = self.section("learned spells", LearnedSpells::read_from)?;
        let party_members_count = self.section("party member count", |reader| {
            codec::read_count(reader, CountWidth::U32)
        })? as u32;
        let party_members = self.section("party members", |reader| {
            read_party_members(reader, party_members_count)
        })?;
        let (events, event_script_name_bytes) = self.section("events", read_events)?;
        let post_events = self.section("post-events", PostEventsData::read_from)?;
        let journal = self.section("journal", JournalData::read_from)?;
        let mut post_journal_bytes = Vec::new();
        self.section("post-journal", |reader| {
            reader.read_to_end(&mut post_journal_bytes).map(|_| ())
        })?;

        let save = SaveFile {
            game_tmp_blob_size: jump_addr_after_maps,
            maps,
            game_tmp_blob_tail,
            post_maps,
            map_viewport_state,
            sprite_paths,
            character,
            inventory,
            character_state,
            character_identity,
            inventory_slots,
            learned_spells,
            party_members_count,
            party_members,
            events,
            post_events,
            journal,
            post_journal_bytes,
            sprite_path_bytes,
            player_name_bytes,
            player_class_name_bytes,
            event_script_name_bytes,
        };
        // The writer's preflight contract is also a parse contract: never
        // return a model that could not be saved back to disk.
        codec::validate(&save, "read")?;
        Ok(save)
    }

    fn section<T>(
        &mut self,
        section: &'static str,
        read: impl FnOnce(&mut Positioned<Cursor<&'a [u8]>>) -> std::io::Result<T>,
    ) -> std::io::Result<T> {
        self.reader.section("read", section, read)
    }
}
