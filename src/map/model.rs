use byteorder::{LittleEndian, ReadBytesExt};
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::{BufReader, Result};

use super::types::{TILE_HEIGHT_HALF, TILE_HORIZONTAL_OFFSET_HALF};

/// Return whether a tile blocks an entity with the given own id.
///
/// A tile blocks the mover when its collision id is not zero and differs from
/// the mover id. The entity that already holds the tile may pass.
pub fn tile_blocks_mover(collision_id: i32, mover_id: i32) -> bool {
    collision_id != 0 && collision_id != mover_id
}

/// Computed geometry of a map, used to drive rendering and tile coordinate maths.
#[derive(Copy, Clone, Debug, Default, Serialize, Deserialize)]
pub struct MapModel {
    /// Border chunk count from the header (always 2 in practice).
    #[serde(default)]
    pub border_count: i32,
    /// Number of tiles along the X axis of the tiled grid.
    pub tiled_map_width: i32,
    /// Number of tiles along the Y axis of the tiled grid.
    pub tiled_map_height: i32,
    /// Total pixel width of the full (non-occluded) isometric image.
    pub map_width_in_pixels: i32,
    /// Total pixel height of the full (non-occluded) isometric image.
    pub map_height_in_pixels: i32,
    /// X pixel offset at which the visible (occluded) viewport starts.
    pub map_non_occluded_start_x: i32,
    /// Y pixel offset at which the visible (occluded) viewport starts.
    pub map_non_occluded_start_y: i32,
    /// Width in pixels of the cropped occluded image.
    pub occluded_map_in_pixels_width: i32,
    /// Height in pixels of the cropped occluded image.
    pub occluded_map_in_pixels_height: i32,
}

/// Reads the three leading i32 values (chunk width × height, border count)
/// and derives all pixel dimensions and occlusion offsets for the map.
pub fn read_map_model(reader: &mut BufReader<File>) -> Result<MapModel> {
    // map size in chunks + border chunk count (header is 3 × i32)
    let width = reader.read_i32::<LittleEndian>()?;
    let height = reader.read_i32::<LittleEndian>()?;
    let border_count = reader.read_i32::<LittleEndian>()?;
    let diagonal = width
        .checked_add(height)
        .ok_or_else(|| std::io::Error::other(format!("Map size overflow: {}x{}", width, height)))?;

    const MAP_CHUNK_SIZE: i32 = 25;
    let tiled_map_width = width * MAP_CHUNK_SIZE - 1;
    let tiled_map_height = height * MAP_CHUNK_SIZE - 1;

    let map_width_in_pixels = diagonal * MAP_CHUNK_SIZE * TILE_HORIZONTAL_OFFSET_HALF;
    let map_height_in_pixels = diagonal * MAP_CHUNK_SIZE * TILE_HEIGHT_HALF;

    let x_aspect: f64 = 0.3;
    let y_aspect: f64 = 0.2;

    let compensate_x: f64 = TILE_HORIZONTAL_OFFSET_HALF.into();
    let compensate_y: f64 = 0.0;

    let map_non_occluded_start_x: f64 = map_width_in_pixels.into();
    let map_non_occluded_start_x: f64 = x_aspect * map_non_occluded_start_x - compensate_x;
    let map_non_occluded_start_x: i32 = map_non_occluded_start_x.round() as i32;

    let map_non_occluded_start_y: f64 = map_height_in_pixels.into();
    let map_non_occluded_start_y: f64 = y_aspect * map_non_occluded_start_y - compensate_y;
    let map_non_occluded_start_y: i32 = map_non_occluded_start_y.round() as i32;

    let occluded_map_in_pixels_width = map_width_in_pixels - (map_non_occluded_start_x * 2);
    let occluded_map_in_pixels_height = map_height_in_pixels - (map_non_occluded_start_y * 2);

    Ok(MapModel {
        border_count,
        tiled_map_width,
        tiled_map_height,
        map_width_in_pixels,
        map_height_in_pixels,
        map_non_occluded_start_x,
        map_non_occluded_start_y,
        occluded_map_in_pixels_width,
        occluded_map_in_pixels_height,
    })
}

#[cfg(test)]
mod tests {
    use super::tile_blocks_mover;

    #[test]
    fn test_empty_tile_never_blocks() {
        for mover in [0, 1, 42] {
            assert!(!tile_blocks_mover(0, mover), "mover {mover}");
        }
    }

    #[test]
    fn test_occupied_tile_blocks_other_entities() {
        assert!(tile_blocks_mover(42, 1));
        assert!(tile_blocks_mover(1, 42));
        assert!(!tile_blocks_mover(42, 42), "owner may stand on its tile");
    }

    #[test]
    fn test_low_bit_collisions_are_distinct() {
        assert!(tile_blocks_mover(0x2B, 0x2A));
        assert!(!tile_blocks_mover(0x2B, 0x2B));
    }
}
