# Map Module Specification

---

## Overview

The `src/map/` module parses and renders `.MAP`, `.GTL` and `.BTL` files. It also writes data to SQLite. It provides:

- **Binary parsing** of `.MAP` files (geometry, sprites, tiles, events, collisions)
- **Tileset extraction** from `.GTL` (ground) and `.BTL` (building) files
- **Isometric rendering** to PNG images
- **Database import and export** with SQLite
- **Sprite loading** from `.SPR` files for entity rendering

---

## File Formats

### `.MAP`: map file

The file holds geometry, embedded sprites, tiled objects, event triggers, ground tiles, collision data and optional roof tiles.

#### Structure

```
+-----------------------------------------------+
| HEADER (12 bytes)                             |
|   chunk_width:   i32  ← number of 25×25 chunks on X |
|   chunk_height:  i32  ← number of 25×25 chunks on Y |
|   border_count:  i32  ← always 2              |
+-----------------------------------------------+
| OBJECT-REF RECORDS                            |
|   count: i32                                  |
|   records: (count-1) × {value1, value2} i32   |
|     both words constant (0, 1)                |
+-----------------------------------------------+
| OVERLAY-ID TABLE                              |
|   size: i32                                   |
|   entries: size × u16                         |
|     {low byte: blit mode,                     |
|      high byte: draw-enable}                  |
|     indexed by the Access-Ref grid's refs     |
+-----------------------------------------------+
| SPRITE BLOCK                                  |
|   sprite_count: i32                           |
|   For each sprite:                            |
|     image_stamp:    i32     ← 6 or 9          |
|     metadata:       264 bytes                 |
|     sequence_info:  variable                  |
|     pixel_data:     1904 or 2996 bytes        |
+-----------------------------------------------+
| SPRITE INFO BLOCK                             |
|   placement_count: i32                        |
|   For each placement:                         |
|     sprite_id:        i32                     |
|     frame-0 record (24 bytes):                |
|       bbox_left, bbox_top,                    |
|       bbox_right, bbox_bottom  i32 × 4        |
|       ← bounding box in map-local pixels;     |
|         right-left = frame width,             |
|         bottom-top = frame height;            |
|         bottom is the Y-sort key              |
|     anchor_x, anchor_y         i32 × 2        |
|       ← duplicate of left/top                 |
|     remaining frames: (frame_count-1) × 24 B  |
+-----------------------------------------------+
| TILED OBJECTS BLOCK (buildings)               |
|   bundles_count: i32                          |
|   For each bundle:                            |
|     record_count: i32                         |
|     For each record:                          |
|       field_04: i32, body: 260 bytes          |
|       item_count: i32                         |
|       For each item:                          |
|         type_flag: i32, entry_count: i32,     |
|         field_14: i32                         |
|         For each entry: typed bundle entry    |
|           (anchor, tile stack, bbox)          |
|     level flags: grid_height × {flag_a,       |
|       flag_b} i32 pairs                       |
|   The three end grids follow the last         |
|   bundle's flags. No end-of-block sentinel.   |
+-----------------------------------------------+
| EVENT GRID (end of file)                      |
|   For each tile: packed u32                   |
|     bits 0-13  event id (ids < 70 valid)      |
|     bit  22    tile marked / entity occupies  |
|     remainder  reserved                       |
+-----------------------------------------------+
| TILE & ACCESS GRID                            |
|   For each tile: packed u32                   |
|     bits 0-9   collision id (0 = free)        |
|     bits 10-24 GTL ground-tile index          |
+-----------------------------------------------+
| ACCESS-REF GRID ("roof")                      |
|   For each tile: packed u32                   |
|     bits 0-14  overlay ref → overlay table    |
|     bits 15-29 shadow level (0-199)           |
|     bits 30-31 light-source flags             |
+-----------------------------------------------+
```

#### Computed Dimensions

From the chunk header (`chunk_width`, `chunk_height`):

