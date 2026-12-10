//! Editable fields of the Events script table (`EventRecord`s) and the three
//! journal tables (`JournalEntry`s), so both sections use the same table +
//! inspector-aside editing idiom as the Maps, Inventory and Session sections.
//!
//! History fields: `evt:<index>:<field>` for events and
//! `jrn:<Section>:<index>:<field>` for journal entries.

use dispel_core::references::save_file::{EventRecord, JournalData, JournalEntry};

use super::state::JournalSection;

// ── Events ──────────────────────────────────────────────────────────────────

/// Editable fields of an event record as `(field name, label)`.
pub fn event_fields() -> &'static [(&'static str, &'static str)] {
    &[
        ("event_id", "event_id"),
        ("required_event_id", "required_event_id"),
        ("event_type", "event_type"),
        ("script_filename", "script_filename"),
        ("quest_threshold", "quest_threshold"),
        ("quest_progress", "quest_progress"),
        ("quest_satisfied", "quest_satisfied"),
    ]
}

/// Read a field of the event record at `idx`.
pub fn get_event_field(events: &[EventRecord], idx: usize, name: &str) -> Option<String> {
    let ev = events.get(idx)?;
    match name {
        "event_id" => Some(ev.event_id.to_string()),
        "required_event_id" => Some(ev.required_event_id.to_string()),
        "event_type" => Some(ev.event_type.to_string()),
        "script_filename" => Some(ev.script_filename.clone()),
        "quest_threshold" => Some(ev.quest_threshold.to_string()),
        "quest_progress" => Some(ev.quest_progress.to_string()),
        "quest_satisfied" => Some(ev.quest_satisfied.to_string()),
        _ => None,
    }
}

/// Parse `value` and assign it to the named field of the event record at `idx`.
pub fn set_event_field(
    events: &mut [EventRecord],
    idx: usize,
    name: &str,
    value: &str,
) -> Result<(), String> {
    let ev = events
        .get_mut(idx)
        .ok_or_else(|| format!("no event record at index {idx}"))?;
    match name {
        "event_id" => ev.event_id = parse_u32(name, value)?,
        "required_event_id" => ev.required_event_id = parse_u32(name, value)?,
        "event_type" => ev.event_type = parse_u32(name, value)?,
        "script_filename" => ev.script_filename = value.to_string(),
        "quest_threshold" => ev.quest_threshold = parse_u32(name, value)?,
        "quest_progress" => ev.quest_progress = parse_u32(name, value)?,
        "quest_satisfied" => ev.quest_satisfied = parse_u32(name, value)?,
        _ => return Err(format!("unknown event field \"{name}\"")),
    }
    Ok(())
}

fn parse_u32(name: &str, value: &str) -> Result<u32, String> {
    value
        .parse::<u32>()
        .map_err(|_| format!("{name} expects a u32 value, got \"{value}\""))
}

/// History field for an event edit.
pub fn event_history_field(idx: usize, field: &str) -> String {
    format!("evt:{idx}:{field}")
}

// ── Journal ─────────────────────────────────────────────────────────────────

/// Editable fields of a journal entry as `(field name, label)` (same for all
/// three sub-sections).
pub fn journal_fields() -> &'static [(&'static str, &'static str)] {
    &[
        ("entry_index", "entry_index"),
        ("cached_quest_title", "cached_quest_title"),
        ("quest_id", "quest_id"),
        ("successor_slot_1", "successor_slot_1"),
        ("successor_slot_2", "successor_slot_2"),
        ("is_completed", "is_completed"),
    ]
}

/// The entry list of a journal sub-section.
fn section_entries(journal: &JournalData, section: JournalSection) -> &[JournalEntry] {
    match section {
        JournalSection::Main => &journal.main,
        JournalSection::Side => &journal.side,
        JournalSection::Trade => &journal.trade,
    }
}

/// The mutable entry list of a journal sub-section.
fn section_entries_mut(
    journal: &mut JournalData,
    section: JournalSection,
) -> &mut Vec<JournalEntry> {
    match section {
        JournalSection::Main => &mut journal.main,
        JournalSection::Side => &mut journal.side,
        JournalSection::Trade => &mut journal.trade,
    }
}

/// Read a field of the journal entry at `idx` in `section`.
pub fn get_journal_field(
    journal: &JournalData,
    section: JournalSection,
    idx: usize,
    name: &str,
) -> Option<String> {
    let entry = section_entries(journal, section).get(idx)?;
    match name {
        "entry_index" => Some(entry.entry_index.to_string()),
        "cached_quest_title" => Some(entry.cached_quest_title.clone()),
        "quest_id" => Some(entry.quest_id.to_string()),
        "successor_slot_1" => Some(entry.successor_slot_1.to_string()),
        "successor_slot_2" => Some(entry.successor_slot_2.to_string()),
        "is_completed" => Some(entry.is_completed.to_string()),
        _ => None,
    }
}

