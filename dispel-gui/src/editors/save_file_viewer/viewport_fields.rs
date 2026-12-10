//! Editable saved-viewport fields for the save-file viewer.
//!
//! The Saved Viewport section has three editable groups, each with its own
//! history-field prefix so undo/redo can route edits back to [`set`]:
//!
//! * `viewport:<field>` — scalar viewport fields (clip/projection rects,
//!   scroll state) of [`MapViewportState`].
//! * `viewport_boundary:<index>:<field>` — one of the eight camera boundary
//!   tiles (`map_x`, `map_y`, `map_tile_index`).
//! * `viewport_cell:<index>:<field>` — one cached screen-to-map lookup cell
//!   (`screen_x`, `screen_y`, `map_x`, `map_y`, `map_tile_index`).

use dispel_core::references::save_file::map_viewport::{MapTileReference, MapViewportState};

/// Editable scalar viewport fields as `(history field, display label)`.
pub static VIEWPORT_FIELDS: &[(&str, &str)] = &[
    ("viewport:clip_left", "Clip Left"),
    ("viewport:clip_top", "Clip Top"),
    ("viewport:clip_right", "Clip Right"),
    ("viewport:clip_bottom", "Clip Bottom"),
    ("viewport:projection_left", "Projection Left"),
    ("viewport:projection_top", "Projection Top"),
    ("viewport:projection_right", "Projection Right"),
    ("viewport:projection_bottom", "Projection Bottom"),
    ("viewport:scroll_direction", "Scroll Direction"),
    ("viewport:smooth_scroll_offset_x", "Smooth Scroll Offset X"),
    ("viewport:smooth_scroll_offset_y", "Smooth Scroll Offset Y"),
    ("viewport:scroll_animation_frame", "Scroll Animation Frame"),
    (
        "viewport:scroll_animation_frame_count",
        "Scroll Animation Frame Count",
    ),
];

/// Editable boundary-tile fields.
pub static BOUNDARY_FIELDS: &[(&str, &str)] = &[
    ("map_x", "X"),
    ("map_y", "Y"),
    ("map_tile_index", "Tile Index"),
];

/// Editable viewport-cell fields.
pub static CELL_FIELDS: &[(&str, &str)] = &[
    ("screen_x", "Screen X"),
    ("screen_y", "Screen Y"),
    ("map_x", "Map X"),
    ("map_y", "Map Y"),
    ("map_tile_index", "Map Tile Index"),
];

/// History field name for a boundary-tile edit.
pub fn boundary_history_field(idx: usize, field: &str) -> String {
    format!("viewport_boundary:{idx}:{field}")
}

/// History field name for a viewport-cell edit.
pub fn cell_history_field(idx: usize, field: &str) -> String {
    format!("viewport_cell:{idx}:{field}")
}

/// Read a viewport field as a string. Returns `None` for unknown names.
pub fn get(vp: &MapViewportState, field: &str) -> Option<String> {
    let rest = field.strip_prefix("viewport:")?;
    let c = &vp.viewport_clip_rect;
    let p = &vp.map_projection_rect;
    Some(match rest {
        "clip_left" => c.left.to_string(),
        "clip_top" => c.top.to_string(),
        "clip_right" => c.right.to_string(),
        "clip_bottom" => c.bottom.to_string(),
        "projection_left" => p.left.to_string(),
        "projection_top" => p.top.to_string(),
        "projection_right" => p.right.to_string(),
        "projection_bottom" => p.bottom.to_string(),
        "scroll_direction" => vp.scroll_direction.to_string(),
        "smooth_scroll_offset_x" => vp.smooth_scroll_offset_x.to_string(),
        "smooth_scroll_offset_y" => vp.smooth_scroll_offset_y.to_string(),
        "scroll_animation_frame" => vp.scroll_animation_frame.to_string(),
        "scroll_animation_frame_count" => vp.scroll_animation_frame_count.to_string(),
        _ => return None,
    })
}

/// Read one boundary-tile field as a string.
pub fn get_boundary(tile: &MapTileReference, field: &str) -> Option<String> {
    Some(match field {
        "map_x" => tile.map_x.to_string(),
        "map_y" => tile.map_y.to_string(),
        "map_tile_index" => tile.map_tile_index.to_string(),
        _ => return None,
    })
}

/// Read one viewport-cell field as a string.
pub fn get_cell(vp: &MapViewportState, idx: usize, field: &str) -> Option<String> {
    let cell = vp.cells.get(idx)?;
    Some(match field {
        "screen_x" => cell.screen_x.to_string(),
        "screen_y" => cell.screen_y.to_string(),
        "map_x" => cell.map_x.to_string(),
        "map_y" => cell.map_y.to_string(),
        "map_tile_index" => cell.map_tile_index.to_string(),
        _ => return None,
    })
}

