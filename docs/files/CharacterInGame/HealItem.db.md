# HealItem.db

## Purpose

Items that restore health or mana and cure status effects.

### File Structure

- **Location**: `CharacterInGame/HealItem.db`
- **Encoding**: Binary (Little-Endian)
- **Text Encodings**: Mixed (WINDOWS-1250 and EUC-KR)
- **Header**: 4-byte record count
- **Record Size**: 252 bytes
- **Total Records**: Variable (determined by header)

## Record Layout

| Offset | Size | Field                     | Type   | Description                                         |
| -----: | ---: | ------------------------- | ------ | --------------------------------------------------- |
|      0 |   30 | `name`                    | string | Null-padded item name.                              |
|     30 |  202 | `description`             | string | Null-padded item description.                       |
|    232 |    4 | `base_price`              | `i32`  | Item price.                                         |
|    236 |    4 | `runtime_item_index_slot` | `i32`  | Slot word; zero in the file.                        |
|    240 |    2 | `health_points`           | `i16`  | Health-point change.                                |
|    242 |    2 | `mana_points`             | `i16`  | Mana-point change.                                  |
|    244 |    1 | `restores_full_health`    | flag   | Full-health restore.                                |
|    245 |    1 | `restores_full_mana`      | flag   | Full-mana restore.                                  |
|    246 |    1 | `cures_poison`            | flag   | Poison cure.                                        |
|    247 |    1 | `cures_paralysis`         | flag   | Paralysis cure.                                     |
|    248 |    1 | `cures_polymorph`         | flag   | Polymorph cure.                                     |
|    249 |    1 | `reserved_0xf9`           | `u8`   | Padding.                                            |
|    250 |    2 | `stock_instance_count`    | `u16`  | Instance count in a stock record; zero in the file. |

## Parser

The Rust parser is [heal_item_db.rs](../../../src/references/heal_item_db.rs).
