use std::io::{BufRead, BufReader, Read, Seek, Write};
use std::path::Path;

use crate::references::enums::{DialogOwner, DialogType};
use crate::references::extractor::{Extractor, parse_int};
use encoding_rs::EUC_KR;
use encoding_rs_io::DecodeReaderBytesBuilder;
use rusqlite::{Connection, Result, params};
use serde::{Deserialize, Serialize};

/// Dialogue Script (*.dlg) - Conversation Scripts
///
/// Stores dialogues and conversational branches for characters.
///
/// Reads file: `NpcInGame/Dlgcat1.dlg` (and other `.dlg` files)
///
/// # ASCII Structure
///
/// ```text
/// +--------------------------------------+
/// | *.dlg - Dialogue/Conversation Scripts|
/// +--------------------------------------+
/// | Encoding: EUC-KR                     |
/// | Format: Pipe-delimited with comments  |
/// | Record Size: Variable (text)         |
/// +--------------------------------------+
/// | ; Comment line                       |
/// | id|prev_event|next_dlg|type|owner|dlg_id|opt0|opt1|opt2|event_id|
/// | 1|100|2|0|1|1001|0|0|0|1000       |
/// | 2|101|3|1|0|1002|0|0|0|1001       |
/// | ...                                  |
/// +--------------------------------------+
/// ```
///
/// # Field Definitions
///
/// - `id`: Unique dialogue line identifier
/// - `required_event_id`: Required event ID to trigger (shown as `prev_event` in file)
/// - `fallback_dialog_id`: alternate dialogue when the gate fails or the paragraph is empty (`next_dlg` in file)
/// - `dialog_type`: 0 = normal, 1 = choice dialog (shown as `type` in file)
/// - `dialog_owner`: 0 = player, 1 = NPC (shown as `owner` in file)
/// - `dialog_id`: Reference to PGP text content (shown as `dlg_id` in file)
/// - `next_dialog_id1`: Next dialog option [1] for choice dialogs (shown as `opt0` in file)
/// - `next_dialog_id2`: Next dialog option [2] for choice dialogs (shown as `opt1` in file)
/// - `next_dialog_id3`: Next dialog option [3] for choice dialogs (shown as `opt2` in file)
/// - `triggered_event_id`: Event triggered by dialogue (shown as `event_id` in file)
///
/// # Dialogue Types
///
/// - `0`: Normal dialogue (linear conversation)
/// - `1`: Choice dialogue (branching options)
///
/// # Dialogue Owners
///
/// - `0`: Main character/player speaking
/// - `1`: NPC character speaking
///
/// # Special Values
///
/// - Optional fields are `0` when absent (not `"null"`)
/// - Lines starting with `;` are comments
/// - Pipe (`|`) delimiter between fields
///
/// # File Purpose
///
/// Defines dialogue scripts with branching conversations, event triggers,
/// and text references. Used for NPC interactions, quest dialogues,
/// and story progression systems.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DialogueScript {
    /// Unique dialog script line ID.
    pub id: i32,
    /// Required event to trigger this dialog.
    pub required_event_id: Option<i32>,
    /// Alternate dialog used when the gate fails or the paragraph is empty; `0` ends the chain.
    #[serde(alias = "next_dialog_to_check")]
    pub fallback_dialog_id: Option<i32>,
    /// Type of dialog (normal or choice).
    /// In case of the choice, the choices are in next_dialog_id1, next_dialog_id2, next_dialog_id3 unless they are zero.
    pub dialog_type: Option<DialogType>,
    /// Indicates active speaker (player or NPC).
    pub dialog_owner: Option<DialogOwner>,
    /// Reference ID in the corresponding PGP file (paragraph ID).
    pub dialog_id: Option<i32>,
    /// Next dialog option [1] for choice dialogs or the next dialog in linear type.
    pub next_dialog_id1: Option<i32>,
    /// Next conversation option [2] for choice dialogs.
    pub next_dialog_id2: Option<i32>,
    /// Next conversation option [3] for choice dialogs.
    pub next_dialog_id3: Option<i32>,
    /// Event ID executed upon reading this dialog.
    pub triggered_event_id: Option<i32>,
}

