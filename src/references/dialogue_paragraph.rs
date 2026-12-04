use encoding_rs::WINDOWS_1250;
use encoding_rs_io::DecodeReaderBytesBuilder;
use rusqlite::{Connection, Result, params};
use serde::{Deserialize, Serialize};
use std::{
    io::{BufRead, BufReader, Read, Seek, Write},
    path::Path,
};

use crate::references::extractor::Extractor;
use dispel_macros::Localizable;

/// Dialogue Paragraph (*.pgp) - Dialogue Text
///
/// Stores translations, text strings, and associated comments used within dialogues.
///
/// Reads file: `NpcInGame/*.pgp`
///
/// # ASCII Structure
///
/// ```text
/// +--------------------------------------+
/// | *.pgp - Dialogue Text         |
/// +--------------------------------------+
/// | Encoding: WINDOWS-1250               |
/// | Format: Commented pipe-delimited     |
/// | Record Size: Variable (text)         |
/// +--------------------------------------+
/// | ; Comment line 1                     |
/// | ; Comment line 2                     |
/// | id|text|param1|wave_ini_entry_id   |
/// | 1|Hello|0|0                          |
/// | ; Quest dialogue                     |
/// | 2|Find the artifact|100|5            |
/// | ...                                  |
/// +--------------------------------------+
/// ```
///
/// # Field Definitions
///
/// - `id`: Unique dialogue text identifier
/// - `text`: Display text content (uses `"null"` for empty strings)
/// - `comment`: Developer notes (multi-line, separated by ` | `)
/// - `param1` column: next page id in the PGP chain (may be `0` to end)
/// - `wave_ini_entry_id`: ID of sound from `wave.ini` file, played at start of dialogue
///
/// # Text Formatting
///
/// - `"null"` literal for empty text
/// - `$` literal interpreted as a line-break in game
/// - Pipe (`|`) delimiter between fields
/// - Semicolon (`;`) for comment lines
/// - Multi-line comments supported (concatenated with ` | `)
///
/// # Special Values
///
/// - `param1` = 0: no next page
/// - `wave_ini_entry_id` = 0: No sound trigger
/// - Empty text: `"null"` literal
/// - Comment lines preserved with `;` prefix
///
/// # File Purpose
///
/// Stores dialogue text content with developer comments
/// and logical parameters. Used for displaying conversation
/// text, branching dialogue, and triggering game events.
#[derive(Debug, Clone, Serialize, Deserialize, Default, Localizable)]
pub struct DialogueParagraph {
    /// Translation line identity reference.
    pub id: i32,
    /// Actual text string projected into dialogue window UI.
    #[translatable(encoding = "WINDOWS-1250", max_bytes = 2048)]
    pub text: String,
    /// Developer trailing strings (`\;`) restored and preserved internally.
    pub comment: String,
    /// Next page ID in the PGP dialogue chain.
    pub next_page_id: i32,
    /// ID of the sound from the wave.ini file. Played at start of dialogue.
    pub wave_ini_entry_id: i32,
}

impl Extractor for DialogueParagraph {
    fn parse<R: Read + Seek>(reader: &mut R, _len: u64) -> std::io::Result<Vec<Self>> {
        let decoded = DecodeReaderBytesBuilder::new()
            .encoding(Some(WINDOWS_1250))
            .build(reader.by_ref());
        let buf_reader = BufReader::new(decoded);

        let mut texts: Vec<DialogueParagraph> = Vec::new();
        let mut current_comment = String::new();
        let mut last_was_comment = false;

        for line in buf_reader.lines() {
            // Propagate read errors: `lines()` retries a failed read, so
            // skipping `Err` would loop forever on a persistent I/O error.
            let line = line?;

            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }

            if trimmed.starts_with(';') {
                if !last_was_comment {
                    current_comment.clear();
                }
                let c = trimmed.trim_start_matches(';').trim();
                if !c.is_empty() {
                    if !current_comment.is_empty() {
                        current_comment.push_str(" | ");
                    }
                    current_comment.push_str(c);
                }
                last_was_comment = true;
                continue;
            }

            let parts: Vec<&str> = line.split('|').collect();
            if parts.len() < 4 {
                continue;
            }

            let id = match parts[0].trim().parse::<i32>() {
                Ok(val) => val,
                Err(_) => continue,
            };

            let raw_text = parts[1].trim_matches('|');
            let text = if raw_text == "null" {
                String::new()
            } else {
                raw_text.to_string()
            };
            let next_page_id = parts[2].trim().parse::<i32>().unwrap_or(0);
            let wave_ini_entry_id = parts[3].trim().parse::<i32>().unwrap_or(0);

            texts.push(DialogueParagraph {
                id,
                text,
                comment: current_comment.clone().trim_matches('|').to_string(),
                next_page_id,
                wave_ini_entry_id,
            });

            last_was_comment = false;
        }
        Ok(texts)
    }

    fn to_writer<W: Write>(records: &[Self], writer: &mut W) -> std::io::Result<()> {
        for record in records {
            if !record.comment.is_empty() {
                for c in record.comment.split(" | ") {
                    let line = format!("; {}\r\n", c);
                    let (cow, _, _) = WINDOWS_1250.encode(&line);
                    writer.write_all(&cow)?;
                }
            }
            let text_val = if record.text.is_empty() {
                "null"
            } else {
                &record.text
            };
            let line = format!(
                "{}|{}|{}|{}\r\n",
                record.id, text_val, record.next_page_id, record.wave_ini_entry_id
            );
            let (cow, _, _) = WINDOWS_1250.encode(&line);
            writer.write_all(&cow)?;
        }
        Ok(())
    }
}