```
MAP_CHUNK_SIZE = 25
tiled_map_width  = chunk_width  × 25 - 1
tiled_map_height = chunk_height × 25 - 1
diagonal         = chunk_width + chunk_height

map_width_in_pixels  = diagonal × 25 × 32
map_height_in_pixels = diagonal × 25 × 16

map_non_occluded_start_x = round(0.3 × map_width_in_pixels  - 32)
map_non_occluded_start_y = round(0.2 × map_height_in_pixels -  0)

occluded_map_in_pixels_width  = map_width_in_pixels  - 2 × map_non_occluded_start_x
occluded_map_in_pixels_height = map_height_in_pixels - 2 × map_non_occluded_start_y
```

#### Coordinate System

- **Chunk-based**: 1 chunk = 25×25 tiles
- **Tile size**: 32×32 pixels
- **Isometric projection**: diamond-shaped tiles
- **Constants**:
  - `TILE_HORIZONTAL_OFFSET_HALF = 32`
  - `TILE_HEIGHT_HALF = 16`
  - `TILE_WIDTH_HALF = 31`
  - `TILE_PIXEL_NUMBER = 1024`

**Tile → Pixel conversion:**

```
start_x = (x + y) × 32
start_y = (-x + y) × 16 + (diagonal / 2 × 16)
```

#### Event Block Location

The event block and tile blocks sit at the end of the file. The parser seeks backwards from EOF:

```
seek_offset = -(tiled_map_width × tiled_map_height × 4 × 3)
```

This accounts for 3 blocks of `width × height` records: events (4 bytes/tile), tiles (4 bytes/tile), and roof tiles (4
bytes/tile).

---

### `.GTL` and `.BTL`: tileset files

The format has no header. It holds a sequence of 32×32 RGB565 tiles.

#### Structure

```
+---------------------------+
| TILE #0                   |
|   pixels: u16 × 1024      |  ← RGB565, little-endian
+---------------------------+
| TILE #1                   |
|   pixels: u16 × 1024      |
+---------------------------+
| ...                       |
+---------------------------+
| TILE #N                   |
|   pixels: u16 × 1024      |
+---------------------------+
```

#### Properties

- **No header or metadata**
- **Tile size**: 32×32 pixels = 1024 pixels × 2 bytes = 2048 bytes per tile
- **Tile count**: `file_size / 2048`
- **Color format**: RGB565 (5-bit red, 6-bit green, 5-bit blue)
- **Rendered size**: 62×32 pixels (isometric diamond)
- **Transparency**: RGB (0,0,0) = transparent

**RGB565 → RGB888 conversion:**

```
red   = bits 11–15 of pixel → scale 0-31 to 0-255
green = bits 5–10 of pixel  → scale 0-63 to 0-255
blue  = bits 0–4 of pixel   → scale 0-31 to 0-255
```

**File types:**

- `.GTL`: ground tile layer for terrain, paths and natural features
- `.BTL`: building tile layer for structures, roofs and man-made objects

---

### `.SPR`: sprite files (referenced, not owned by map module)

The parent `sprite` module parses `.spr` files. `sprite_loader.rs` loads them for entity rendering.

#### Structure (per sequence)

```
+-----------------------------------+
| image_stamp:  i32                 |  ← 6 or 9
| metadata:     264 bytes           |
| frame_count:  i32                 |
| For each frame:                   |
|   width:              i32         |
|   height:             i32         |
|   origin_x:           i32         |  ← anchor offset X
|   origin_y:           i32         |  ← anchor offset Y
|   image_start_pos:    i64         |  ← absolute file position
|   pixels:             u16 × (w×h) |  ← RGB565
| sequence_end_position: i64        |  ← absolute file position (next sequence)
+-----------------------------------+
```

---

## Data Types

### Core Types (`types.rs`)

```rust
type Coords = (i32, i32);  // isometric (x, y) tile coordinate

struct EventBlock {
    x: i32,             // tile X
    y: i32,             // tile Y
    word: u32,          // packed event word exactly as stored in the file
}

struct SpriteInfoBlock {
    sprite_id: usize,          // index into internal_sprites
    sprite_x: i32,             // pixel X position
    sprite_y: i32,             // pixel Y position
    sprite_bottom_right_y: i32,
    bbox_left: i32,
    bbox_top: i32,
    bbox_right: i32,
}

struct TiledObjectInfo {
    ids: Vec<i16>,      // stacked BTL tile IDs (bottom to top)
    x: i32,             // tile X coordinate
    y: i32,             // tile Y coordinate
}
```

