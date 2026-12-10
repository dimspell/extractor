//! TMX (Tiled Map Editor) export module.
//!
//! Exports Dispel `.map` data to the Tiled TMX XML format using isometric
//! tile layers and CSV-encoded tile data. Tiles are exported as 62×32
//! diamond-shaped pixels (isometric projection).
//!
//! # Usage
//!
//! ```ignore
//! use std::path::Path;
//! use std::fs::File;
//! use std::io::BufReader;
//!
//! let map_path = Path::new("map/field01.map");
//! let gtl_path = Path::new("map/field01.gtl");
//! let btl_path = Path::new("map/field01.btl");
//! let out_dir = Path::new("tmx_output");
//!
//! let file = File::open(map_path).unwrap();
//! let mut reader = BufReader::new(file);
//! let map_data = crate::map::read_map_data(&mut reader).unwrap();
//!
//! crate::map::tmx::export_tmx(&map_data, gtl_path, btl_path, out_dir).unwrap();
//! ```

use super::MapData;
use super::tileset::{TILE_HEIGHT, TILE_WIDTH, Tile, plot_tile_rgba};
#[allow(unused_imports)]
use crate::sprite::Color;
use std::io::{BufWriter, Write};
use std::path::Path;

use image::RgbaImage;

// ---------------------------------------------------------------------------
// Internal helpers
// ---------------------------------------------------------------------------

/// Writes a tileset atlas PNG image with 62×32 isometric diamond tiles
/// arranged in a fixed-width grid.
///
/// # Layout
///
/// Uses 48 tiles per row, producing an image whose width is
/// `48 × 62 = 2976` pixels and whose height is a multiple of 32.
fn write_tileset_atlas(tiles: &[Tile], path: &Path) -> std::io::Result<()> {
    let tiles_per_row: u32 = 48;

    if tiles.is_empty() {
        let bitmap = RgbaImage::new(1, 1);
        bitmap
            .save(path)
            .map_err(|e| std::io::Error::other(e.to_string()))?;
        return Ok(());
    }

    let rows = (tiles.len() as f64 / tiles_per_row as f64).ceil() as u32;
    let width = tiles_per_row * TILE_WIDTH;
    let height = rows * TILE_HEIGHT;

    let mut bitmap = RgbaImage::new(width, height);

    for (idx, tile) in tiles.iter().enumerate() {
        let tx = (idx as u32 % tiles_per_row) * TILE_WIDTH;
        let ty = (idx as u32 / tiles_per_row) * TILE_HEIGHT;
        plot_tile_rgba(&mut bitmap, tile.colors, tx as i32, ty as i32);
    }

    bitmap
        .save(path)
        .map_err(|e| std::io::Error::other(e.to_string()))
}

// ---------------------------------------------------------------------------
// Public API
// ---------------------------------------------------------------------------

