//! Editable overview fields for the save-file viewer.
//!
//! The Overview section renders one `text_input` per entry of [`FIELDS`].
//! History field names carry an `overview:` prefix so undo/redo can route
//! them back to [`set`]: `overview:identity:<field>`,
//! `overview:character:<field>`, `overview:sprite_path:<index>`,
//! `overview:post_maps:<field>` and `overview:map_ids`.

use dispel_core::localization::TextEncoding;
use dispel_core::references::save_file::SaveFile;

/// Maximum encoded byte length of the player name buffer.
pub const PLAYER_NAME_MAX: usize = 11;
/// Maximum encoded byte length of the class-name buffer.
pub const RANK_TITLE_MAX: usize = 20;
/// Maximum encoded byte length of one sprite path buffer.
pub const SPRITE_PATH_MAX: usize = 60;

fn windows_1250_len(s: &str) -> usize {
    TextEncoding::Windows1250.encoding_rs().encode(s).0.len()
}

/// All editable overview fields as `(history field, display label)`.
pub static FIELDS: &[(&str, &str)] = &[
    ("overview:identity:player_name", "Player Name"),
    ("overview:identity:base_class_id", "Class ID"),
    ("overview:identity:rank_title", "Rank / Class Title"),
    (
        "overview:identity:selected_spell_ui_index",
        "Selected Spell UI Index",
    ),
    (
        "overview:character:character_position_x",
        "Position X (tile)",
    ),
    (
        "overview:character:character_position_y",
        "Position Y (tile)",
    ),
    ("overview:character:selected_spell_id", "Selected Spell ID"),
    ("overview:sprite_path:0", "Sprite Path 1"),
    ("overview:sprite_path:1", "Sprite Path 2"),
    ("overview:sprite_path:2", "Sprite Path 3"),
    ("overview:sprite_path:3", "Sprite Path 4"),
    ("overview:post_maps:game_version", "Game Version"),
    ("overview:post_maps:current_allmap_id", "AllMap.ini ID"),
    ("overview:post_maps:entrance_row_index", "Ref/Map.ini ID"),
    (
        "overview:post_maps:avatar_layer_index",
        "Reserved Header Word",
    ),
    (
        "overview:post_maps:monster_record_stride",
        "Monster Block Size",
    ),
    ("overview:post_maps:npc_record_stride", "NPC Block Size"),
    (
        "overview:post_maps:spell_state_stride",
        "Unused Object Block Size",
    ),
    (
        "overview:post_maps:extra_record_stride",
        "Extra Object Block Size",
    ),
    (
        "overview:post_maps:journal_block_count",
        "Visited Maps Count",
    ),
    ("overview:map_ids", "Visited Map IDs (comma-separated)"),
];

/// Whether `field` is an overview history field.
pub fn is_overview_field(field: &str) -> bool {
    field.starts_with("overview:")
}

/// Read an overview field as a string. Returns `None` for unknown names.
pub fn get(save: &SaveFile, field: &str) -> Option<String> {
    let rest = field.strip_prefix("overview:")?;
    if let Some(name) = rest.strip_prefix("identity:") {
        let id = &save.character_identity;
        return Some(match name {
            "player_name" => id.player_name.clone(),
            "base_class_id" => id.base_class_id.to_string(),
            "rank_title" => id.rank_title.clone(),
            "selected_spell_ui_index" => id.selected_spell_ui_index.to_string(),
            _ => return None,
        });
    }
    if let Some(name) = rest.strip_prefix("character:") {
        let c = &save.character;
        return Some(match name {
            "character_position_x" => c.character_position_x.to_string(),
            "character_position_y" => c.character_position_y.to_string(),
            "selected_spell_id" => c.selected_spell_id.to_string(),
            _ => return None,
        });
    }
    if let Some(index) = rest.strip_prefix("sprite_path:") {
        let index: usize = index.parse().ok()?;
        return save.sprite_paths.get(index).cloned();
    }
    if let Some(name) = rest.strip_prefix("post_maps:") {
        let p = &save.post_maps;
        return Some(match name {
            "game_version" => p.game_version.to_string(),
            "current_allmap_id" => p.current_allmap_id.to_string(),
            "entrance_row_index" => p.entrance_row_index.to_string(),
            "avatar_layer_index" => p.avatar_layer_index.to_string(),
            "monster_record_stride" => p.monster_record_stride.to_string(),
            "npc_record_stride" => p.npc_record_stride.to_string(),
            "spell_state_stride" => p.spell_state_stride.to_string(),
            "extra_record_stride" => p.extra_record_stride.to_string(),
            "journal_block_count" => p.journal_block_count.to_string(),
            _ => return None,
        });
    }
    if rest == "map_ids" {
        return Some(
            save.post_maps
                .map_ids
                .iter()
                .map(u32::to_string)
                .collect::<Vec<_>>()
                .join(", "),
        );
    }
    None
}