### MapModel (`model.rs`)

```rust
struct MapModel {
    tiled_map_width: i32,              // tiles on X axis
    tiled_map_height: i32,             // tiles on Y axis
    map_width_in_pixels: i32,          // full image width
    map_height_in_pixels: i32,         // full image height
    map_non_occluded_start_x: i32,     // visible viewport X offset
    map_non_occluded_start_y: i32,     // visible viewport Y offset
    occluded_map_in_pixels_width: i32, // cropped image width
    occluded_map_in_pixels_height: i32,// cropped image height
}
```

### MapData (`mod.rs`)

```rust
struct MapData {
    model: MapModel,                                    // computed geometry
    gtl_tiles: HashMap<Coords, i32>,                    // ground tile ID per coordinate
    btl_tiles: HashMap<Coords, i32>,                    // roof tile ID per coordinate
    collisions: HashMap<Coords, i32>,                    // collision id per coordinate
    events: HashMap<Coords, EventBlock>,                // event trigger per coordinate
    tiled_infos: Vec<TiledObjectInfo>,                  // building/object definitions
    internal_sprites: Vec<SequenceInfo>,                // embedded sprite sequences
    overlay_modes: Vec<u16>,                            // per-overlay {blit mode, draw-enable}
    access_ref_words: Vec<u32>,                         // per-tile packed access/ref word
    internal_sprite_stamps: Vec<i32>,                   // image stamp per embedded sprite
    tiled_object_refs: Vec<TiledObjectRef>,             // constant (0, 1) ref records
    tiled_bundles: Vec<TiledBundle>,                    // full bundle tree per building
    sprite_blocks: Vec<SpriteInfoBlock>,                // sprite placements
}
```

### Tile (`tileset.rs`)

```rust
struct Tile {
    colors: [Color; 1024],  // 32×32 pixel color data
}

struct Color {
    r: u8,
    g: u8,
    b: u8,
}
```

### LoadedSpriteFrame (`sprite_loader.rs`)

```rust
struct LoadedSpriteFrame {
    image: RgbaImage,   // decoded frame pixels
    origin_x: i32,      // anchor offset X
    origin_y: i32,      // anchor offset Y
}
```

## Rendering Pipeline

### Pass Order (from `render.rs`)

```
1. plot_base()        — Ground tiles (GTL) with event/collision coloring
2. One interleaved pass — buildings, internal sprites and external
   entities in one list, sorted by Y-depth
3. plot_roofs()       — Roof/building tiles (BTL)
```

### Depth Sorting

The renderer sorts the interleaved list by Y-depth (`src/map/types.rs`):

- **Tiled objects**: `anchor_y + stack_size × 32`
- **Internal sprites**: `sprite_bottom_right_y − 16`
- **External entities**: their tile position, with a category tiebreaker

This gives isometric depth order through the painter's algorithm.

---

## Database Schema

### Tables Created by Map Import

| Table          | Columns                                                                                                                                           | Description                                                                                                         |
| -------------- | ------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------- |
| `map_metadata` | `map_id`, `tiled_width`, `tiled_height`, `width_pixels`, `height_pixels`, `non_occluded_x`, `non_occluded_y`, `occluded_width`, `occluded_height` | Map dimensions and offsets                                                                                          |
| `map_tiles`    | `map_id`, `x`, `y`, `gtl_tile_id`, `btl_tile_id`, `collision`, `event_id`, `event_word`, `marked`, `under_roof_marker`, `no_spell_cast_zone`      | Per-tile ground, roof, collision, and event data. Both derived flags use `(event_word & 0x0FC00000) == 0x00400000`. |
| `map_objects`  | `map_id`, `object_index`, `x`, `y`, `btl_tile_id`, `stack_order`                                                                                  | Building tile stacks                                                                                                |
| `map_sprites`  | `map_id`, `sprite_index`, `x`, `y`, `sprite_id`                                                                                                   | Embedded sprite placements                                                                                          |

### Tables Used by External Entity Rendering

