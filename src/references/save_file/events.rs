use super::codec::{
    CountWidth, decode_fixed_string, read_counted_records, write_counted_records,
    write_fixed_string,
};
use byteorder::{LittleEndian, ReadBytesExt, WriteBytesExt};
use dispel_macros::BinaryRecord;
use serde::{Deserialize, Serialize};
use std::io::{Read, Write};

pub(super) const EVENT_COUNT: usize = 2_251;
pub(super) const EVENT_RECORD_SIZE: usize = 284;
pub(super) const POST_EVENTS_RECORD_SIZE: usize = 24;
pub(super) const RECRUITABLE_COMPANION_COUNT: usize = 8;
const EVENT_SCRIPT_NAME_SIZE: usize = 260;
const EVENT_SCRIPT_NAME_OFFSET: usize = 12;

/// Event-script definition and its saved runtime state (284 bytes).
#[derive(Debug, Clone, Serialize, Deserialize, Default, BinaryRecord)]
pub struct EventRecord {
    /// Event identifier and index in the fixed event table.
    pub event_id: u32,
    /// Event whose triggered state controls this event for types `3`-`8`.
    pub required_event_id: u32,
    /// Dispatch rule:
    ///
    /// - `0` = once, unconditionally
    /// - `1` = up to `quest_threshold` times, unconditionally
    /// - `2` = always, unconditionally
    /// - `3` = once, while the required event has not triggered
    /// - `4` = up to `quest_threshold` times, while the required event has not triggered
    /// - `5` = always, while the required event has not triggered
    /// - `6` = once, after the required event has triggered
    /// - `7` = up to `quest_threshold` times, after the required event has triggered
    /// - `8` = always, after the required event has triggered
    pub event_type: u32,
    /// Event script filename, or an empty string when no script is assigned.
    #[binary_record(string(encoding = "WINDOWS-1250", size = 260))]
    pub script_filename: String,
    /// Maximum trigger count used by event types `1`, `4`, and `7`.
    pub quest_threshold: u32,
    /// Number of times this event has started dispatching.
    pub quest_progress: u32,
    /// Whether this event has started dispatching (`0`=not triggered, `1`=triggered).
    pub quest_satisfied: u32,
}

pub(super) fn read_events<R: Read>(
    reader: &mut R,
) -> std::io::Result<(Vec<EventRecord>, Vec<Vec<u8>>)> {
    let mut records = Vec::with_capacity(EVENT_COUNT);
    let mut raw_names = Vec::with_capacity(EVENT_COUNT);
    let mut data = vec![0u8; EVENT_RECORD_SIZE];
    for _ in 0..EVENT_COUNT {
        reader.read_exact(&mut data)?;
        let mut record = EventRecord::parse(&data)?;
        let name =
            &data[EVENT_SCRIPT_NAME_OFFSET..EVENT_SCRIPT_NAME_OFFSET + EVENT_SCRIPT_NAME_SIZE];
        record.script_filename = decode_fixed_string(name)?;
        raw_names.push(name.to_vec());
        records.push(record);
    }
    Ok((records, raw_names))
}

pub(super) fn write_events<W: Write>(
    events: &[EventRecord],
    raw_names: &[Vec<u8>],
    writer: &mut W,
) -> std::io::Result<()> {
    for (index, event) in events.iter().enumerate() {
        let mut bytes = Vec::with_capacity(EVENT_RECORD_SIZE);
        event.write(&mut bytes)?;
        let cached = raw_names.get(index).map(Vec::as_slice).unwrap_or(&[]);
        let mut name = Vec::with_capacity(EVENT_SCRIPT_NAME_SIZE);
        write_fixed_string(
            &mut name,
            &event.script_filename,
            cached,
            EVENT_SCRIPT_NAME_SIZE,
        )?;
        bytes[EVENT_SCRIPT_NAME_OFFSET..EVENT_SCRIPT_NAME_OFFSET + EVENT_SCRIPT_NAME_SIZE]
            .copy_from_slice(&name);
        writer.write_all(&bytes)?;
    }
    Ok(())
}

/// Data block between events and journal sections.
///
/// Screen effects and movement-event history stored after the event scripts.
///
/// The two movement collections contain fixed 24-byte records. Completion
/// records are also used to detect when a character reaches a position where
/// an earlier walk ended.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PostEventsData {
    /// Whether a screen-shake effect is active (`0`=inactive, `1`=active).
    pub shake_active: u32,
    /// Number of frames remaining in the active screen-shake effect.
    pub shake_frames_remaining: u32,
    /// Movement events emitted at animation or path-progress milestones.
    pub walk_milestones: Vec<WalkMilestoneRecord>,
    /// Movement events emitted when a walk cycle finishes.
    pub walk_completions: Vec<WalkCompletionRecord>,
    /// World-presence state for each recruitable companion.
    ///
    /// `0` means the companion was removed from the map, including when the
    /// companion joined the party. `1` means the companion remains available
    /// in the world.
    pub recruitable_companion_world_presence: [u32; RECRUITABLE_COMPANION_COUNT],
    /// Retained progression for companions that previously left the party.
    pub dismissed_companion_progression:
        [DismissedCompanionProgression; RECRUITABLE_COMPANION_COUNT],
}