/// Parse `value` and assign it to the named overview field. String fields are
/// rejected when their WINDOWS-1250 encoding exceeds the fixed buffer.
pub fn set(save: &mut SaveFile, field: &str, value: &str) -> Result<(), String> {
    let rest = field
        .strip_prefix("overview:")
        .ok_or_else(|| format!("unknown overview field \"{field}\""))?;
    if let Some(name) = rest.strip_prefix("identity:") {
        let id = &mut save.character_identity;
        match name {
            "player_name" => {
                if windows_1250_len(value) > PLAYER_NAME_MAX {
                    return Err(format!(
                        "Player Name fits at most {PLAYER_NAME_MAX} bytes, got {}",
                        windows_1250_len(value)
                    ));
                }
                id.player_name = value.to_string();
            }
            "base_class_id" => {
                id.base_class_id = value
                    .parse()
                    .map_err(|_| format!("Class ID expects a u16 value, got \"{value}\""))?;
            }
            "rank_title" => {
                if windows_1250_len(value) > RANK_TITLE_MAX {
                    return Err(format!(
                        "Rank / Class Title fits at most {RANK_TITLE_MAX} bytes, got {}",
                        windows_1250_len(value)
                    ));
                }
                id.rank_title = value.to_string();
            }
            "selected_spell_ui_index" => {
                id.selected_spell_ui_index = value.parse().map_err(|_| {
                    format!("Selected Spell UI Index expects a u16 value, got \"{value}\"")
                })?;
            }
            _ => return Err(format!("unknown overview field \"{field}\"")),
        }
        return Ok(());
    }
    if let Some(name) = rest.strip_prefix("character:") {
        let c = &mut save.character;
        match name {
            "character_position_x" => {
                c.character_position_x = value
                    .parse()
                    .map_err(|_| format!("Position X expects an i16 value, got \"{value}\""))?;
            }
            "character_position_y" => {
                c.character_position_y = value
                    .parse()
                    .map_err(|_| format!("Position Y expects an i16 value, got \"{value}\""))?;
            }
            "selected_spell_id" => {
                c.selected_spell_id = value.parse().map_err(|_| {
                    format!("Selected Spell ID expects a u8 value, got \"{value}\"")
                })?;
            }
            _ => return Err(format!("unknown overview field \"{field}\"")),
        }
        return Ok(());
    }
    if let Some(index) = rest.strip_prefix("sprite_path:") {
        let index: usize = index
            .parse()
            .map_err(|_| format!("unknown overview field \"{field}\""))?;
        if windows_1250_len(value) > SPRITE_PATH_MAX {
            return Err(format!(
                "Sprite Path fits at most {SPRITE_PATH_MAX} bytes, got {}",
                windows_1250_len(value)
            ));
        }
        let path = save
            .sprite_paths
            .get_mut(index)
            .ok_or_else(|| format!("unknown overview field \"{field}\""))?;
        *path = value.to_string();
        return Ok(());
    }
    if let Some(name) = rest.strip_prefix("post_maps:") {
        let p = &mut save.post_maps;
        macro_rules! u32_field {
            ($field:ident, $label:expr) => {{
                p.$field = value.parse().map_err(|_| {
                    format!(
                        concat!($label, " expects a u32 value, got \"{value}\""),
                        value = value
                    )
                })?;
            }};
        }
        match name {
            "game_version" => {
                p.game_version = value
                    .parse()
                    .map_err(|_| format!("Game Version expects a f32 value, got \"{value}\""))?;
            }
            "current_allmap_id" => u32_field!(current_allmap_id, "AllMap.ini ID"),
            "entrance_row_index" => u32_field!(entrance_row_index, "Ref/Map.ini ID"),
            "avatar_layer_index" => u32_field!(avatar_layer_index, "Reserved Header Word"),
            "monster_record_stride" => u32_field!(monster_record_stride, "Monster Block Size"),
            "npc_record_stride" => u32_field!(npc_record_stride, "NPC Block Size"),
            "spell_state_stride" => u32_field!(spell_state_stride, "Unused Object Block Size"),
            "extra_record_stride" => u32_field!(extra_record_stride, "Extra Object Block Size"),
            "journal_block_count" => u32_field!(journal_block_count, "Visited Maps Count"),
            _ => return Err(format!("unknown overview field \"{field}\"")),
        }
        return Ok(());
    }
    if rest == "map_ids" {
        let mut ids = Vec::new();
        for part in value.split(',') {
            let part = part.trim();
            if part.is_empty() {
                continue;
            }
            ids.push(part.parse::<u32>().map_err(|_| {
                format!("Visited Map IDs expects comma-separated u32 values, got \"{part}\"")
            })?);
        }
        save.post_maps.map_ids = ids;
        return Ok(());
    }
    Err(format!("unknown overview field \"{field}\""))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn save() -> SaveFile {
        SaveFile {
            sprite_paths: vec!["a.spr".into(); 4],
            post_maps: dispel_core::references::save_file::PostMapsData {
                map_ids: vec![1, 2, 3],
                ..Default::default()
            },
            ..Default::default()
        }
    }

    #[test]
    fn overview_field_round_trip() {
        let mut s = save();
        assert_eq!(
            get(&s, "overview:identity:player_name"),
            Some(String::new())
        );
        set(&mut s, "overview:identity:player_name", "Hero").unwrap();
        assert_eq!(s.character_identity.player_name, "Hero");
        set(&mut s, "overview:post_maps:current_allmap_id", "7").unwrap();
        assert_eq!(s.post_maps.current_allmap_id, 7);
        set(&mut s, "overview:sprite_path:2", "x/y.spr").unwrap();
        assert_eq!(s.sprite_paths[2], "x/y.spr");
        set(&mut s, "overview:map_ids", "5, 6,7").unwrap();
        assert_eq!(s.post_maps.map_ids, vec![5, 6, 7]);
        assert_eq!(get(&s, "overview:map_ids"), Some("5, 6, 7".into()));
        set(&mut s, "overview:map_ids", "").unwrap();
        assert!(s.post_maps.map_ids.is_empty());
    }

    #[test]
    fn overview_string_length_limit_and_numeric_range() {
        let mut s = save();
        let long = "x".repeat(PLAYER_NAME_MAX + 1);
        assert!(set(&mut s, "overview:identity:player_name", &long).is_err());
        assert!(set(&mut s, "overview:identity:base_class_id", "70000").is_err());
        assert!(set(&mut s, "overview:map_ids", "1, nope").is_err());
        assert!(!is_overview_field("gold"));
        assert!(is_overview_field("overview:map_ids"));
    }
}
