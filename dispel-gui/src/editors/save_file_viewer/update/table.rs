use std::collections::HashMap;

use crate::editors::save_file_viewer::state::{
    InventoryCategory, JournalSection, MapsDisplayCaches, MapsTableKind, SaveFileViewerState,
    SlotTableKind,
};

/// Apply a single cursor-move event to whichever table resize is active.
/// Narrows the unified `state.resizing` to the relevant table state.
pub fn apply_resize_cursor(state: &mut SaveFileViewerState, x: f32) {
    let drag = match state.resizing.as_mut() {
        Some(d) => d,
        None => return,
    };
    let anchor_x = match drag.anchor_cursor_x {
        Some(ax) => ax,
        None => {
            drag.anchor_cursor_x = Some(x);
            return;
        }
    };
    let new_width = (drag.anchor_width + (x - anchor_x)).clamp(COL_WIDTH_MIN, COL_WIDTH_MAX);

    let key = drag.key;
    let col = drag.col;
    if let Some(ts) = super::filter::table_state_mut(state, key)
        && let Some(w) = ts.column_widths.get_mut(col)
    {
        *w = new_width;
    }
}

/// Render raw bytes as uppercase, space-separated hex (e.g. "DE AD BE EF").
pub fn hex_bytes(v: &[u8]) -> String {
    v.iter()
        .map(|b| format!("{:02X}", b))
        .collect::<Vec<_>>()
        .join(" ")
}

/// Clamp bounds for column resize widths.
pub const COL_WIDTH_MIN: f32 = 24.0;
pub const COL_WIDTH_MAX: f32 = 600.0;

/// Return the (immutable) indices slice for a given map table kind.
pub fn maps_table_indices(cache: &MapsDisplayCaches, kind: MapsTableKind) -> &[usize] {
    match kind {
        MapsTableKind::Monsters => &cache.monsters_indices,
        MapsTableKind::Npcs => &cache.npcs_indices,
        MapsTableKind::ExtraObjects => &cache.extra_objects_indices,
        MapsTableKind::Weapon => &cache.draw_items_weapon_indices,
        MapsTableKind::Heal => &cache.draw_items_heal_indices,
        MapsTableKind::Edit => &cache.draw_items_edit_indices,
        MapsTableKind::Misc => &cache.draw_items_misc_indices,
        MapsTableKind::Event => &cache.draw_items_event_indices,
        MapsTableKind::PendingPlacements => &cache.pending_placements_indices,
    }
}

/// Return the (immutable rows, mutable indices) pair for a given map table
/// kind. The two borrows are disjoint fields of `MapsDisplayCaches`.
pub fn maps_table_data(
    cache: &mut MapsDisplayCaches,
    kind: MapsTableKind,
) -> (&[Vec<String>], &mut Vec<usize>) {
    match kind {
        MapsTableKind::Monsters => (&cache.monsters, &mut cache.monsters_indices),
        MapsTableKind::Npcs => (&cache.npcs, &mut cache.npcs_indices),
        MapsTableKind::ExtraObjects => (&cache.extra_objects, &mut cache.extra_objects_indices),
        MapsTableKind::Weapon => (
            &cache.draw_items_weapon,
            &mut cache.draw_items_weapon_indices,
        ),
        MapsTableKind::Heal => (&cache.draw_items_heal, &mut cache.draw_items_heal_indices),
        MapsTableKind::Edit => (&cache.draw_items_edit, &mut cache.draw_items_edit_indices),
        MapsTableKind::Misc => (&cache.draw_items_misc, &mut cache.draw_items_misc_indices),
        MapsTableKind::Event => (&cache.draw_items_event, &mut cache.draw_items_event_indices),
        MapsTableKind::PendingPlacements => (
            &cache.pending_placements,
            &mut cache.pending_placements_indices,
        ),
    }
}

/// Return the (immutable rows, mutable indices) pair for a given character
/// table kind. The two borrows are disjoint fields of the two HashMaps.
pub fn character_table_data<'a>(
    cache: &'a mut HashMap<SlotTableKind, Vec<Vec<String>>>,
    indices: &'a mut HashMap<SlotTableKind, Vec<usize>>,
    kind: SlotTableKind,
) -> (&'a [Vec<String>], &'a mut Vec<usize>) {
    let rows = cache.get(&kind).map(|v| &v[..]).unwrap_or(&[]);
    let idx = indices.get_mut(&kind).expect("character indices missing");
    (rows, idx)
}

