# ChData.db

Holds character initial attributes.

## File Information

- **Location**: `CharacterInGame/ChData.db`
- **Format**: Binary (Little-Endian)
- **Record Size**: 84 bytes
- **Single-record file**: Contains one record with starting stats per class

## Record layout

| Offset | Size | Field                    | Type   | Meaning                                                                    |
| -----: | ---: | ------------------------ | ------ | -------------------------------------------------------------------------- |
|      0 |   30 | `unused_name`            | string | Null-padded asset identifier string (unused).                              |
|     30 |    2 | `warrior_strength`       | i16    | Strength attribute for Warrior character class                             |
|     32 |    2 | `warrior_constitution`   | i16    | Constitution attribute for Warrior character class                         |
|     34 |    2 | `warrior_wisdom`         | i16    | Wisdom attribute for Warrior character class                               |
|     36 |    2 | `warrior_agility`        | i16    | Agility attribute for Warrior character class                              |
|     38 |    2 | `knight_strength`        | i16    | Strength attribute for Knight character class                              |
|     40 |    2 | `knight_constitution`    | i16    | Constitution attribute for Knight character class                          |
|     42 |    2 | `knight_wisdom`          | i16    | Wisdom attribute for Knight character class                                |
|     44 |    2 | `knight_agility`         | i16    | Agility attribute for Knight character class                               |
|     46 |    2 | `archer_strength`        | i16    | Strength attribute for Archer character class                              |
|     48 |    2 | `archer_constitution`    | i16    | Constitution attribute for Archer character class                          |
|     50 |    2 | `archer_wisdom`          | i16    | Wisdom attribute for Archer character class                                |
|     52 |    2 | `archer_agility`         | i16    | Agility attribute for Archer character class                               |
|     54 |    2 | `mage_strength`          | i16    | Strength attribute for Mage character class                                |
|     56 |    2 | `mage_constitution`      | i16    | Constitution attribute for Mage character class                            |
|     58 |    2 | `mage_wisdom`            | i16    | Wisdom attribute for Mage character class                                  |
|     60 |    2 | `mage_agility`           | i16    | Agility attribute for Mage character class                                 |
|     62 |    2 | `reserved_stat`          | i16    | Reserved stat between class attributes and extra points (purpose unknown). |
|     64 |    4 | `warrior_offense_bonus`  | i32    | Derived-stat bonus for the Warrior class: added to offense (STR-derived).  |
|     68 |    4 | `knight_defense_bonus`   | i32    | Derived-stat bonus for the Knight class: added to defense (AGI-derived).   |
|     72 |    4 | `archer_hit_bonus`       | i32    | Archer accuracy bonus (CON-derived).                                       |
|     76 |    4 | `archer_dodge_bonus`     | i32    | Archer dodge bonus (CON-derived).                                          |
|     80 |    4 | `mage_magic_power_bonus` | i32    | Derived-stat bonus for the Mage class: added to magic_power (WIS-derived). |

The Archer class has two class derived stats (`hit` and `dodge`); the other classes have one each.