impl Extractor for DialogueScript {
    fn parse<R: Read + Seek>(reader: &mut R, _len: u64) -> std::io::Result<Vec<Self>> {
        let decoded = DecodeReaderBytesBuilder::new()
            .encoding(Some(EUC_KR))
            .build(reader.by_ref());
        let buf_reader = BufReader::new(decoded);
        let mut dlgs: Vec<DialogueScript> = Vec::new();
        for line in buf_reader.lines().map_while(std::io::Result::ok) {
            let trimmed = line.trim();
            if trimmed.starts_with(';') || trimmed.is_empty() {
                continue;
            }
            let parts: Vec<&str> = trimmed.split(',').collect();
            if parts.len() < 10 {
                continue;
            }

            // The id is mandatory for a usable row; a bad id is skipped just
            // like a short line instead of aborting the whole parse.
            let Some(id) = parse_int(parts[0].trim()) else {
                continue;
            };
            let required_event_id = parse_int(parts[1].trim());
            let fallback_dialog_id = parse_int(parts[2].trim());
            let dialog_type_id = parse_int(parts[3].trim());
            let dialog_owner_id = parse_int(parts[4].trim());
            let dialog_id = parse_int(parts[5].trim());
            let next_dialog_id1 = parse_int(parts[6].trim());
            let next_dialog_id2 = parse_int(parts[7].trim());
            let next_dialog_id3 = parse_int(parts[8].trim());
            let triggered_event_id = parse_int(parts[9].trim());

            let dialog_type = dialog_type_id.and_then(DialogType::from_i32);
            let dialog_owner = dialog_owner_id.and_then(DialogOwner::from_i32);

            dlgs.push(DialogueScript {
                id,
                required_event_id,
                fallback_dialog_id,
                dialog_type,
                dialog_owner,
                dialog_id,
                next_dialog_id1,
                next_dialog_id2,
                next_dialog_id3,
                triggered_event_id,
            });
        }
        Ok(dlgs)
    }

    fn to_writer<W: Write>(records: &[Self], writer: &mut W) -> std::io::Result<()> {
        for record in records {
            let prev = record
                .required_event_id
                .map_or_else(|| "0".to_string(), |v| v.to_string());
            let next = record
                .fallback_dialog_id
                .map_or_else(|| "0".to_string(), |v| v.to_string());
            let dtype = record
                .dialog_type
                .map_or_else(|| "0".to_string(), |v| v.value().to_string());
            let owner = record
                .dialog_owner
                .map_or_else(|| "0".to_string(), |v| v.value().to_string());
            let did = record
                .dialog_id
                .map_or_else(|| "0".to_string(), |v| v.to_string());
            let nd0 = record
                .next_dialog_id1
                .map_or_else(|| "0".to_string(), |v| v.to_string());
            let nd1 = record
                .next_dialog_id2
                .map_or_else(|| "0".to_string(), |v| v.to_string());
            let nd2 = record
                .next_dialog_id3
                .map_or_else(|| "0".to_string(), |v| v.to_string());
            let triggered_event_id = record
                .triggered_event_id
                .map_or_else(|| "0".to_string(), |v| v.to_string());

            let line = format!(
                "{},{},{},{},{},{},{},{},{},{}\r\n",
                record.id, prev, next, dtype, owner, did, nd0, nd1, nd2, triggered_event_id
            );
            let (cow, _, _) = EUC_KR.encode(&line);
            writer.write_all(&cow)?;
        }
        Ok(())
    }
}

pub fn read_dialogs(source_path: &Path) -> std::io::Result<Vec<DialogueScript>> {
    DialogueScript::read_file(source_path)
}