| Table          | Source                      | Description                             |
| -------------- | --------------------------- | --------------------------------------- |
| `map_inis`     | `references/map_ini.rs`     | Map config with ref filenames           |
| `maps`         | `references/all_map_ini.rs` | Map file → map_id mapping               |
| `monster_refs` | `references/monster_ref.rs` | Monster placements                      |
| `monster_inis` | `references/monster_ini.rs` | Monster visual config (sprite filename) |
| `npc_refs`     | `references/npc_ref.rs`     | NPC placements                          |
| `npc_inis`     | `references/npc_ini.rs`     | NPC visual config (sprite filename)     |
| `extra_refs`   | `references/extra_ref.rs`   | Extra object placements                 |
| `extras`       | `references/extra_ini.rs`   | Extra object config (sprite filename)   |

---

## Quick Reference: Byte Offsets in `.MAP` File

| Offset       | Size  | Field                     | Notes                                                                                                                              |
| ------------ | ----- | ------------------------- | ---------------------------------------------------------------------------------------------------------------------------------- |
| 0            | 4     | `chunk_width`             | i32 LE                                                                                                                             |
| 4            | 4     | `chunk_height`            | i32 LE                                                                                                                             |
| 8            | 4     | `border_count`            | i32 LE (always 2)                                                                                                                  |
| 12           | 4     | `object_ref_count`        | i32 LE                                                                                                                             |
| 16           | var   | `object_ref_records`      | Skip `(count − 1) × 8` bytes; each record's `value2` is a linear tile index into the end grids                                     |
| var          | 4     | `overlay_table_size`      | i32 LE                                                                                                                             |
| var          | var   | `overlay_table`           | `size × 2` bytes; u16 entries `{blit_mode, draw_enable}` indexed by Access-Ref ids                                                 |
| var          | 4     | `sprite_count`            | i32 LE                                                                                                                             |
| var          | var   | `sprite entries`          | Each: stamp(4) + meta(264) + sequence_info + padding                                                                               |
| var          | 4     | `sprite_placement_count`  | i32 LE                                                                                                                             |
| var          | var   | `sprite placements`       | Each: sprite_id(4) + frame-0 bbox {left,top,right,bottom} + dup anchor {x,y}, then `(frame_count − 1) × 24` bytes                  |
| var          | 4     | `tiled_object_count`      | i32 LE                                                                                                                             |
| var          | 4     | `tiled_object_subrecords` | i32 LE                                                                                                                             |
| var          | var   | `tiled objects`           | bundles_count, then per bundle: record_count, records (field_04 + 260-byte body + items), and grid_height flag pairs. No sentinel. |
| EOF-(w×h×12) | w×h×4 | `event grid`              | Each packed u32: low 14 bits = event id, high half = flags (bit 22 = tile marked)                                                  |
| EOF-(w×h×8)  | w×h×4 | `tile & access`           | Each packed u32: bits 0–9 collision id, bits 10–24 GTL tile index                                                                  |
| EOF-(w×h×4)  | w×h×4 | `access-ref ("roof")`     | Each packed u32: bits 0–14 overlay id → overlay_table, bits 15–29 shadow level 0–199, bits 30–31 light flags                       |

Where `w = tiled_map_width`, `h = tiled_map_height`.

---

## External Entity Rendering Colors

The tool draws entities as colored diamond markers when `game_path` is absent or sprite files are missing.

| Entity Type | Color (RGBA)                 | Sprite Directory |
| ----------- | ---------------------------- | ---------------- |
| Monsters    | `rgb(220, 50, 50)` — red     | `MonsterInGame/` |
| NPCs        | `rgb(50, 100, 220)` — blue   | `NpcInGame/`     |
| Extras      | `rgb(200, 180, 30)` — yellow | `ExtraInGame/`   |

---

## Notes

1. The tool parses the first two blocks; the first block's words are constant (0, 1), and the second (overlay table) drives roof rendering.
2. Image stamp 6 uses 1904 bytes of padding after sprite sequence data. Image stamp 9 uses 2996 bytes.
3. The three end grids follow the last bundle's level flags; the tiled objects block has no sentinel.
4. The tool parses the roof block only when enough bytes remain.
5. The collision id comes from bits 0 to 9 of the packed tile value. The tile index uses bits 10 to 24.
6. All integers are little-endian.
7. Sprite sequences in the map file hold embedded pixel data. The file does not reference external sprite data.