/// Parse `value` and assign it to the named field of the journal entry at
/// `idx` in `section`.
pub fn set_journal_field(
    journal: &mut JournalData,
    section: JournalSection,
    idx: usize,
    name: &str,
    value: &str,
) -> Result<(), String> {
    let entries = section_entries_mut(journal, section);
    let entry = entries
        .get_mut(idx)
        .ok_or_else(|| format!("no {section:?} journal entry at index {idx}"))?;
    match name {
        "entry_index" => entry.entry_index = parse_u8(name, value)?,
        "cached_quest_title" => entry.cached_quest_title = value.to_string(),
        "quest_id" => entry.quest_id = parse_u8(name, value)?,
        "successor_slot_1" => entry.successor_slot_1 = parse_u8(name, value)?,
        "successor_slot_2" => entry.successor_slot_2 = parse_u8(name, value)?,
        "is_completed" => entry.is_completed = parse_u8(name, value)?,
        _ => return Err(format!("unknown journal field \"{name}\"")),
    }
    Ok(())
}

fn parse_u8(name: &str, value: &str) -> Result<u8, String> {
    value
        .parse::<u8>()
        .map_err(|_| format!("{name} expects a u8 value, got \"{value}\""))
}

/// History field for a journal-entry edit.
pub fn journal_history_field(section: JournalSection, idx: usize, field: &str) -> String {
    format!("jrn:{section:?}:{idx}:{field}")
}

// ── History parsing ─────────────────────────────────────────────────────────

/// A parsed `evt:` / `jrn:` history field.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RecordHistoryField {
    /// `evt:<index>:<field>` — an events-table record field.
    Event(usize, String),
    /// `jrn:<Section>:<index>:<field>` — a journal-table record field.
    Journal(JournalSection, usize, String),
}

/// Parse an `evt:` / `jrn:` history field back.
pub fn parse_history_field(field: &str) -> Option<RecordHistoryField> {
    if let Some(rest) = field.strip_prefix("evt:") {
        let (idx, name) = rest.split_once(':')?;
        return Some(RecordHistoryField::Event(
            idx.parse().ok()?,
            name.to_string(),
        ));
    }
    let rest = field.strip_prefix("jrn:")?;
    let (section, rest) = rest.split_once(':')?;
    let (idx, name) = rest.split_once(':')?;
    let section = match section {
        "Main" => JournalSection::Main,
        "Side" => JournalSection::Side,
        "Trade" => JournalSection::Trade,
        _ => return None,
    };
    Some(RecordHistoryField::Journal(
        section,
        idx.parse().ok()?,
        name.to_string(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn journal() -> JournalData {
        let mut j = JournalData::default();
        j.main.push(JournalEntry {
            entry_index: 0,
            cached_quest_title: "Find the amulet".into(),
            quest_id: 7,
            successor_slot_1: 8,
            successor_slot_2: 0,
            is_completed: 0,
        });
        j
    }

    #[test]
    fn test_event_get_set_round_trip() {
        let mut events = vec![EventRecord {
            event_id: 5,
            event_type: 2,
            script_filename: "ev_05.scr".into(),
            quest_threshold: 3,
            ..Default::default()
        }];
        for (name, _) in event_fields() {
            let before = get_event_field(&events, 0, name).unwrap();
            let probe = if *name == "script_filename" {
                "x.scr".to_string()
            } else {
                "4".to_string()
            };
            set_event_field(&mut events, 0, name, &probe).unwrap();
            assert_eq!(get_event_field(&events, 0, name).unwrap(), probe);
            set_event_field(&mut events, 0, name, &before).unwrap();
        }
        assert!(set_event_field(&mut events, 0, "event_type", "x").is_err());
        assert!(set_event_field(&mut events, 9, "event_id", "1").is_err());
    }

    #[test]
    fn test_journal_get_set_round_trip_all_sections() {
        let mut j = journal();
        for section in JournalSection::all() {
            if section_entries(&j, *section).is_empty() {
                section_entries_mut(&mut j, *section).push(JournalEntry::default());
            }
            let before = get_journal_field(&j, *section, 0, "quest_id").unwrap();
            set_journal_field(&mut j, *section, 0, "quest_id", "12").unwrap();
            assert_eq!(
                get_journal_field(&j, *section, 0, "quest_id").unwrap(),
                "12"
            );
            set_journal_field(&mut j, *section, 0, "quest_id", &before).unwrap();
            // u8 range check
            assert!(set_journal_field(&mut j, *section, 0, "quest_id", "300").is_err());
            assert!(set_journal_field(&mut j, *section, 99, "quest_id", "1").is_err());
        }
        set_journal_field(
            &mut j,
            JournalSection::Main,
            0,
            "cached_quest_title",
            "New title",
        )
        .unwrap();
        assert_eq!(j.main[0].cached_quest_title, "New title");
    }

    #[test]
    fn test_history_field_round_trip() {
        let f = event_history_field(3, "event_type");
        assert_eq!(
            parse_history_field(&f),
            Some(RecordHistoryField::Event(3, "event_type".into()))
        );
        let f = journal_history_field(JournalSection::Side, 1, "is_completed");
        assert_eq!(
            parse_history_field(&f),
            Some(RecordHistoryField::Journal(
                JournalSection::Side,
                1,
                "is_completed".into()
            ))
        );
        assert_eq!(parse_history_field("gold"), None);
        assert_eq!(parse_history_field("jrn:Nope:1:x"), None);
    }
}
