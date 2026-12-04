# Map.ini

Map initialization data.

## File Information

- **Location**: `Dispel/Ref/Map.ini` (relative to game installation directory)
- **Encoding**: EUC-KR
- **Format**: CSV (Comma-Separated Values)
- **Comment lines**: The parser ignores lines starting with `;`.

## Structure

Each line represents one map initialization record with the following fields:

```
id,event_id_on_camera_move,start_pos_x,start_pos_y,map_id,monsters_filename,npc_filename,extra_filename,cd_music_track_number
```

### Field Definitions

| Field                      | Type        | Description                                      |
|----------------------------|-------------|--------------------------------------------------|
| `id`                       | Integer     | Unique map identifier                            |
| `event_id_on_camera_move`  | Integer     | Event ID triggered when camera moves             |
| `start_pos_x`              | Integer     | Initial player X coordinate (isometric tiles)    |
| `start_pos_y`              | Integer     | Initial player Y coordinate (isometric tiles)    |
| `map_id`                   | Integer     | Target map ID for linking/transition             |
| `monsters_filename`        | String/Null | Monster placement REF filename or "null"         |
| `npc_filename`             | String/Null | NPC placement REF filename or "null"             |
| `extra_filename`           | String/Null | Extra interactive objects REF filename or "null" |
| `cd_music_track_number`    | Integer     | Background music CD track number                 |

The **"null"** value is used  for `monsters_filename`, `npc_filename`, and `extra_filename` fields when the file is absent.