/// Return the (immutable rows, mutable indices) pair for a given inventory
/// category. The two borrows are disjoint fields of the two HashMaps.
pub fn inventory_table_data<'a>(
    cache: &'a mut HashMap<InventoryCategory, Vec<Vec<String>>>,
    indices: &'a mut HashMap<InventoryCategory, Vec<usize>>,
    cat: InventoryCategory,
) -> (&'a [Vec<String>], &'a mut Vec<usize>) {
    let rows = cache.get(&cat).map(|v| &v[..]).unwrap_or(&[]);
    let idx = indices.get_mut(&cat).expect("inventory indices missing");
    (rows, idx)
}

/// Return the (immutable rows, mutable indices) pair for the events table.
pub fn events_table_data<'a>(
    cache: &'a mut [Vec<String>],
    indices: &'a mut Vec<usize>,
) -> (&'a [Vec<String>], &'a mut Vec<usize>) {
    (&cache[..], indices)
}

/// Return the (immutable rows, mutable indices) pair for a journal table.
pub fn journal_table_data<'a>(
    cache: &'a mut HashMap<JournalSection, Vec<Vec<String>>>,
    indices: &'a mut HashMap<JournalSection, Vec<usize>>,
    section: JournalSection,
) -> (&'a [Vec<String>], &'a mut Vec<usize>) {
    let rows = cache.get(&section).map(|v| &v[..]).unwrap_or(&[]);
    let idx = indices.get_mut(&section).expect("journal indices missing");
    (rows, idx)
}

/// Auto-size a column to fit the longest visible cell value plus the column
/// header label, clamped to [`COL_WIDTH_MIN`, `COL_WIDTH_MAX`].
///
/// Uses a fixed per-character width of 7px + 16px padding, matching the
/// standard spreadsheet editor's [`SpreadsheetState::auto_size_column`].
pub fn auto_size_column(rows: &[Vec<String>], indices: &[usize], col: usize, header: &str) -> f32 {
    let mut max_chars = header.chars().count().max(1);
    for &idx in indices {
        if let Some(cell) = rows.get(idx).and_then(|r| r.get(col)) {
            let chars = cell.chars().count();
            if chars > max_chars {
                max_chars = chars;
            }
        }
    }
    ((max_chars as f32) * 7.0 + 16.0).clamp(COL_WIDTH_MIN, COL_WIDTH_MAX)
}

/// Return the display rows slice for a given map table kind (immutable).
pub fn maps_table_rows(cache: &MapsDisplayCaches, kind: MapsTableKind) -> &[Vec<String>] {
    match kind {
        MapsTableKind::Monsters => &cache.monsters,
        MapsTableKind::Npcs => &cache.npcs,
        MapsTableKind::ExtraObjects => &cache.extra_objects,
        MapsTableKind::Weapon => &cache.draw_items_weapon,
        MapsTableKind::Heal => &cache.draw_items_heal,
        MapsTableKind::Edit => &cache.draw_items_edit,
        MapsTableKind::Misc => &cache.draw_items_misc,
        MapsTableKind::Event => &cache.draw_items_event,
        MapsTableKind::PendingPlacements => &cache.pending_placements,
    }
}

