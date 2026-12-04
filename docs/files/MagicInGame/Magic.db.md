# Magic.db

The file holds spell parameters, cast timing and visual fields. The tool keeps offset-based names for the words at offsets 48 to 56.

## File Information

- **Location**: `MagicInGame/Magic.db`
- **Format**: Binary (Little-Endian)
- **Record Size**: 88 bytes
- **No Header**: Record count derived from file size

## Record Structure (88 bytes)

All fields are little-endian `u32` values. The record ID is its zero-based position.

| Offset | Field                                            | Meaning                                                                                                                               |
| -----: | ------------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------- |
|      0 | `requires_target`                                | `0`=no target required, `1`=target required                                                                                           |
|      4 | `effect_visual_blends_with_background`           | `0`=Off, `1`=On — uses blended rendering for the initial spell visual instead of direct blitting                                      |
|      8 | `base_damage`                                    | Base damage used by the spell-damage calculation                                                                                      |
|     12 | `base_success_rate`                              | Base casting-success chance before skill adjustment                                                                                   |
|     16 | `mana_cost`                                      | Base mana cost before skill reduction; effective cost is at least 5                                                                   |
|     20 | `reserved_0x14`                                  | Inert constant; zero in the file and preserved verbatim                                                                               |
|     24 | `reserved_0x18`                                  | Signed karma threshold. A positive value refuses evil spells below it. A negative value refuses good spells above it. Zero is silent. |
|     28 | `effect_animation_repeats`                       | `0`=Off, `1`=On — repeats the target-effect animation while the target remains valid                                                  |
|     32 | `range`                                          | Maximum magic power a target may have for the spell to affect it                                                                      |
|     36 | `reserved_0x24`                                  | Projectile impact phase                                                                                                               |
|     40 | `cast_duration`                                  | Maximum casting/action progress counter                                                                                               |
|     44 | `animation_data_index`                           | Inert constant; preserved verbatim.                                                                                                   |
|  48–56 | `effect_value`, `effect_type`, `effect_modifier` | `effect_type` holds a status id. `effect_modifier` contributes the status duration.                                                   |
|     60 | `reserved_0x3c`                                  | Inert constant; zero in the file and preserved verbatim                                                                               |
|     64 | `magic_type`                                     | Magic type (0=Magic, 1=HolyMagic, 2=DarkMagic); only these three have proficiency. 3=Fire, 4=Water, 5=Earth, 6=Air have none.         |
|     68 | `target_animation_blends_with_background`        | `0`=Off, `1`=On — uses blended rendering for the target animation instead of direct blitting                                          |
|     72 | `animation_set_id`                               | Cast-animation set                                                                                                                    |
|     76 | `effect_visual_id`                               | Visual/projectile mapping selected when casting                                                                                       |
|     80 | `icon_id`                                        | UI icon ID for the spell                                                                                                              |
|     84 | `target_animation_cycles`                        | Number of times the stationary target animation cycles                                                                                |

## Field semantics

- The documented mana cost combines `mana_cost` with the magic type skill. The minimum is 5.
- The documented success chance combines `base_success_rate` with the same skill category.
- `cast_duration` controls the progress limit used by the casting/action state.
- `effect_visual_id` selects the mapping used to create the spell visual or projectile.
- The flags at offsets 4 and 68 select the renderer's palette-blending path. Clear values use direct pixel copies.
- `effect_animation_repeats` keeps the target-effect animation alive after its last frame.
- The words at offsets 20, 44 and 60 are inert constants. The tool keeps their stored values.