pub fn save_dialogs(
    conn: &mut Connection,
    dialog_file_id: i32,
    dialogs: &[DialogueScript],
) -> Result<()> {
    let tx = conn.transaction()?;
    {
        let mut stmt = tx.prepare(crate::database::insert_sql("dialogue_scripts"))?;
        for dialog in dialogs {
            stmt.execute(params![
                dialog_file_id,
                dialog.id,
                dialog.required_event_id,
                dialog.fallback_dialog_id,
                dialog.dialog_type.map(|v| v.value()),
                dialog.dialog_owner.map(|v| v.value()),
                dialog.dialog_id,
                dialog.next_dialog_id1,
                dialog.next_dialog_id2,
                dialog.next_dialog_id3,
                dialog.triggered_event_id,
            ])?;
        }
    }
    tx.commit()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::references::enums::{DialogOwner, DialogType};
    use std::io::Cursor;

    #[test]
    fn parse_dialogue_lines() {
        let data = b"1,0,2,0,1,100,200,0,0,1000\n2,0,0,1,0,101,201,202,203,0\n";
        let mut c = Cursor::new(data.as_ref());
        let dlgs = DialogueScript::parse(&mut c, data.len() as u64).unwrap();
        assert_eq!(dlgs.len(), 2);

        assert_eq!(dlgs[0].id, 1);
        assert_eq!(dlgs[0].dialog_type, Some(DialogType::Normal));
        assert_eq!(dlgs[0].dialog_owner, Some(DialogOwner::Npc));
        assert_eq!(dlgs[0].dialog_id, Some(100));
        assert_eq!(dlgs[0].next_dialog_id1, Some(200));
        assert_eq!(dlgs[0].triggered_event_id, Some(1000));

        assert_eq!(dlgs[1].dialog_type, Some(DialogType::Choice));
        assert_eq!(dlgs[1].dialog_owner, Some(DialogOwner::Player));
        assert_eq!(dlgs[1].next_dialog_id1, Some(201));
        assert_eq!(dlgs[1].next_dialog_id2, Some(202));
        assert_eq!(dlgs[1].next_dialog_id3, Some(203));
    }

    #[test]
    fn parse_skips_comments_and_short_lines() {
        let data = b"; comment\n1,0,0,0,0,0,0,0,0,0\n";
        let mut c = Cursor::new(data.as_ref());
        let dlgs = DialogueScript::parse(&mut c, data.len() as u64).unwrap();
        assert_eq!(dlgs.len(), 1);
    }

    #[test]
    fn test_parse_skips_line_with_non_numeric_id() {
        let data = b"MistvaleInvalid,0,2,0,1,100,200,0,0,1000\n2,0,0,1,0,101,201,202,203,0\n";
        let mut c = Cursor::new(data.as_ref());
        let dlgs = DialogueScript::parse(&mut c, data.len() as u64)
            .expect("a bad id must be rejected, not panic");
        assert_eq!(dlgs.len(), 1, "only the well-formed row survives");
        assert_eq!(dlgs[0].id, 2);
    }

    #[test]
    fn serialize_round_trip() {
        let data = b"1,0,2,0,1,100,200,0,0,1000\r\n2,0,0,1,0,101,201,202,203,0\r\n";
        let mut c = Cursor::new(data.as_ref());
        let records = DialogueScript::parse(&mut c, data.len() as u64).unwrap();
        let mut out = Vec::new();
        DialogueScript::to_writer(&records, &mut out).unwrap();
        let mut c2 = Cursor::new(out.as_slice());
        let records2 = DialogueScript::parse(&mut c2, out.len() as u64).unwrap();
        assert_eq!(records.len(), records2.len());
        assert_eq!(records[0].id, records2[0].id);
        assert_eq!(records[0].dialog_id, records2[0].dialog_id);
        assert_eq!(records[1].next_dialog_id3, records2[1].next_dialog_id3);
    }
}
