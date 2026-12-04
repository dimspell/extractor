# EditItem.db

Holds consumable item-modification materials. 

### File Structure

- **Location**: `CharacterInGame/EditItem.db`
- **Encoding**: Binary (Little-Endian)
- **Text Encodings**: WINDOWS-1250
- **Header**: 4-byte record count
- **Record Size**: 268 bytes
- **Total Records**: Variable (determined by header)

## Record layout

| Offset | Size | Field               | Meaning                                                           |
| -----: | ---: | ------------------- | ----------------------------------------------------------------- |
|      0 |   30 | `name`              | Null-padded item name.                                            |
|     30 |  202 | `description`       | Null-padded description.                                          |
|    232 |    4 | `base_price`        | Shop price.                                                       |
|    236 |    4 | `runtime_item_id`   | Slot word; zero in the file, not item data.                       |
|    240 |    2 | `health_points`     | HP modifier.                                                      |
|    242 |    2 | `mana_points`       | MP modifier.                                                      |
|    244 |    2 | `strength`          | Strength modifier.                                                |
|    246 |    2 | `agility`           | Agility modifier.                                                 |
|    248 |    2 | `wisdom`            | Wisdom modifier.                                                  |
|    250 |    2 | `constitution`      | Constitution modifier.                                            |
|    252 |    2 | `to_dodge`          | Dodge modifier.                                                   |
|    254 |    2 | `to_hit`            | Accuracy modifier.                                                |
|    256 |    2 | `offense`           | Offense modifier.                                                 |
|    258 |    2 | `defense`           | Defense modifier.                                                 |
|    260 |    2 | `magical_power`     | Magical-power modifier.                                           |
|    262 |    2 | `modification_cost` | Budget charged against the weapon's remaining modification budget |
|    264 |    1 | `reserved_byte`     | Padding; always zero by default.                                  |
|    265 |    1 | `modifies_item`     | Whether this material can modify an item.                         |
|    266 |    2 | `additional_effect` | Extra effect. 1 = Fire attack, 2 = health leech                   |
