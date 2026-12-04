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

## Record Layout

| Offset | Field                       | Size | Type   | Description                                     |
| -----: | --------------------------- | ---- | ------ | ----------------------------------------------- |
|      0 | `name`                      | 30   | string | Item name (null-padded WINDOWS-1250 string)     |
|     30 | `description`               | 202  | string | Item description (null-padded EUC-KR string)    |
|    232 | `base_price`                | 4    | i32    | Economic value (0 = non-tradable)               |
|    236 | `rune_mark_x`               | 4    | u32    | Rune mark X coordinate                          |
|    240 | `rune_mark_y`               | 4    | u32    | Rune mark Y coordinate                          |
|    244 | `rune_mark_map_id`          | 4    | u32    | Map ID stored with the rune mark                |
|    248 | `unassigned_word`           | 4    | u32    | Word with no confirmed meaning                  |
|    252 | `runtime_record_index_slot` | 4    | i32    | Slot word at offsets 252–255; zero in the file. |
