//! Editable runtime fields for the save-file viewer.
//!
//! The Runtime → Overview sub-view renders one `text_input` per entry of
//! [`RUNTIME_FIELDS`] (bound to [`CharacterState`]) plus the waypoint table
//! (each 8-byte waypoint record is `{u32 x, u32 y}`, little-endian).
//! Values are read/written as strings and parsed per field type, mirroring
//! the `EditableRecord` get/set idiom of the standard database editors.

use dispel_core::references::save_file::CharacterState;

macro_rules! runtime_fields {
    ($($(#[$meta:meta])* $name:ident : $ty:ty => $label:expr),* $(,)?) => {
        /// Editable runtime fields as `(field name, display label)`, in display order.
        pub static RUNTIME_FIELDS: &[(&str, &str)] = &[$((stringify!($name), $label)),*];

        /// Whether `name` is one of the runtime fields.
        pub fn is_runtime_field(name: &str) -> bool {
            RUNTIME_FIELDS.iter().any(|(n, _)| *n == name)
        }

        /// Read a runtime field as a string. Returns `None` for unknown names.
        pub fn get_runtime_field(c: &CharacterState, name: &str) -> Option<String> {
            match name {
                $(stringify!($name) => Some(c.$name.to_string()),)*
                _ => None,
            }
        }

        /// Parse `value` and assign it to the named runtime field. The target
        /// type's `FromStr` performs the range check (e.g. `u8` rejects 300).
        pub fn set_runtime_field(
            c: &mut CharacterState,
            name: &str,
            value: &str,
        ) -> Result<(), String> {
            match name {
                $(
                    stringify!($name) => {
                        c.$name = value.parse::<$ty>().map_err(|_| {
                            format!("{} expects a {} value, got \"{}\"", $label, stringify!($ty), value)
                        })?;
                        Ok(())
                    }
                )*
                _ => Err(format!("unknown runtime field \"{name}\"")),
            }
        }
    };
}

runtime_fields! {
    // Item serials
    event_items_serial: u16 => "Event Item Serial",
    misc_items_serial: u16 => "Misc Item Serial",
    edit_items_serial: u16 => "Edit Item Serial",
    weapon_items_serial: u16 => "Weapon Item Serial",
    heal_items_serial: u16 => "Heal Item Serial",
    // Path & movement
    animation_mode: u32 => "Animation Mode",
    waypoint_index: u32 => "Waypoint Index",
    waypoint_count: u32 => "Waypoint Count",
    move_requested: u8 => "Move Requested",
    click_target_x: u32 => "Click Target X",
    click_target_y: u32 => "Click Target Y",
    store_ui_input_gate: u8 => "Store UI Input Gate",
    // Teleport & warp
    spell_targeting_latch: u8 => "Spell Targeting Latch",
    warp_armed: u8 => "Warp Armed",
    warp_execute: u8 => "Warp Execute",
    status_form_sprite_id: u16 => "Status Form Sprite ID",
    teleport_target_x: u32 => "Teleport Target X",
    teleport_target_y: u32 => "Teleport Target Y",
    destination_map_id: u32 => "Destination Map ID",
    // Scripted move & titles
    scripted_move_halt_at_arrival: u8 => "Halt At Arrival",
    scripted_move_mode: u8 => "Scripted Move Mode",
    title_tier: u8 => "Title Tier",
    self_target_latch: u8 => "Self Target Latch",
    title_attack_bonus: u8 => "Title Attack Bonus",
    title_defense_bonus: u8 => "Title Defense Bonus",
    title_accuracy_bonus: u8 => "Title Accuracy Bonus",
    title_dodge_bonus: u8 => "Title Dodge Bonus",
    title_magic_bonus: u8 => "Title Magic Bonus",
    // Interaction & latches
    inventory_instance_id_next: u32 => "Instance ID Next",
    ceremony_lock: u8 => "Ceremony Lock",
    freeze_latch: u8 => "Freeze Latch",
    // Action & animation
    entity_action_state: u32 => "Entity Action State",
    animation_step_index: u32 => "Animation Step Index",
    animation_step_limit: u32 => "Animation Step Limit",
    // Position & scratch
    screen_anchor_x: u32 => "Screen Anchor X",
    screen_anchor_y: u32 => "Screen Anchor Y",
    pathfinding_scratch_a: u32 => "Pathfinding Scratch A",
    pathfinding_scratch_b: u32 => "Pathfinding Scratch B",
    reserved_500: u32 => "Reserved (0x500)",
}

/// One waypoint record is 8 bytes: `{u32 x, u32 y}` little-endian.
pub const WAYPOINT_RECORD_SIZE: usize = 8;

/// Editable waypoint fields as `(field name, display label)`.
pub static WAYPOINT_FIELDS: &[(&str, &str)] = &[("x", "X"), ("y", "Y")];

/// History field name for a waypoint edit: `waypoint:<index>:<field>`.
pub fn waypoint_history_field(idx: usize, field: &str) -> String {
    format!("waypoint:{idx}:{field}")
}

/// Parse a waypoint history field back into `(index, field)`.
pub fn parse_waypoint_history_field(field: &str) -> Option<(usize, String)> {
    let rest = field.strip_prefix("waypoint:")?;
    let (idx, field) = rest.split_once(':')?;
    Some((idx.parse().ok()?, field.to_string()))
}

/// Read one waypoint field as a string. Returns `None` for unknown fields
/// or an out-of-range index.
pub fn get_waypoint_field(data: &[u8], idx: usize, field: &str) -> Option<String> {
    let chunk = data.get(idx * WAYPOINT_RECORD_SIZE..(idx + 1) * WAYPOINT_RECORD_SIZE)?;
    let offset = match field {
        "x" => 0,
        "y" => 4,
        _ => return None,
    };
    let bytes: [u8; 4] = chunk[offset..offset + 4].try_into().ok()?;
    Some(u32::from_le_bytes(bytes).to_string())
}

/// Parse `value` and write it into waypoint record `idx`. The record layout
/// is fixed (`{u32 x, u32 y}`), so only the two named fields are writable.
pub fn set_waypoint_field(
    data: &mut [u8],
    idx: usize,
    field: &str,
    value: &str,
) -> Result<(), String> {
    let offset = match field {
        "x" => 0,
        "y" => 4,
        _ => return Err(format!("unknown waypoint field \"{field}\"")),
    };
    let start = idx * WAYPOINT_RECORD_SIZE + offset;
    let end = start + 4;
    let Some(chunk) = data.get_mut(start..end) else {
        return Err(format!("waypoint {idx} is out of range"));
    };
    let parsed: u32 = value
        .parse()
        .map_err(|_| format!("Waypoint {} expects a u32 value, got \"{}\"", field, value))?;
    chunk.copy_from_slice(&parsed.to_le_bytes());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runtime_field_round_trip_and_range_check() {
        let mut c = CharacterState::default();
        assert!(set_runtime_field(&mut c, "gold", "1",).is_err());
        assert!(set_runtime_field(&mut c, "waypoint_index", "7").is_ok());
        assert_eq!(c.waypoint_index, 7);
        assert_eq!(get_runtime_field(&c, "waypoint_index"), Some("7".into()));
        assert!(set_runtime_field(&mut c, "move_requested", "300").is_err());
        assert_eq!(c.move_requested, 0);
        assert!(!is_runtime_field("gold"));
        assert!(is_runtime_field("screen_anchor_y"));
    }

    #[test]
    fn waypoint_field_round_trip_writes_le_bytes() {
        let mut data = vec![0u8; 16];
        set_waypoint_field(&mut data, 1, "x", "4660").unwrap();
        set_waypoint_field(&mut data, 1, "y", "22136").unwrap();
        assert_eq!(&data[8..12], &4660u32.to_le_bytes());
        assert_eq!(&data[12..16], &22136u32.to_le_bytes());
        assert_eq!(get_waypoint_field(&data, 1, "x"), Some("4660".into()));
        assert_eq!(get_waypoint_field(&data, 1, "y"), Some("22136".into()));
        assert!(set_waypoint_field(&mut data, 1, "z", "1").is_err());
        assert!(set_waypoint_field(&mut data, 5, "x", "1").is_err());
    }

    #[test]
    fn waypoint_history_field_round_trip() {
        let f = waypoint_history_field(3, "x");
        assert_eq!(parse_waypoint_history_field(&f), Some((3, "x".into())));
        assert_eq!(parse_waypoint_history_field("gold"), None);
        assert_eq!(parse_waypoint_history_field("slot:Equipment:0:x"), None);
    }
}
