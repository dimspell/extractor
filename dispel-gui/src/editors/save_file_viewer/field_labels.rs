//! Human-readable labels for history field names.
//!
//! Edit handlers store machine routing names in the undo history
//! (`overview:post_maps:current_allmap_id`, `party:1:level`, …). Status
//! messages and the history panel should show the display label instead, so
//! every field module's `(name, label)` list is resolved here. Unknown
//! fields fall back to the raw name at the call site.

use crate::editors::save_file_viewer::{
    edit_fields, event_journal_fields, inventory_fields, journal_header_fields, map_fields,
    overview_fields, party_fields, post_event_fields, runtime_fields, slot_fields, spell_fields,
    viewport_fields,
};

fn find<'a>(list: &'a [(&'a str, &'a str)], name: &str) -> Option<&'a str> {
    list.iter().find(|(n, _)| *n == name).map(|(_, l)| *l)
}

/// Resolve a history field name to its display label.
pub fn field_label(field: &str) -> Option<&'static str> {
    if field == party_fields::COUNT_FIELD {
        return Some("Party Members Count");
    }
    if field.starts_with("overview:") {
        return find(overview_fields::FIELDS, field);
    }
    if field.starts_with("viewport:") {
        return find(viewport_fields::VIEWPORT_FIELDS, field);
    }
    if field.starts_with("journal_header:") {
        return find(journal_header_fields::HEADER_FIELDS, field);
    }
    if let Some(rest) = field.strip_prefix("viewport_boundary:") {
        let (_, name) = rest.split_once(':')?;
        return find(viewport_fields::BOUNDARY_FIELDS, name);
    }
    if let Some(rest) = field.strip_prefix("viewport_cell:") {
        let (_, name) = rest.split_once(':')?;
        return find(viewport_fields::CELL_FIELDS, name);
    }
    if let Some(rest) = field.strip_prefix("waypoint:") {
        let (_, name) = rest.split_once(':')?;
        return find(runtime_fields::WAYPOINT_FIELDS, name);
    }
    if let Some(rest) = field.strip_prefix("party:") {
        let (_, name) = rest.split_once(':')?;
        if let Some(snap) = name.strip_prefix("snapshot:") {
            return find(party_fields::SNAPSHOT_FIELDS, snap);
        }
        return find(party_fields::MEMBER_FIELDS, name);
    }
    if let Some((kind, _, name)) = slot_fields::parse_history_field(field) {
        return find(slot_fields::fields(kind), &name);
    }
    match map_fields::parse_history_field(field) {
        Some(map_fields::MapHistoryField::Table(_, kind, _, name)) => {
            return find(map_fields::fields(kind), &name);
        }
        Some(map_fields::MapHistoryField::Trailer(_, name)) => {
            return find(map_fields::TRAILER_FIELDS, &name);
        }
        None => {}
    }
    if let Some((cat, name)) = inventory_fields::parse_history_field(field) {
        return find(inventory_fields::fields(cat), &name);
    }
    match event_journal_fields::parse_history_field(field) {
        Some(event_journal_fields::RecordHistoryField::Event(_, name)) => {
            return find(event_journal_fields::event_fields(), &name);
        }
        Some(event_journal_fields::RecordHistoryField::Journal(_, _, name)) => {
            return find(event_journal_fields::journal_fields(), &name);
        }
        None => {}
    }
    match spell_fields::parse_history_field(field) {
        Some(spell_fields::SpellHistoryField::Slot(_, name)) => {
            return find(spell_fields::spell_fields(), &name);
        }
        Some(spell_fields::SpellHistoryField::UiIndex) => return Some("Selected Spell UI Index"),
        None => {}
    }
    match post_event_fields::parse_history_field(field) {
        Some(post_event_fields::PostHistoryField::Scalar(name)) => {
            return find(post_event_fields::SCALAR_FIELDS, &name);
        }
        Some(post_event_fields::PostHistoryField::Table(kind, _, name)) => {
            return find(post_event_fields::fields(kind), &name);
        }
        None => {}
    }
    find(edit_fields::STAT_FIELDS, field).or_else(|| find(runtime_fields::RUNTIME_FIELDS, field))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn field_label_resolves_prefixed_and_plain_names() {
        assert_eq!(field_label("gold"), Some("Gold"));
        assert_eq!(field_label("waypoint_index"), Some("Waypoint Index"));
        assert_eq!(
            field_label("overview:post_maps:current_allmap_id"),
            Some("AllMap.ini ID")
        );
        assert_eq!(field_label("viewport:clip_left"), Some("Clip Left"));
        assert_eq!(
            field_label("journal_header:is_world_map_open"),
            Some("World Map Open")
        );
        assert_eq!(
            field_label("journal_header:marker_layer_2"),
            Some("World Map Discovered Locations (Tab 2)")
        );
        assert_eq!(field_label("viewport_cell:3:map_x"), Some("Map X"));
        assert_eq!(field_label("viewport_boundary:1:map_y"), Some("Y"));
        assert_eq!(field_label("waypoint:2:x"), Some("X"));
        assert_eq!(field_label("party:count"), Some("Party Members Count"));
        assert_eq!(field_label("party:1:level"), Some("Level"));
        assert_eq!(
            field_label("party:0:snapshot:strength"),
            Some("Snapshot Strength")
        );
        assert_eq!(
            field_label("slot:Equipment:0:weapon_catalog_index"),
            Some("Item Catalog Index")
        );
        assert_eq!(
            field_label("map_trailer:0:pending_target_object_id"),
            Some("Pending Target Object ID")
        );
        assert_eq!(field_label("unknown_field"), None);
    }
}
