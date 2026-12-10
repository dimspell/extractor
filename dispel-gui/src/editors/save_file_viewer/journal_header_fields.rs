//! Editable journal-header fields for the save-file viewer.
//!
//! The Journal section's Header tab edits the 42-byte [`JournalHeader`]:
//! the world-map view mode, the selected map layer, the active-section
//! scroll/selection/count triples, and the world-map marker discovery
//! flags. History fields use the `journal_header:<name>` prefix so
//! undo/redo can route edits back to [`set`].

use dispel_core::references::save_file::JournalHeader;

/// Editable header fields as `(history field, display label)`.
pub static HEADER_FIELDS: &[(&str, &str)] = &[
    ("journal_header:is_world_map_open", "World Map Open"),
    ("journal_header:selected_map_layer", "Selected Map Layer"),
    ("journal_header:active_section", "Active Section"),
    ("journal_header:first_visible_main", "First Visible (Main)"),
    ("journal_header:first_visible_side", "First Visible (Side)"),
    (
        "journal_header:first_visible_trade",
        "First Visible (Trade)",
    ),
    ("journal_header:selected_main", "Selected Entry (Main)"),
    ("journal_header:selected_side", "Selected Entry (Side)"),
    ("journal_header:selected_trade", "Selected Entry (Trade)"),
    ("journal_header:entry_count_main", "Entry Count (Main)"),
    ("journal_header:entry_count_side", "Entry Count (Side)"),
    ("journal_header:entry_count_trade", "Entry Count (Trade)"),
    (
        "journal_header:marker_layer_0",
        "World Map Discovered Locations (Tab 0)",
    ),
    (
        "journal_header:marker_layer_1",
        "World Map Discovered Locations (Tab 1)",
    ),
    (
        "journal_header:marker_layer_2",
        "World Map Discovered Locations (Tab 2)",
    ),
];

fn parse_u8(value: &str, label: &str) -> Result<u8, String> {
    value
        .parse()
        .map_err(|_| format!("{label} expects a u8 value, got \"{value}\""))
}

/// Parse a space-separated flag list into a fixed-size array.
fn parse_flag_list<const N: usize>(
    value: &str,
    label: &str,
    out: &mut [u8; N],
) -> Result<(), String> {
    let parts: Vec<&str> = value.split_whitespace().collect();
    if parts.len() != N {
        return Err(format!(
            "{label} expects {N} space-separated flags, got {}",
            parts.len()
        ));
    }
    for (slot, part) in out.iter_mut().zip(parts) {
        *slot = parse_u8(part, label)?;
    }
    Ok(())
}

fn flag_list<const N: usize>(flags: &[u8; N]) -> String {
    flags
        .iter()
        .map(u8::to_string)
        .collect::<Vec<_>>()
        .join(" ")
}

/// Read a journal-header field as a string. Returns `None` for unknown names.
pub fn get(header: &JournalHeader, field: &str) -> Option<String> {
    let rest = field.strip_prefix("journal_header:")?;
    let marker = &header.map_marker_discovery;
    Some(match rest {
        "is_world_map_open" => header.is_world_map_open.to_string(),
        "selected_map_layer" => header.selected_map_layer.to_string(),
        "active_section" => header.active_section.to_string(),
        "first_visible_main" => header.section_first_visible_entries[0].to_string(),
        "first_visible_side" => header.section_first_visible_entries[1].to_string(),
        "first_visible_trade" => header.section_first_visible_entries[2].to_string(),
        "selected_main" => header.section_selected_entries[0].to_string(),
        "selected_side" => header.section_selected_entries[1].to_string(),
        "selected_trade" => header.section_selected_entries[2].to_string(),
        "entry_count_main" => header.section_entry_counts[0].to_string(),
        "entry_count_side" => header.section_entry_counts[1].to_string(),
        "entry_count_trade" => header.section_entry_counts[2].to_string(),
        "marker_layer_0" => flag_list(&marker.layer_0),
        "marker_layer_1" => flag_list(&marker.layer_1),
        "marker_layer_2" => flag_list(&marker.layer_2),
        _ => return None,
    })
}