/// Progression retained when a companion leaves the active party.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct DismissedCompanionProgression {
    /// Whether retained progression exists (`0`=none, `1`=present).
    pub released: u8,
    /// Companion level when the progression was retained.
    pub companion_level: u8,
    /// Player level when the progression was retained.
    pub player_level: u8,
}

impl PostEventsData {
    pub(super) fn read_from<R: Read>(reader: &mut R) -> std::io::Result<Self> {
        let shake_active = reader.read_u32::<LittleEndian>()?;
        let shake_frames_remaining = reader.read_u32::<LittleEndian>()?;

        let walk_milestones = read_counted_records(
            reader,
            CountWidth::U32,
            POST_EVENTS_RECORD_SIZE,
            WalkMilestoneRecord::parse,
        )?;
        let walk_completions = read_counted_records(
            reader,
            CountWidth::U32,
            POST_EVENTS_RECORD_SIZE,
            WalkCompletionRecord::parse,
        )?;

        let mut recruitable_companion_world_presence = [0u32; RECRUITABLE_COMPANION_COUNT];
        for presence in &mut recruitable_companion_world_presence {
            *presence = reader.read_u32::<LittleEndian>()?;
        }

        let mut dismissed_companion_progression =
            [DismissedCompanionProgression::default(); RECRUITABLE_COMPANION_COUNT];
        for progression in &mut dismissed_companion_progression {
            progression.released = reader.read_u8()?;
            progression.companion_level = reader.read_u8()?;
            progression.player_level = reader.read_u8()?;
        }

        Ok(Self {
            shake_active,
            shake_frames_remaining,
            walk_milestones,
            walk_completions,
            recruitable_companion_world_presence,
            dismissed_companion_progression,
        })
    }

    pub(super) fn write_to<W: Write>(&self, writer: &mut W) -> std::io::Result<()> {
        writer.write_u32::<LittleEndian>(self.shake_active)?;
        writer.write_u32::<LittleEndian>(self.shake_frames_remaining)?;

        write_counted_records(
            writer,
            CountWidth::U32,
            &self.walk_milestones,
            "post-events",
            "walk milestone count",
            |record, writer| record.write(writer),
        )?;
        write_counted_records(
            writer,
            CountWidth::U32,
            &self.walk_completions,
            "post-events",
            "walk completion count",
            |record, writer| record.write(writer),
        )?;

        for presence in &self.recruitable_companion_world_presence {
            writer.write_u32::<LittleEndian>(*presence)?;
        }

        for progression in &self.dismissed_companion_progression {
            writer.write_u8(progression.released)?;
            writer.write_u8(progression.companion_level)?;
            writer.write_u8(progression.player_level)?;
        }
        Ok(())
    }
}

/// A single 24-byte walk milestone record.
///
/// One entry of the footprint decal track, written once per committed walk
/// step: `{ttl, dir, mirror, slot, x, y}`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default, BinaryRecord)]
pub struct WalkMilestoneRecord {
    /// Decal lifetime (ttl) bucket: `400` by default, `10`/`100`/`200`/`300`
    /// freshness buckets (`100` for a fresh decal). Doubles as the draw ttl.
    pub decal_ttl: u32,
    /// Footprint group `0`-`4` indexing the authored groups in
    /// `footprint.spr`; not a compass direction.
    pub footprint_group: u32,
    /// Entity mirror flag.
    pub mirror_byte: u32,
    /// Decal slot/variant selected by ground freshness (`0` duplicates the
    /// footprint group; observed `1`).
    pub decal_slot: u32,
    /// X coordinate.
    pub x: u32,
    /// Y coordinate.
    pub y: u32,
}

/// A single 24-byte walk completion record.
///
/// One entry of the gore decal track, written when an overlay completes:
/// `{2000, dir, diagonal, character_index, x, y}`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default, BinaryRecord)]
pub struct WalkCompletionRecord {
    /// Task-queue tag: `2000` for a completed walk cycle; doubles as the gore
    /// overlay ttl.
    pub task_tag: u32,
    /// Normalized walk direction (0-3; walk directions 4-7 map to 0-3).
    pub direction: u32,
    /// Diagonal flag: `1` when the walk direction is diagonal.
    pub diagonal: u32,
    /// Character index (`0` for party members; `0`-`2` observed).
    pub character_index: u32,
    /// X coordinate.
    pub x: u32,
    /// Y coordinate.
    pub y: u32,
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_walk_records_describe_decal_buckets() {
        let source = include_str!("events.rs");
        let docs = include_str!("../../../docs/files/SaveFile.md");
        for text in [source, docs] {
            assert!(
                text.to_ascii_lowercase().contains("decal"),
                "decal description is missing"
            );
            let stale_claim = format!("{} kind", "countdown");
            assert!(
                !text.to_ascii_lowercase().contains(&stale_claim),
                "the stale timing claim must be gone"
            );
            let stale_claim = format!("ascending {} counter", "global");
            assert!(
                !text.contains(&stale_claim),
                "the counter claim must be gone"
            );
        }
    }
}