pub fn read_dialogue_paragraphs(source_path: &Path) -> std::io::Result<Vec<DialogueParagraph>> {
    DialogueParagraph::read_file(source_path)
}

pub fn save_dialogue_paragraphs(
    conn: &mut Connection,
    file_id: i32,
    texts: &[DialogueParagraph],
) -> Result<()> {
    let tx = conn.transaction()?;
    {
        let mut stmt = tx.prepare(crate::database::insert_sql("dialogue_paragraphs"))?;
        for text in texts {
            stmt.execute(params![
                file_id,
                text.id,
                text.text,
                text.comment,
                text.next_page_id,
                if text.wave_ini_entry_id > 0 {
                    Some(text.wave_ini_entry_id)
                } else {
                    None
                },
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

    #[test]
    fn parse_paragraphs() {
        let data = b"; dev note\n1|Hello there|0|0\n2|null|5|3\n";
        let mut c = Cursor::new(data.as_ref());
        let paras = DialogueParagraph::parse(&mut c, data.len() as u64).unwrap();
        assert_eq!(paras.len(), 2);
        assert_eq!(paras[0].id, 1);
        assert_eq!(paras[0].text, "Hello there");
        assert_eq!(paras[0].comment, "dev note");
        assert_eq!(paras[0].next_page_id, 0);
        assert_eq!(paras[0].wave_ini_entry_id, 0);
        assert_eq!(paras[1].id, 2);
        assert_eq!(paras[1].text, ""); // "null" replaced with ""
        assert_eq!(paras[1].next_page_id, 5);
        assert_eq!(paras[1].wave_ini_entry_id, 3);
    }

    #[test]
    fn parse_empty_input() {
        let mut c = Cursor::new(b"" as &[u8]);
        let paras = DialogueParagraph::parse(&mut c, 0).unwrap();
        assert!(paras.is_empty());
    }

    #[test]
    fn serialize_round_trip() {
        let data = b"1|Hello there|0|0\r\n2|null|5|3\r\n";
        let mut c = Cursor::new(data.as_ref());
        let records = DialogueParagraph::parse(&mut c, data.len() as u64).unwrap();
        let mut out = Vec::new();
        DialogueParagraph::to_writer(&records, &mut out).unwrap();
        let mut c2 = Cursor::new(out.as_slice());
        let records2 = DialogueParagraph::parse(&mut c2, out.len() as u64).unwrap();
        assert_eq!(records.len(), records2.len());
        assert_eq!(records[0].id, records2[0].id);
        assert_eq!(records[0].text, records2[0].text);
        assert_eq!(records[1].wave_ini_entry_id, records2[1].wave_ini_entry_id);
    }

    #[test]
    fn test_parse_only_exact_null_is_an_empty_sentinel() {
        let data = "1|annulled|0|0\r\n2|nullified null|0|0\r\n3|null|0|0\r\n";
        let mut c = Cursor::new(data.as_bytes());
        let paras = DialogueParagraph::parse(&mut c, data.len() as u64).unwrap();

        assert_eq!(paras.len(), 3);
        assert_eq!(paras[0].text, "annulled");
        assert_eq!(paras[1].text, "nullified null");
        assert_eq!(paras[2].text, "");
    }

    /// A reader that keeps returning an I/O error once its data is exhausted
    /// (instead of `Ok(0)`). `BufRead::lines()` retries a failed read, so a
    /// parser that skips `Err` lines loops forever on this input.
    struct ErrAtEof {
        inner: Cursor<Vec<u8>>,
    }

    impl Read for ErrAtEof {
        fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
            if self.inner.position() as usize >= self.inner.get_ref().len() {
                return Err(std::io::Error::other("simulated persistent I/O error"));
            }
            self.inner.read(buf)
        }
    }

    impl Seek for ErrAtEof {
        fn seek(&mut self, pos: std::io::SeekFrom) -> std::io::Result<u64> {
            self.inner.seek(pos)
        }
    }

    #[test]
    fn test_parse_propagates_persistent_line_io_error() {
        let reader = ErrAtEof {
            inner: Cursor::new(b"1|Hello|0|0\n".to_vec()),
        };
        let err = DialogueParagraph::parse(&mut { reader }, 10)
            .expect_err("a persistent read error must abort the parse, not hang");
        assert_eq!(err.kind(), std::io::ErrorKind::Other);
    }
}
