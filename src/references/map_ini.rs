use std::path::Path;

use crate::references::extractor::Extractor;
use dispel_macros::{TextExtractor, TextRecordPatcher};
use rusqlite::{Connection, Result, params};
use serde::{Deserialize, Serialize};

/// Map.ini - Map Initialization Data
///
/// Stores specific properties and configuration for a single map.
///
/// Reads file: `Ref/Map.ini`
#[derive(Debug, Clone, Default, Serialize, Deserialize, TextExtractor, TextRecordPatcher)]
#[patcher(filename = "Map.ini")]
pub struct MapIni {
    /// Map ini identifier.
    #[extractor(field = 0)]
    pub id: i32,
    /// Event ID triggered when camera moves.
    #[extractor(field = 1)]
    pub event_id_on_camera_move: i32,
    /// Initial spawn X coordinate.
    #[extractor(field = 2)]
    pub start_pos_x: i32,
    /// Initial spawn Y coordinate.
    #[extractor(field = 3)]
    pub start_pos_y: i32,
    /// Target map ID to link to.
    #[extractor(field = 4)]
    pub map_id: i32,
    /// Monster placement .ref filename.
    #[extractor(field = 5, parse_null)]
    pub monsters_filename: Option<String>,
    /// NPC placement .ref filename.
    #[extractor(field = 6, parse_null)]
    pub npc_filename: Option<String>,
    /// Extra interactive objects .ref filename.
    #[extractor(field = 7, parse_null)]
    pub extra_filename: Option<String>,
    /// Audio track index for map background music.
    #[extractor(field = 8)]
    pub cd_music_track_number: i32,
}

pub fn read_map_ini(source_path: &Path) -> std::io::Result<Vec<MapIni>> {
    MapIni::read_file(source_path)
}

pub fn save_map_inis(conn: &mut Connection, map_inis: &[MapIni]) -> Result<()> {
    let tx = conn.transaction()?;
    {
        let mut stmt = tx.prepare(crate::database::insert_sql("map_inis"))?;
        for map_ini in map_inis {
            // Stored verbatim: 0 means "no camera-move event" but is real
            // file data, so it must survive the round-trip (no NULLing).
            stmt.execute(params![
                map_ini.id,
                map_ini.event_id_on_camera_move,
                map_ini.start_pos_x,
                map_ini.start_pos_y,
                map_ini.map_id,
                map_ini.monsters_filename,
                map_ini.npc_filename,
                map_ini.extra_filename,
                map_ini.cd_music_track_number,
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
    fn parse_entry_with_nulls() {
        let data = b"1,0,5,10,2,null,null,null,3\n";
        let mut c = Cursor::new(data.as_ref());
        let maps = MapIni::parse(&mut c, data.len() as u64).unwrap();
        assert_eq!(maps.len(), 1);
        assert_eq!(maps[0].id, 1);
        assert_eq!(maps[0].start_pos_x, 5);
        assert_eq!(maps[0].start_pos_y, 10);
        assert_eq!(maps[0].map_id, 2);
        assert_eq!(maps[0].cd_music_track_number, 3);
        assert!(maps[0].monsters_filename.is_none());
        assert!(maps[0].npc_filename.is_none());
    }

    #[test]
    fn test_save_map_inis_stores_camera_event_verbatim() {
        // 0 means "no camera-move event" but must be stored as 0, not NULL.
        let data = b"1,0,5,10,2,null,null,null,3\n2,1005,3,8,5,a.ref,b.ref,c.ref,7\n";
        let mut c = Cursor::new(data.as_ref());
        let maps = MapIni::parse(&mut c, data.len() as u64).unwrap();

        let mut conn = Connection::open_in_memory().unwrap();
        crate::database::create_all(&conn).unwrap();
        save_map_inis(&mut conn, &maps).unwrap();

        for (id, expected) in [(1, 0), (2, 1005)] {
            let stored: i32 = conn
                .query_row(
                    "SELECT event_id_on_camera_move FROM map_inis WHERE id = ?1",
                    [id],
                    |row| row.get(0),
                )
                .unwrap();
            assert_eq!(
                stored, expected,
                "event_id_on_camera_move for id {id} must be stored verbatim"
            );
        }
    }

    #[test]
    fn parse_entry_with_filenames() {
        let data = b"2,100,3,8,5,mon.ref,npc.ref,ext.ref,7\n";
        let mut c = Cursor::new(data.as_ref());
        let maps = MapIni::parse(&mut c, data.len() as u64).unwrap();
        assert_eq!(maps[0].monsters_filename.as_deref(), Some("mon.ref"));
        assert_eq!(maps[0].npc_filename.as_deref(), Some("npc.ref"));
        assert_eq!(maps[0].extra_filename.as_deref(), Some("ext.ref"));
    }

    #[test]
    fn parse_skips_comments_and_empty() {
        let data = b"; header\n\n1,0,0,0,1,null,null,null,1\n";
        let mut c = Cursor::new(data.as_ref());
        let maps = MapIni::parse(&mut c, data.len() as u64).unwrap();
        assert_eq!(maps.len(), 1);
    }

    #[test]
    fn serialize_round_trip() {
        let data = b"1,0,5,10,2,null,null,null,3\r\n";
        let mut c = Cursor::new(data.as_ref());
        let records = MapIni::parse(&mut c, data.len() as u64).unwrap();
        let mut out = Vec::new();
        MapIni::to_writer(&records, &mut out).unwrap();
        let mut c2 = Cursor::new(out.as_slice());
        let records2 = MapIni::parse(&mut c2, out.len() as u64).unwrap();
        assert_eq!(records.len(), records2.len());
        assert_eq!(records[0].id, records2[0].id);
        assert_eq!(records[0].map_id, records2[0].map_id);
        assert_eq!(
            records[0].cd_music_track_number,
            records2[0].cd_music_track_number
        );
    }
}