/// Parse `value` and assign it to the named viewport field.
pub fn set(vp: &mut MapViewportState, field: &str, value: &str) -> Result<(), String> {
    let rest = field
        .strip_prefix("viewport:")
        .ok_or_else(|| format!("unknown viewport field \"{field}\""))?;
    macro_rules! u32_field {
        ($target:expr, $label:expr) => {{
            *$target = value.parse().map_err(|_| {
                format!(
                    concat!($label, " expects a u32 value, got \"{value}\""),
                    value = value
                )
            })?;
        }};
    }
    match rest {
        "clip_left" => u32_field!(&mut vp.viewport_clip_rect.left, "Clip Left"),
        "clip_top" => u32_field!(&mut vp.viewport_clip_rect.top, "Clip Top"),
        "clip_right" => u32_field!(&mut vp.viewport_clip_rect.right, "Clip Right"),
        "clip_bottom" => u32_field!(&mut vp.viewport_clip_rect.bottom, "Clip Bottom"),
        "projection_left" => u32_field!(&mut vp.map_projection_rect.left, "Projection Left"),
        "projection_top" => u32_field!(&mut vp.map_projection_rect.top, "Projection Top"),
        "projection_right" => u32_field!(&mut vp.map_projection_rect.right, "Projection Right"),
        "projection_bottom" => u32_field!(&mut vp.map_projection_rect.bottom, "Projection Bottom"),
        "smooth_scroll_offset_x" => {
            u32_field!(&mut vp.smooth_scroll_offset_x, "Smooth Scroll Offset X")
        }
        "smooth_scroll_offset_y" => {
            u32_field!(&mut vp.smooth_scroll_offset_y, "Smooth Scroll Offset Y")
        }
        "scroll_animation_frame" => {
            u32_field!(&mut vp.scroll_animation_frame, "Scroll Animation Frame")
        }
        "scroll_animation_frame_count" => {
            u32_field!(
                &mut vp.scroll_animation_frame_count,
                "Scroll Animation Frame Count"
            )
        }
        "scroll_direction" => {
            vp.scroll_direction = value
                .parse()
                .map_err(|_| format!("Scroll Direction expects an i32 value, got \"{value}\""))?;
        }
        _ => return Err(format!("unknown viewport field \"{field}\"")),
    }
    Ok(())
}

/// Parse `value` and write it into boundary tile `idx`.
pub fn set_boundary(
    vp: &mut MapViewportState,
    idx: usize,
    field: &str,
    value: &str,
) -> Result<(), String> {
    let tile = vp
        .camera_boundary_tiles
        .get_mut(idx)
        .ok_or_else(|| format!("boundary tile {idx} is out of range"))?;
    macro_rules! u32_field {
        ($target:expr, $label:expr) => {{
            *$target = value.parse().map_err(|_| {
                format!(
                    concat!($label, " expects a u32 value, got \"{value}\""),
                    value = value
                )
            })?;
        }};
    }
    match field {
        "map_x" => u32_field!(&mut tile.map_x, "X"),
        "map_y" => u32_field!(&mut tile.map_y, "Y"),
        "map_tile_index" => u32_field!(&mut tile.map_tile_index, "Tile Index"),
        _ => return Err(format!("unknown boundary field \"{field}\"")),
    }
    Ok(())
}

/// Parse `value` and write it into viewport cell `idx`.
pub fn set_cell(
    vp: &mut MapViewportState,
    idx: usize,
    field: &str,
    value: &str,
) -> Result<(), String> {
    let cell = vp
        .cells
        .get_mut(idx)
        .ok_or_else(|| format!("viewport cell {idx} is out of range"))?;
    macro_rules! u32_field {
        ($target:expr, $label:expr) => {{
            *$target = value.parse().map_err(|_| {
                format!(
                    concat!($label, " expects a u32 value, got \"{value}\""),
                    value = value
                )
            })?;
        }};
    }
    match field {
        "screen_x" => u32_field!(&mut cell.screen_x, "Screen X"),
        "screen_y" => u32_field!(&mut cell.screen_y, "Screen Y"),
        "map_x" => u32_field!(&mut cell.map_x, "Map X"),
        "map_y" => u32_field!(&mut cell.map_y, "Map Y"),
        "map_tile_index" => u32_field!(&mut cell.map_tile_index, "Map Tile Index"),
        _ => return Err(format!("unknown viewport cell field \"{field}\"")),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn viewport_scalar_round_trip_and_range_check() {
        let mut vp = MapViewportState::default();
        set(&mut vp, "viewport:clip_left", "12").unwrap();
        assert_eq!(vp.viewport_clip_rect.left, 12);
        set(&mut vp, "viewport:scroll_direction", "-1").unwrap();
        assert_eq!(vp.scroll_direction, -1);
        assert!(set(&mut vp, "viewport:clip_left", "-5").is_err());
        assert!(set(&mut vp, "viewport:nope", "1").is_err());
        assert_eq!(get(&vp, "viewport:scroll_direction"), Some("-1".into()));
    }

    #[test]
    fn boundary_and_cell_round_trip() {
        let mut vp = MapViewportState::default();
        set_boundary(&mut vp, 3, "map_x", "44").unwrap();
        assert_eq!(vp.camera_boundary_tiles[3].map_x, 44);
        assert_eq!(
            get_boundary(&vp.camera_boundary_tiles[3], "map_x"),
            Some("44".into())
        );
        assert!(set_boundary(&mut vp, 8, "map_x", "1").is_err());

        set_cell(&mut vp, 10, "map_tile_index", "999").unwrap();
        assert_eq!(vp.cells[10].map_tile_index, 999);
        assert_eq!(get_cell(&vp, 10, "map_tile_index"), Some("999".into()));
        assert!(set_cell(&mut vp, 10, "nope", "1").is_err());
        assert!(set_cell(&mut vp, 500, "map_x", "1").is_err());
        assert_eq!(
            boundary_history_field(3, "map_x"),
            "viewport_boundary:3:map_x"
        );
        assert_eq!(cell_history_field(10, "map_y"), "viewport_cell:10:map_y");
    }
}
