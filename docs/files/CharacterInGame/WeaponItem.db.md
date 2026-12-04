# WeaponItem.db

`CharacterInGame/weaponItem.db` defines weapons and armour.

## Format

- Header: 4-byte little-endian `i32` record count.
- Records: `record_count` fixed-size records of 284 bytes.
- Text: `name` and `description` are null-padded WINDOWS-1250 strings.

| Offset | Size | Type   | Field                 | Meaning                                                                  |
| -----: | ---: | ------ | --------------------- | ------------------------------------------------------------------------ |
|      0 |   30 | string | `name`                | Item name                                                                |
|     30 |  202 | string | `description`         | Item description                                                         |
|    232 |    4 | i32    | `base_price`          | Shop value                                                               |
|    236 |    4 | i32    | `weapon_item_id`      | Slot word; zero in the file, not a stable ID                             |
|    240 |    2 | i16    | `health_points`       | HP bonus                                                                 |
|    242 |    2 | i16    | `mana_points`         | MP bonus                                                                 |
|    244 |    2 | i16    | `strength`            | Strength bonus                                                           |
|    246 |    2 | i16    | `agility`             | Agility bonus                                                            |
|    248 |    2 | i16    | `wisdom`              | Wisdom/magic bonus                                                       |
|    250 |    2 | i16    | `constitution`        | Constitution bonus                                                       |
|    252 |    2 | i16    | `to_dodge`            | Evasion bonus                                                            |
|    254 |    2 | i16    | `to_hit`              | Accuracy bonus                                                           |
|    256 |    2 | i16    | `attack`              | Attack bonus                                                             |
|    258 |    2 | i16    | `defense`             | Defence bonus                                                            |
|    260 |    2 | i16    | `magical_strength`    | Magic-power bonus                                                        |
|    262 |    2 | i16    | `modification_budget` | Remaining modification budget. An edit item charge is subtracted from it |
|    264 |    4 | i32    | `proc_effect`         | Proc: 0: none, 1: burn rider, 2: health leech                            |
|    268 |    4 | i32    | `req_strength`        | Strength requirement                                                     |
|    272 |    4 | i32    | `req_agility`         | Agility requirement                                                      |
|    276 |    4 | i32    | `req_wisdom`          | Wisdom requirement                                                       |
|    280 |    4 | i32    | `req_constitution`    | Constitution requirement                                                 |

## Proc Effect

- A burn rider applies a burn status to the target.
- A health leech heals the wearer by one tenth of the target's current health, rounded up.
