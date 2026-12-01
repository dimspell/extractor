# MiscItem.db

## File Information

### Overview

The tool reads `MiscItem.db` as name, description and price records for miscellaneous items.

### File Structure

- **Location**: `CharacterInGame/MiscItem.db`
- **Encoding**: Binary (Little-Endian)
- **Text Encodings**: Mixed (WINDOWS-1250 and EUC-KR)
- **Header**: 4-byte record count
- **Record Size**: 256 bytes (64 × 4-byte fields)
- **Total Records**: Variable (determined by header)

### Binary Format

```
[Header: 4 bytes]
- record_count: i32 (number of miscellaneous item entries)

[Records: 256 bytes each]
- name: 30 bytes (WINDOWS-1250, null-padded)
- description: 202 bytes (EUC-KR, null-padded)
- base_price: i32 (economic value)
- rune_mark_x, rune_mark_y, rune_mark_map_id, unassigned_word: four u32 words
- runtime_record_index_slot: i32 (overwritten with the sequential record index at load time)
```

### Field Definitions

| Field                     | Size | Type   | Description                                                                                 |
|---------------------------|------|--------|---------------------------------------------------------------------------------------------|
| id                        | N/A  | i32    | Record index (assigned during parsing)                                                      |
| name                      | 30   | string | Item name (WINDOWS-1250 encoded)                                                            |
| description               | 202  | string | Item description (EUC-KR encoded)                                                           |
| base_price                | 4    | i32    | Economic value (0 = non-tradable, -1 = quest item)                                          |
| rune_mark_x               | 4    | u32    | Rune mark X coordinate                                                                      |
| rune_mark_y               | 4    | u32    | Rune mark Y coordinate                                                                      |
| rune_mark_map_id          | 4    | u32    | Map id stored with the rune mark                                                            |
| unassigned_word           | 4    | u32    | Word with no confirmed meaning                                                              |
| runtime_record_index_slot | 4    | i32    | Slot at offsets 252–255. The game overwrites it in memory with the sequential record index. |

### Data Structure

The codebase defines the generic item structure as:

```rust
pub struct MiscItem {
    id: i32,                   // Record index
    name: String,              // Item name (30 chars max)
    description: String,       // Item description (202 chars max)
    base_price: i32,           // Economic value
    rune_mark_x: u32,
    rune_mark_y: u32,
    rune_mark_map_id: u32,
    unassigned_word: u32,
    runtime_record_index_slot: i32,
}
```

### Binary Record Layout

```
Offset | Size | Field | Description
-------|------|-------|-------------
0      | 30   | name  | Null-padded WINDOWS-1250 string
30     | 202  | desc  | Null-padded EUC-KR string
232    | 4    | price | Economic value (i32)
236    | 4    | rune_mark_x | Rune mark X coordinate
240    | 4    | rune_mark_y | Rune mark Y coordinate
244    | 4    | rune_mark_map_id | Rune mark map id
248    | 4    | unassigned_word | Unassigned word
252    | 4    | runtime_record_index_slot | Replaced with the record index in memory
```
