# Mon*.ref

Monster placement references.

## File Information

- **Location**: `MonsterInGame/` directory
- **Encoding**: Binary (Little-Endian)
- **Record Size**: 56 bytes per monster entry
- **Header**: 4-byte record count (i32)

The tool reads these files as monster placements. Each record holds coordinates, an event ID and loot slots.

## File Types

| File Pattern  | Map Type  | Description                                                                          |
| ------------- | --------- | ------------------------------------------------------------------------------------ |
| `Mondun*.ref` | Dungeon   | Monster placements for dungeon maps (for example Mondun01.ref, Mondun02.ref)         |
| `Monmap*.ref` | Overworld | Monster placements for regular/overworld maps (for example Monmap1.ref, Monmap2.ref) |

## Binary Format

| Offset | Size | Field                      | Meaning                                                                |
| -----: | ---: | -------------------------- | ---------------------------------------------------------------------- |
|      0 |    4 | `placement_id`             | Map-local monster-placement identifier.                                |
|      4 |    4 | `monster_db_id`            | One-based monster ID, used by `Monster.db` and `Monster.ini`.          |
|      8 |    4 | `map_x`                    | Spawn tile X coordinate.                                               |
|     12 |    4 | `map_y`                    | Spawn tile Y coordinate.                                               |
|     16 |    4 | `initial_patrol_countdown` | Initial patrol/scan countdown.                                         |
|     20 |    4 | `skip_ai_action`           | When set, skips an AI action branch.                                   |
|     24 |    4 | `initial_active_flag`      | Initial active/awake runtime flag. Map files store zero.               |
|     28 |    4 | `ai_type_override`         | `-1` uses the `Monster.db` AI type; 0 or 1 overrides it.               |
|     32 |    4 | `event_id_on_kill`         | Event ID triggered after this monster dies.                            |
|     36 |    4 | `loot_item_1`              | First packed `InventoryItem` loot slot.                                |
|     40 |    4 | `loot_item_2`              | Second packed `InventoryItem` loot slot.                               |
|     44 |    4 | `loot_item_3`              | Third packed `InventoryItem` loot slot.                                |
|     48 |    4 | `drop_all_loot`            | `1` drops all populated loot slots; other values select a slot.        |
|     52 |    4 | `force_ai_update`          | `1` runs the AI update path even when the normal active flag is clear. |

## Map.ini Integration

`Ref/Map.ini` names these files for each map. Its columns are `id, event_id_on_camera_move, start_pos_x, start_pos_y, map_id, monsters_filename, npc_filename, extra_filename, cd_music_track_number`:

## Related Files

- `Monster.db` - Monster definitions and statistics
- `Monster.ini` - Monster visual/sprite data
- `Event.ini` - Event definitions referenced by `event_id_on_kill`
- `*.map` files - Map geometry and tiles
- `AllMap.ini` - Map metadata and associations