/// Parse `value` and assign it to the named journal-header field.
pub fn set(header: &mut JournalHeader, field: &str, value: &str) -> Result<(), String> {
    let rest = field
        .strip_prefix("journal_header:")
        .ok_or_else(|| format!("unknown journal header field \"{field}\""))?;
    let marker = &mut header.map_marker_discovery;
    match rest {
        "is_world_map_open" => header.is_world_map_open = parse_u8(value, "World Map Open")?,
        "selected_map_layer" => header.selected_map_layer = parse_u8(value, "Selected Map Layer")?,
        "active_section" => header.active_section = parse_u8(value, "Active Section")?,
        "first_visible_main" => {
            header.section_first_visible_entries[0] = parse_u8(value, "First Visible (Main)")?
        }
        "first_visible_side" => {
            header.section_first_visible_entries[1] = parse_u8(value, "First Visible (Side)")?
        }
        "first_visible_trade" => {
            header.section_first_visible_entries[2] = parse_u8(value, "First Visible (Trade)")?
        }
        "selected_main" => {
            header.section_selected_entries[0] = parse_u8(value, "Selected Entry (Main)")?
        }
        "selected_side" => {
            header.section_selected_entries[1] = parse_u8(value, "Selected Entry (Side)")?
        }
        "selected_trade" => {
            header.section_selected_entries[2] = parse_u8(value, "Selected Entry (Trade)")?
        }
        "entry_count_main" => {
            header.section_entry_counts[0] = parse_u8(value, "Entry Count (Main)")?
        }
        "entry_count_side" => {
            header.section_entry_counts[1] = parse_u8(value, "Entry Count (Side)")?
        }
        "entry_count_trade" => {
            header.section_entry_counts[2] = parse_u8(value, "Entry Count (Trade)")?
        }
        "marker_layer_0" => parse_flag_list(
            value,
            "World Map Discovered Locations (Tab 0)",
            &mut marker.layer_0,
        )?,
        "marker_layer_1" => parse_flag_list(
            value,
            "World Map Discovered Locations (Tab 1)",
            &mut marker.layer_1,
        )?,
        "marker_layer_2" => parse_flag_list(
            value,
            "World Map Discovered Locations (Tab 2)",
            &mut marker.layer_2,
        )?,
        _ => return Err(format!("unknown journal header field \"{field}\"")),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scalar_round_trip_and_validation() {
        let mut header = JournalHeader::default();
        set(&mut header, "journal_header:is_world_map_open", "1").unwrap();
        assert_eq!(header.is_world_map_open, 1);
        set(&mut header, "journal_header:selected_main", "7").unwrap();
        assert_eq!(header.section_selected_entries[0], 7);
        set(&mut header, "journal_header:entry_count_trade", "12").unwrap();
        assert_eq!(header.section_entry_counts[2], 12);
        assert_eq!(
            get(&header, "journal_header:entry_count_trade"),
            Some("12".into())
        );
        assert!(set(&mut header, "journal_header:active_section", "300").is_err());
        assert!(set(&mut header, "journal_header:active_section", "x").is_err());
        assert!(set(&mut header, "journal_header:nope", "1").is_err());
        assert_eq!(get(&header, "journal_header:nope"), None);
    }

    #[test]
    fn marker_flag_lists_round_trip_and_check_length() {
        let mut header = JournalHeader::default();
        let layer0 = "1 0 1 0 1 0 1 0 1 0";
        set(&mut header, "journal_header:marker_layer_0", layer0).unwrap();
        assert_eq!(header.map_marker_discovery.layer_0[0], 1);
        assert_eq!(header.map_marker_discovery.layer_0[9], 0);
        assert_eq!(
            get(&header, "journal_header:marker_layer_0"),
            Some(layer0.to_string())
        );
        let layer2 = "1 1 1 1 1 1 1";
        set(&mut header, "journal_header:marker_layer_2", layer2).unwrap();
        assert_eq!(
            get(&header, "journal_header:marker_layer_2"),
            Some(layer2.to_string())
        );
        // Wrong flag count and bad values are rejected.
        assert!(set(&mut header, "journal_header:marker_layer_0", "1 0 1").is_err());
        assert!(
            set(
                &mut header,
                "journal_header:marker_layer_2",
                "1 1 1 1 1 1 x"
            )
            .is_err()
        );
    }
}
