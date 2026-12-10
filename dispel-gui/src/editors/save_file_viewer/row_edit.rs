//! Generic per-row field editing for every viewer table, keyed by `TableKey`.
//!
//! Both the inspector (reads) and the `TableFieldChanged` update handler
//! (writes) go through these functions, so each table's field list, value
//! access, undo-history name, and cache rebuild are defined exactly once —
//! in that table's own `*_fields` module.

use dispel_core::SaveFile;

use crate::editors::save_file_viewer::message::TableKey;
use crate::editors::save_file_viewer::state::{PostEventTableKind, SaveFileViewerState};
use crate::editors::save_file_viewer::{
    event_journal_fields, inventory_fields, map_fields, party_fields, post_event_fields,
    runtime_fields, slot_fields, spell_fields, viewport_fields,
};

fn post_event_kind(key: TableKey) -> PostEventTableKind {
    PostEventTableKind::from_table_key(key).expect("post-event table key")
}

/// Editable `(name, label)` fields of a table's rows. The party-members table
/// additionally exposes the combat-snapshot fields (under a `snapshot:` name
/// prefix, see `party_fields::get_member_field`) when any member has one.
pub fn row_fields(save: &SaveFile, key: TableKey) -> Vec<(String, &'static str)> {
    let mut fields: Vec<(String, &'static str)> = match key {
        TableKey::Map(_, kind) => map_fields::fields(kind),
        TableKey::Inventory(cat) => inventory_fields::fields(cat),
        TableKey::Slot(kind) => slot_fields::fields(kind),
        TableKey::Events => event_journal_fields::event_fields(),
        TableKey::Spells => spell_fields::spell_fields(),
        TableKey::Journal(_) => event_journal_fields::journal_fields(),
        TableKey::Waypoints => runtime_fields::WAYPOINT_FIELDS,
        TableKey::ViewportCells => viewport_fields::CELL_FIELDS,
        TableKey::PartyMembers => party_fields::MEMBER_FIELDS,
        TableKey::WalkMilestones
        | TableKey::WalkCompletions
        | TableKey::CompanionPresence
        | TableKey::DismissedProgression => post_event_fields::table_fields(post_event_kind(key)),
    }
    .iter()
    .map(|(n, l)| (n.to_string(), *l))
    .collect();

    if key == TableKey::PartyMembers
        && save
            .party_members
            .iter()
            .any(|m| m.combat_snapshot.is_some())
    {
        fields.extend(
            party_fields::SNAPSHOT_FIELDS
                .iter()
                .map(|(n, l)| (format!("snapshot:{n}"), *l)),
        );
    }
    fields
}

/// Current serialized value of `field` on row `idx` (`""` when unknown).
pub fn row_get(save: &SaveFile, key: TableKey, idx: usize, field: &str) -> String {
    match key {
        TableKey::Map(map, kind) => save
            .maps
            .get(map)
            .and_then(|m| map_fields::get_field(m, kind, idx, field))
            .unwrap_or_default(),
        TableKey::Inventory(cat) => {
            inventory_fields::get_item_field(&save.inventory, cat, idx, field).unwrap_or_default()
        }
        TableKey::Slot(kind) => {
            slot_fields::get_slot_field(&save.inventory_slots, kind, idx, field).unwrap_or_default()
        }
        TableKey::Events => {
            event_journal_fields::get_event_field(&save.events, idx, field).unwrap_or_default()
        }
        TableKey::Spells => {
            spell_fields::get_spell_flag(&save.learned_spells, idx, field).unwrap_or_default()
        }
        TableKey::Journal(section) => {
            event_journal_fields::get_journal_field(&save.journal, section, idx, field)
                .unwrap_or_default()
        }
        TableKey::Waypoints => {
            runtime_fields::get_waypoint_field(&save.character_state.waypoint_data, idx, field)
                .unwrap_or_default()
        }
        TableKey::ViewportCells => {
            viewport_fields::get_cell(&save.map_viewport_state, idx, field).unwrap_or_default()
        }
        TableKey::PartyMembers => save
            .party_members
            .get(idx)
            .and_then(|m| party_fields::get_member_field(m, field))
            .unwrap_or_default(),
        TableKey::WalkMilestones
        | TableKey::WalkCompletions
        | TableKey::CompanionPresence
        | TableKey::DismissedProgression => {
            post_event_fields::get_table_field(&save.post_events, post_event_kind(key), idx, field)
                .unwrap_or_default()
        }
    }
}

