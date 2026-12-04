# Monster.db

## File Information

### Overview

The tool reads `Monster.db` as fixed-size monster records. Each record holds a name and 34 numeric fields.

### File Structure

- **Location**: `MonsterInGame/Monster.db`
- **Encoding**: Binary (Little-Endian)
- **Text Encoding**: EUC-KR
- **Record Size**: 160 bytes
- **Header**: None (count derived from file size)
- **Total Records**: Variable (file_size / 160)

### Field Definitions

| Offset | Field                     | Size | Type   | Description                                                         |
| -----: | ------------------------- | ---- | ------ | ------------------------------------------------------------------- |
|      0 | `name`                    | 24   | string | Monster name (EUC-KR encoded)                                       |
|     24 | `health_points_max`       | 4    | i32    | Maximum HP ceiling                                                  |
|     28 | `health_points_min`       | 4    | i32    | Minimum HP floor                                                    |
|     32 | `mana_points_max`         | 4    | i32    | Maximum MP limit                                                    |
|     36 | `mana_points_min`         | 4    | i32    | Minimum MP limit                                                    |
|     40 | `attack_cooldown_ticks`   | 4    | i32    | Attack animation duration                                           |
|     44 | `to_hit_max`              | 4    | i32    | Upper bound of accuracy                                             |
|     48 | `to_hit_min`              | 4    | i32    | Lower bound of accuracy                                             |
|     52 | `to_dodge_max`            | 4    | i32    | Upper bound for evasion rate                                        |
|     56 | `to_dodge_min`            | 4    | i32    | Lower bound for evasion rate                                        |
|     60 | `offense_max`             | 4    | i32    | Maximum physical damage                                             |
|     64 | `offense_min`             | 4    | i32    | Minimum physical damage                                             |
|     68 | `defense_max`             | 4    | i32    | Upper bound armor class                                             |
|     72 | `defense_min`             | 4    | i32    | Lower bound armor class                                             |
|     76 | `magic_attack_max`        | 4    | i32    | Maximum magical intensity                                           |
|     80 | `magic_attack_min`        | 4    | i32    | Minimum magical intensity                                           |
|     84 | `is_undead`               | 4    | i32    | Undead flag                                                         |
|     88 | `has_blood`               | 4    | i32    | Blood flag                                                          |
|     92 | `ai_type`                 | 4    | i32    | Combat behavior (MonsterAiType)                                     |
|     96 | `exp_gain_max`            | 4    | i32    | High roll for experience points                                     |
|    100 | `exp_gain_min`            | 4    | i32    | Low roll for experience points                                      |
|    104 | `gold_drop_max`           | 4    | i32    | Maximum gold drop                                                   |
|    108 | `gold_drop_min`           | 4    | i32    | Minimum gold drop                                                   |
|    112 | `detection_sight_size`    | 4    | i32    | Aggro radius in tiles                                               |
|    116 | `distance_range_size`     | 4    | i32    | Maximum engage distance                                             |
|    120 | `known_spell_slot1`       | 4    | i32    | Primary magic spell index                                           |
|    124 | `known_spell_slot2`       | 4    | i32    | Secondary magic spell index                                         |
|    128 | `known_spell_slot3`       | 4    | i32    | Tertiary magic spell index                                          |
|    132 | `is_oversize`             | 4    | i32    | Oversize collision flag                                             |
|    136 | `magic_level`             | 4    | i32    | Spellcasting potency                                                |
|    140 | `special_attack`          | 4    | i32    | Attack-rider status type: 1 = poison, 2 = paralysis (0 = rider off) |
|    144 | `special_attack_chance`   | 4    | i32    | Rider trigger chance in percent (roll: `rand() % 100 <= value`)     |
|    148 | `special_attack_duration` | 4    | i32    | Status duration in fixed scheduler ticks (1 tick = 55 ms)           |
|    152 | `boldness`                | 4    | i32    | Chase chance                                                        |
|    156 | `attack_speed`            | 4    | i32    | Strike chance                                                       |

### Enumeration Types

**PropertyFlag (is_undead, has_blood):**

- **0**: Absent - Property is false/absent
- **1**: Present - Property is true/present

**MonsterAiType (ai_type):**

- **0**: Aggressor
- **1**: HitAndFlee
- **2**: FleeWhenApproached
- **3**: AttackWhenOutnumbered
- **4**: TeleportTactic
- **5**: AttackWhenProvoked
- **6**: RunAwayWhenAttacked