/// Export a Dispel `.map` to the Tiled TMX format.
///
/// # Arguments
///
/// * `map_data` — parsed `.map` data (see [`super::read_map_data`])
/// * `gtl_path` — path to the `.GTL` ground tileset file
/// * `btl_path` — path to the `.BTL` roof / building tileset file
/// * `output_dir` — directory where the `.tmx` file and tileset `.png` files
///   are written (created if it does not exist)
///
/// # Generated Files
///
/// | File | Description |
/// |------|-------------|
/// | `{stem}.tmx` | Main TMX map (isometric, CSV-encoded tile layers) |
/// | `{stem}_ground.png` | GTL tileset atlas (62×32 diamond tiles, 48/row) |
/// | `{stem}_roof.png` | BTL tileset atlas (62×32 diamond tiles, 48/row) |
///
/// The `stem` is derived from the `gtl_path` file stem (e.g. `cat1`).
///
/// # Layers and Object Groups
///
/// | ID | Name | Type | Contents |
/// |----|------|------|----------|
/// | 1 | Ground | tile layer | GTL tile GIDs |
/// | 2 | Roofs | tile layer | BTL tile GIDs |
/// | 3 | Collisions | object group | 32×32 rectangles at tiles with a collision id |
/// | 4 | Events | object group | point objects with `event_id` property |
/// | 5 | TiledObjects | object group | 32×32 rectangles at building bases |
///
/// # GID Mapping
///
/// * GTL firstgid = 1
/// * BTL firstgid = `gtl_tile_count + 1`
/// * Empty / no tile → GID 0
///
/// Tile index 0 in the map format means "no tile" (empty).
pub fn export_tmx(
    map_data: &MapData,
    gtl_path: &Path,
    btl_path: &Path,
    output_dir: &Path,
) -> std::io::Result<()> {
    let map_name = gtl_path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("map");

    // ---- Read tilesets ---------------------------------------------------
    let gtl_tileset = super::tileset::extract(gtl_path)?;
    let btl_tileset = super::tileset::extract(btl_path)?;

    std::fs::create_dir_all(output_dir)?;

    // ---- Write tileset PNGs ----------------------------------------------
    let ground_png = output_dir.join(format!("{}_ground.png", map_name));
    let roof_png = output_dir.join(format!("{}_roof.png", map_name));
    write_tileset_atlas(&gtl_tileset, &ground_png)?;
    write_tileset_atlas(&btl_tileset, &roof_png)?;

    // ---- Build TMX XML ---------------------------------------------------

    let tiles_per_row: u32 = 48;
    let gtl_count = gtl_tileset.len();
    let btl_count = btl_tileset.len();

    // Atlas image dimensions (defensive min size to avoid zero-dimension PNG).
    let gtl_rows = (gtl_count as f64 / tiles_per_row as f64).ceil() as u32;
    let gtl_img_w = (tiles_per_row * TILE_WIDTH).max(1);
    let gtl_img_h = (gtl_rows * TILE_HEIGHT).max(1);

    let btl_rows = (btl_count as f64 / tiles_per_row as f64).ceil() as u32;
    let btl_img_w = (tiles_per_row * TILE_WIDTH).max(1);
    let btl_img_h = (btl_rows * TILE_HEIGHT).max(1);

    let map_w = map_data.model.tiled_map_width;
    let map_h = map_data.model.tiled_map_height;
    let gtl_firstgid: u32 = 1;
    let btl_firstgid: u32 = 1 + gtl_count as u32;

    let tmx_path = output_dir.join(format!("{}.tmx", map_name));
    let file = std::fs::File::create(&tmx_path)?;
    let mut w = BufWriter::new(file);

    // -- Map + tileset headers ---------------------------------------------
    write!(
        w,
        r#"<?xml version="1.0" encoding="UTF-8"?>
<map version="1.10" tiledversion="1.11" orientation="isometric" \
 renderorder="right-down" width="{}" height="{}" tilewidth="{}" \
 tileheight="{}" infinite="0">
  <tileset firstgid="{}" name="ground" tilewidth="{}" tileheight="{}" \
 tilecount="{}" columns="{}">
    <image source="{}_ground.png" width="{}" height="{}"/>
  </tileset>
  <tileset firstgid="{}" name="roof" tilewidth="{}" tileheight="{}" \
 tilecount="{}" columns="{}">
    <image source="{}_roof.png" width="{}" height="{}"/>
  </tileset>
"#,
        map_w,
        map_h,
        TILE_WIDTH,
        TILE_HEIGHT,
        gtl_firstgid,
        TILE_WIDTH,
        TILE_HEIGHT,
        gtl_count,
        tiles_per_row,
        map_name,
        gtl_img_w,
        gtl_img_h,
        btl_firstgid,
        TILE_WIDTH,
        TILE_HEIGHT,
        btl_count,
        tiles_per_row,
        map_name,
        btl_img_w,
        btl_img_h,
    )?;

    // -- Layer 1: Ground (GTL) --------------------------------------------
    write!(
        w,
        r#"  <layer id="1" name="Ground" width="{}" height="{}">
    <data encoding="csv">
"#,
        map_w, map_h
    )?;

    for y in 0..map_h {
        for x in 0..map_w {
            // tile_id == 0 in the map format means "no tile" → GID 0.
            let gid = match map_data.gtl_tiles.get(&(x, y)) {
                Some(&id) if id > 0 => gtl_firstgid as i32 + id,
                _ => 0,
            };
            write!(w, "{}", gid)?;
            if x < map_w - 1 {
                write!(w, ",")?;
            }
        }
        writeln!(w)?;
    }
    write!(w, "    </data>\n  </layer>\n")?;

    // -- Layer 2: Roofs (BTL) ---------------------------------------------
    write!(
        w,
        r#"  <layer id="2" name="Roofs" width="{}" height="{}">
    <data encoding="csv">
"#,
        map_w, map_h
    )?;

    for y in 0..map_h {
        for x in 0..map_w {
            // BTL entries with tile_id > 0 only (reader skips 0).
            let gid = match map_data.btl_tiles.get(&(x, y)) {
                Some(&id) => btl_firstgid as i32 + id,
                None => 0,
            };
            write!(w, "{}", gid)?;
            if x < map_w - 1 {
                write!(w, ",")?;
            }
        }
        writeln!(w)?;
    }
    write!(w, "    </data>\n  </layer>\n")?;

    // -- Object group 3: Collisions ---------------------------------------
    writeln!(w, r#"  <objectgroup id="3" name="Collisions">"#)?;
    {
        let mut obj_id = 1u32;
        for y in 0..map_h {
            for x in 0..map_w {
                if map_data.collisions.get(&(x, y)).copied().unwrap_or(0) != 0 {
                    let px = (x - y) * (TILE_WIDTH as i32 / 2);
                    let py = (x + y) * (TILE_HEIGHT as i32 / 2);
                    writeln!(
                        w,
                        r#"    <object id="{}" x="{}" y="{}" width="{}" height="{}"/>"#,
                        obj_id, px, py, TILE_WIDTH, TILE_HEIGHT
                    )?;
                    obj_id += 1;
                }
            }
        }
    }
    writeln!(w, "  </objectgroup>")?;

    // -- Object group 4: Events -------------------------------------------
    writeln!(w, r#"  <objectgroup id="4" name="Events">"#)?;
    {
        let mut obj_id = 1u32;
        for y in 0..map_h {
            for x in 0..map_w {
                if let Some(event) = map_data.events.get(&(x, y))
                    && event.event_id() != 0
                {
                    let px = (x - y) * (TILE_WIDTH as i32 / 2);
                    let py = (x + y) * (TILE_HEIGHT as i32 / 2);
                    write!(
                        w,
                        r#"    <object id="{}" x="{}" y="{}" width="{}" height="{}">
      <properties>
        <property name="event_id" value="{}"/>
      </properties>
    </object>
"#,
                        obj_id,
                        px,
                        py,
                        TILE_WIDTH,
                        TILE_HEIGHT,
                        event.event_id()
                    )?;
                    obj_id += 1;
                }
            }
        }
    }
    writeln!(w, "  </objectgroup>")?;

    // -- Object group 5: TiledObjects (building placements) ----------------
    writeln!(w, r#"  <objectgroup id="5" name="TiledObjects">"#)?;
    {
        for (obj_id, obj) in (1u32..).zip(&map_data.tiled_infos) {
            let px = (obj.x - obj.y) * (TILE_WIDTH as i32 / 2);
            let py = (obj.x + obj.y) * (TILE_HEIGHT as i32 / 2);
            writeln!(
                w,
                r#"    <object id="{}" x="{}" y="{}" width="{}" height="{}"/>"#,
                obj_id, px, py, TILE_WIDTH, TILE_HEIGHT
            )?;
        }
    }
    writeln!(w, "  </objectgroup>")?;

    // -- Close map root element -------------------------------------------
    writeln!(w, "</map>")?;

    w.flush()?;
    Ok(())
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    /// `write_tileset_atlas` produces a PNG with the correct dimensions for a
    /// known number of tiles (62×32 isometric diamond tiles).
    #[test]
    fn test_write_tileset_atlas_dimensions() {
        let tiles: Vec<Tile> = (0..100)
            .map(|_| Tile {
                colors: [Color { r: 0, g: 0, b: 0 }; 1024],
            })
            .collect();

        let out_dir = std::env::temp_dir().join("tmx_test_atlas");
        fs::create_dir_all(&out_dir).unwrap();
        let path = out_dir.join("test_atlas.png");

        write_tileset_atlas(&tiles, &path).unwrap();

        // 100 tiles at 48 per row → ceil(100/48) = 3 rows → 3 * 32 = 96 px height
        // width = 48 * 62 = 2976 px
        let img = image::open(&path).unwrap();
        assert_eq!(img.width(), 48 * 62, "atlas width");
        assert_eq!(img.height(), 3 * 32, "atlas height");

        fs::remove_dir_all(&out_dir).ok();
    }

    /// `write_tileset_atlas` handles an empty tile list gracefully.
    #[test]
    fn test_write_tileset_atlas_empty() {
        let out_dir = std::env::temp_dir().join("tmx_test_empty_atlas");
        fs::create_dir_all(&out_dir).unwrap();
        let path = out_dir.join("empty.png");

        write_tileset_atlas(&[], &path).unwrap();

        let img = image::open(&path).unwrap();
        assert_eq!(img.width(), 1, "empty atlas should be 1×1");
        assert_eq!(img.height(), 1, "empty atlas should be 1×1");

        fs::remove_dir_all(&out_dir).ok();
    }
}