/// Parse `value` and assign it to `field` on row `idx`.
pub fn row_set(
    save: &mut SaveFile,
    key: TableKey,
    idx: usize,
    field: &str,
    value: &str,
) -> Result<(), String> {
    match key {
        TableKey::Map(map, kind) => {
            let map_data = save
                .maps
                .get_mut(map)
                .ok_or_else(|| format!("map {map} is out of range"))?;
            map_fields::set_field(map_data, kind, idx, field, value)
        }
        TableKey::Inventory(cat) => {
            inventory_fields::set_item_field(&mut save.inventory, cat, idx, field, value)
        }
        TableKey::Slot(kind) => {
            slot_fields::set_slot_field(&mut save.inventory_slots, kind, idx, field, value)
        }
        TableKey::Events => {
            event_journal_fields::set_event_field(&mut save.events, idx, field, value)
        }
        TableKey::Spells => {
            spell_fields::set_spell_flag(&mut save.learned_spells, idx, field, value)
        }
        TableKey::Journal(section) => {
            event_journal_fields::set_journal_field(&mut save.journal, section, idx, field, value)
        }
        TableKey::Waypoints => runtime_fields::set_waypoint_field(
            &mut save.character_state.waypoint_data,
            idx,
            field,
            value,
        ),
        TableKey::ViewportCells => {
            viewport_fields::set_cell(&mut save.map_viewport_state, idx, field, value)
        }
        TableKey::PartyMembers => {
            let member = save
                .party_members
                .get_mut(idx)
                .ok_or_else(|| format!("party member {idx} is out of range"))?;
            party_fields::set_member_field(member, field, value)
        }
        TableKey::WalkMilestones
        | TableKey::WalkCompletions
        | TableKey::CompanionPresence
        | TableKey::DismissedProgression => post_event_fields::set_table_field(
            &mut save.post_events,
            post_event_kind(key),
            idx,
            field,
            value,
        ),
    }
}

/// Undo-history field name for an edit of `field` on row `idx`.
pub fn row_history_field(key: TableKey, idx: usize, field: &str) -> String {
    match key {
        TableKey::Map(map, kind) => map_fields::history_field(map, kind, idx, field),
        TableKey::Inventory(cat) => inventory_fields::history_field(cat, field),
        TableKey::Slot(kind) => slot_fields::history_field(kind, idx, field),
        TableKey::Events => event_journal_fields::event_history_field(idx, field),
        TableKey::Spells => spell_fields::history_field(idx, field),
        TableKey::Journal(section) => {
            event_journal_fields::journal_history_field(section, idx, field)
        }
        TableKey::Waypoints => runtime_fields::waypoint_history_field(idx, field),
        TableKey::ViewportCells => viewport_fields::cell_history_field(idx, field),
        TableKey::PartyMembers => party_fields::member_history_field(idx, field),
        TableKey::WalkMilestones
        | TableKey::WalkCompletions
        | TableKey::CompanionPresence
        | TableKey::DismissedProgression => {
            post_event_fields::history_field(post_event_kind(key), idx, field)
        }
    }
}

/// Rebuild the display caches affected by an edit to this table.
pub fn row_rebuild(state: &mut SaveFileViewerState, key: TableKey) {
    match key {
        TableKey::Map(..) => state.rebuild_maps_caches(),
        TableKey::Inventory(..) => state.rebuild_inventory_caches(),
        TableKey::Slot(..) => state.rebuild_slot_caches(),
        TableKey::Events => state.rebuild_events_caches(),
        TableKey::Spells => state.rebuild_spells_caches(),
        TableKey::Journal(..) => state.rebuild_journal_caches(),
        TableKey::Waypoints => state.rebuild_waypoint_cache(),
        TableKey::ViewportCells => state.rebuild_viewport_cell_cache(),
        TableKey::PartyMembers => state.rebuild_party_caches(),
        TableKey::WalkMilestones
        | TableKey::WalkCompletions
        | TableKey::CompanionPresence
        | TableKey::DismissedProgression => state.rebuild_post_event_caches(),
    }
}
