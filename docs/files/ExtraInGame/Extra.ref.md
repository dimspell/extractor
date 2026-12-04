# ExtraInGame/Ext\*.ref Documentation

## File Information

### Overview

Binary files that define the placement and configuration of interactive objects (chests, doors, signs, altars, magic
items) on specific maps. Each map has its own `Ext*.ref` file containing all interactive elements for that map.

### File Structure

**Location**: `ExtraInGame/Ext*.ref`
**Encoding**: Binary (Little-Endian)
**Text Encoding**: WINDOWS-1250 (for name fields)
**Header**: 4-byte record count (i32)
**Record Size**: 184 bytes per record

## Record layout

| Offset | Size | Field                            | Meaning                                                                                                 |
| -----: | ---: | -------------------------------- | ------------------------------------------------------------------------------------------------------- |
|      0 |    2 | `map_object_id`                  | Map-local object ID.                                                                                    |
|      2 |    1 | `extra_definition_id`            | ID of the visual/behavior definition in `Extra.ini`.                                                    |
|      3 |   32 | `object_name`                    | Author-facing, null-terminated object label.                                                            |
|     35 |    1 | `object_type`                    | Object type (chest, door, sign, etc.).                                                                  |
|     36 |    4 | `map_x`                          | Object X coordinate in the map's tile grid.                                                             |
|     40 |    4 | `map_y`                          | Object Y coordinate in the map's tile grid.                                                             |
|     44 |    1 | `direction`                      | Sprite-facing/frame index; chest rendering uses it with `interaction_state`                             |
|     45 |    3 | `direction_padding`              | Padding after `direction`.                                                                              |
|     48 |    4 | `interaction_state`              | Mutable interaction state: `0` before use and `1` after activation/opening.                             |
|     52 |    4 | `requires_key`                   | Enables the key/requirement check for chest and door-like interactions.                                 |
|     56 |    2 | `required_item`                  | First accepted key/item identifier (inclusive).                                                         |
|     58 |    2 | `requirement_range_1_padding`    | Padding after the packed first requirement item identifier.                                             |
|     60 |    4 | `required_item2`                 | Last accepted key/item identifier for the first requirement range (inclusive).                          |
|     64 |    4 | `requirement_range_2_start`      | First accepted identifier in the second requirement range (inclusive). `9999` marks an unused range.    |
|     68 |    4 | `requirement_range_2_end`        | Last accepted identifier in the second requirement range (inclusive).                                   |
|     72 |    4 | `requirement_range_3_start`      | First accepted identifier in the third requirement range (inclusive).                                   |
|     76 |    4 | `requirement_range_3_end`        | Last accepted identifier in the third requirement range (inclusive).                                    |
|     80 |    4 | `gold_amount`                    | Gold awarded when the object is successfully opened or activated.                                       |
|     84 |    2 | `loot_item`                      | First static loot item.                                                                                 |
|     86 |    2 | `loot_item_padding`              | Padding after the packed first loot item identifier.                                                    |
|     88 |    4 | `loot_item_count`                | Quantity of `loot_item`.                                                                                |
|     92 |    4 | `additional_loot_1`              | Second loot item identifier. `9999` marks an unused slot.                                               |
|     96 |    4 | `additional_loot_1_count`        | Quantity of `additional_loot_1`.                                                                        |
|    100 |    4 | `additional_loot_2`              | Third loot item identifier. `9999` marks an unused slot.                                                |
|    104 |    4 | `additional_loot_2_count`        | Quantity of `additional_loot_2`.                                                                        |
|    108 |    4 | `loot_delivery_mode`             | Loot delivery mode: `0` = deterministic (gold, then each loot pair), `1` = roll-gated.                  |
|    112 |    4 | `is_trapped`                     | Trap arming flag.                                                                                       |
|    116 |    4 | `trap_spell_id`                  | `Magic.db` spell index used when a trap triggers.                                                       |
|    120 |    4 | `padding_0x78`                   | Padding word at record offset `+0x78`; zero by default, preserved verbatim.                             |
|    124 |    4 | `padding_0x7c`                   | Padding word at record offset `+0x7C`; zero by default, preserved verbatim.                             |
|    128 |    4 | `use_counter`                    | Remaining interaction uses for levers and buttons. Defaults to `999` when the placement data is loaded. |
|    132 |    4 | `interaction_event_id`           | `Event.ini` logic ID executed after interaction; zero means none.                                       |
|    136 |    4 | `interaction_message_id`         | `Message.scr` entry displayed by message/sign-style objects; zero means none.                           |
|    140 |    4 | `footprint_width`                | Occupied-footprint width in map cells.                                                                  |
|    144 |    4 | `footprint_height`               | Occupied-footprint height in map cells.                                                                 |
|    148 |    1 | `footprint_orientation`          | Footprint traversal orientation. Zero selects the normal direction.                                     |
|    149 |    1 | `interaction_range`              | Maximum distance at which the object can be activated.                                                  |
|    150 |    2 | `interaction_range_padding`      | Padding after `interaction_range`.                                                                      |
|    152 |    4 | `is_quest_element`               | Gates an event link or quest refresh.                                                                   |
|    156 |    4 | `post_activation_tile_flag`      | Enables the post-activation tile flag used by the map-object grid.                                      |
|    160 |    4 | `post_activation_footprint_mode` | Selects the post-activation footprint update mode in the map-object grid.                               |
|    164 |    4 | `reset_to_base_sprite_frame`     | Non-zero resets the object to its base sprite frame after interaction.                                  |
|    168 |    4 | `alternate_render_mode`          | Selects the alternate renderer used for this object.                                                    |
|    172 |    4 | `wave_index`                     | Wave.ini sound index played when an object is activated successfully. `0` means no sound.               |
|    176 |    4 | `active_overlay_enabled`         | Enables the active-object overlay render path.                                                          |
|    180 |    4 | `map_object_active`              | Whether this object is active in the map-object grid and update loop.                                   |

### Field semantics

### Enumerations

#### Object Type (object_type)

| Value | Name        | Description                 |
| ----- | ----------- | --------------------------- |
| 0     | Chest       | Treasure container          |
| 2     | Door        | Passage barrier             |
| 4     | Sign        | Text display object         |
| 5     | Altar       | Altar object                |
| 6     | Interactive | General interactive element |
| 7     | Magic       | Magical object              |

#### Trap fields

`is_trapped` and `trap_spell_id` hold the trap arming flag and `Magic.db` spell index.

#### Item Type ID (required_item_type_id, loot_item_type_id)

| Value (signed) | On-disk byte | Name    | Description                 |
| -------------: | ------------ | ------- | --------------------------- |
|             -1 | 0xFF         | NoItem  | No item                     |
|              1 | 0x01         | Weapon  | Weapon category             |
|              2 | 0x02         | Healing | Healing item category       |
|              3 | 0x03         | Edit    | Edit item category          |
|              4 | 0x04         | Event   | Event item category         |
|              5 | 0x05         | Misc    | Miscellaneous item category |

### Cross-References

| Field                  | References                               |
| ---------------------- | ---------------------------------------- |
| extra_definition_id    | `Extra.ini` (visual/behavior definition) |
| interaction_event_id   | `Event.ini` (event logic)                |
| interaction_message_id | `Message.scr` (text display)             |
| required_item_type_id  | Item type enumeration                    |
| loot_item_type_id      | Item type enumeration                    |


### How to Run

```bash
# Extract Extdun01.ref to JSON
cargo run -- extract -i "fixtures/Dispel/ExtraInGame/Extdun01.ref"

# Import to SQLite database
cargo run -- database import "fixtures/Dispel/" "database.sqlite"
```