/// Build the display rows for one inventory category. The column order matches
/// `InventoryCategory::default_columns` exactly (including the reserved-word
/// columns the table still displays).
pub fn inventory_rows(
    cat: InventoryCategory,
    inv: &dispel_core::references::save_file::InventoryData,
) -> Vec<Vec<String>> {
    match cat {
        InventoryCategory::Weapon => inv
            .weapon_items
            .iter()
            .map(|i| {
                vec![
                    i.name.clone(),
                    i.description.clone(),
                    i.base_price.to_string(),
                    i.weapon_item_id.to_string(),
                    i.health_points.to_string(),
                    i.mana_points.to_string(),
                    i.strength.to_string(),
                    i.agility.to_string(),
                    i.wisdom.to_string(),
                    i.constitution.to_string(),
                    i.to_dodge.to_string(),
                    i.to_hit.to_string(),
                    i.attack.to_string(),
                    i.defense.to_string(),
                    i.magical_strength.to_string(),
                    i.modification_budget.to_string(),
                    i.weapon_proc.to_string(),
                    i.req_strength.to_string(),
                    i.req_agility.to_string(),
                    i.req_wisdom.to_string(),
                    i.req_constitution.to_string(),
                    i.item_category.to_string(),
                    i.inventory_instance_id.to_string(),
                ]
            })
            .collect(),
        InventoryCategory::Heal => inv
            .heal_items
            .iter()
            .map(|i| {
                vec![
                    i.name.clone(),
                    i.description.clone(),
                    i.base_price.to_string(),
                    i.heal_item_id.to_string(),
                    i.health_points.to_string(),
                    i.mana_points.to_string(),
                    i.restore_full_health.to_string(),
                    i.restore_full_mana.to_string(),
                    i.poison_heal.to_string(),
                    i.cures_paralysis.to_string(),
                    i.polimorph_heal.to_string(),
                    i.reserved_0xf9.to_string(),
                    i.item_category.to_string(),
                    i.inventory_record_index.to_string(),
                    hex_bytes(&i.reserved_runtime_bytes),
                ]
            })
            .collect(),
        InventoryCategory::Edit => inv
            .edit_items
            .iter()
            .map(|i| {
                vec![
                    i.name.clone(),
                    i.description.clone(),
                    i.base_price.to_string(),
                    i.edit_item_id.to_string(),
                    i.health_points.to_string(),
                    i.mana_points.to_string(),
                    i.strength.to_string(),
                    i.agility.to_string(),
                    i.wisdom.to_string(),
                    i.constitution.to_string(),
                    i.to_dodge.to_string(),
                    i.to_hit.to_string(),
                    i.offense.to_string(),
                    i.defense.to_string(),
                    i.magical_power.to_string(),
                    i.modification_cost.to_string(),
                    i.reserved_0x108.to_string(),
                    i.modifies_item.to_string(),
                    i.additional_effect.to_string(),
                    i.item_category.to_string(),
                    i.inventory_record_index.to_string(),
                ]
            })
            .collect(),
        InventoryCategory::Event => inv
            .event_items
            .iter()
            .map(|i| {
                vec![
                    i.name.clone(),
                    i.description.clone(),
                    i.base_price.to_string(),
                    i.event_item_id.to_string(),
                    i.item_category.to_string(),
                    i.inventory_record_index.to_string(),
                ]
            })
            .collect(),
        InventoryCategory::Misc => inv
            .misc_items
            .iter()
            .map(|i| {
                vec![
                    i.name.clone(),
                    i.description.clone(),
                    i.base_price.to_string(),
                    i.unassigned_word.to_string(),
                    i.misc_item_id.to_string(),
                    i.item_category.to_string(),
                    i.inventory_record_index.to_string(),
                    i.inventory_instance_id.to_string(),
                ]
            })
            .collect(),
    }
}

/// Build the display rows for one character slot table (column order matches
/// `SlotTableKind::default_columns`).
pub fn character_rows(
    kind: SlotTableKind,
    slots: &dispel_core::references::save_file::InventorySlots,
) -> Vec<Vec<String>> {
    match kind {
        SlotTableKind::Equipment => slots
            .equipped_equipment
            .iter()
            .map(|s| {
                vec![
                    s.panel_slot_marker.to_string(),
                    s.weapon_catalog_index.to_string(),
                    s.weapon_inventory_instance_id.to_string(),
                ]
            })
            .collect(),
        SlotTableKind::BeltPotions => slots
            .belt_potions
            .iter()
            .map(|s| {
                vec![
                    s.item_category.to_string(),
                    s.item_catalog_index.to_string(),
                    s.icon_x.to_string(),
                    s.icon_y.to_string(),
                ]
            })
            .collect(),
        SlotTableKind::InventoryPlacement => slots
            .inventory_placement
            .iter()
            .map(|e| {
                vec![
                    e.item_category.to_string(),
                    e.item_catalog_index.to_string(),
                    e.icon_x.to_string(),
                    e.icon_y.to_string(),
                    e.item_instance_index.to_string(),
                ]
            })
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::hex_bytes;

    #[test]
    fn hex_bytes_empty() {
        assert_eq!(hex_bytes(&[]), "");
    }

    #[test]
    fn hex_bytes_single_byte() {
        assert_eq!(hex_bytes(&[0xDE]), "DE");
    }

    #[test]
    fn hex_bytes_multiple_bytes() {
        assert_eq!(hex_bytes(&[0xDE, 0xAD, 0xBE, 0xEF]), "DE AD BE EF");
    }

    #[test]
    fn hex_bytes_leading_zero() {
        assert_eq!(hex_bytes(&[0x00, 0xFF, 0x01]), "00 FF 01");
    }
}
