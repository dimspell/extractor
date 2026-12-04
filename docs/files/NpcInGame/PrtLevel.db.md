# PrtLevel.db

`NpcInGame/PrtLevel.db` contains eight party-member progression tables, each with 20 levels.
It has no header.
The tool reads level `n` of party slot `s` at `s * 720 + (n - 1) * 36`.

Each entry is 36 bytes.

| Offset | Size | Type | Field                    | Meaning                                                   |
| -----: | ---: | ---- | ------------------------ | --------------------------------------------------------- |
|      0 |    1 | u8   | `magic_spell_id_1`       | First magic-spell ID (255 / -1 = absent)                  |
|      1 |    1 | u8   | `magic_spell_id_2`       | Second magic-spell ID                                     |
|      2 |    1 | u8   | `magic_spell_id_3`       | Third magic-spell ID                                      |
|      3 |    1 | u8   | `padding_0x03`           | Alignment padding                                         |
|      4 |    4 | u32  | `strength`               | Offense base                                              |
|      8 |    4 | u32  | `constitution`           | Defense base                                              |
|     12 |    4 | u32  | `wisdom`                 | Magic-power base                                          |
|     16 |    2 | u16  | `health_points`          | Maximum HP                                                |
|     18 |    2 | u16  | `mana_points`            | Maximum MP                                                |
|     20 |    1 | u8   | `accuracy`               | Melee accuracy rate                                       |
|     21 |    3 | u8   | `padding_0x15..0x17`     | Alignment padding                                         |
|     24 |    1 | u8   | `dodge`                  | Melee dodge rate                                          |
|     25 |    3 | u8   | `padding_0x19..0x1b`     | Alignment padding                                         |
|     28 |    4 | u32  | `weapon_skill_level`     | Shared weapon proficiency                                 |
|     32 |    4 | u32  | `tactical_action_chance` | Percentage threshold for a tactical action (from 0 to 99) |
