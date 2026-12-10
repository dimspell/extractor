# Save File

## Scope

## File Information

- **Location**: main directory where the game has been installed
- **Encoding**: WINDOWS-1250 (for text fields)
- **Format**: Binary (little-endian)
- **Extension**: `.sav`

## Structure

Every layout table below uses the same columns. `Off` is the byte offset **relative to the start of the block the table describes** and `Size` is the field width in bytes. Only the header and the first map section have fixed absolute positions; everything after them moves with the record counts, so relative offsets are the only stable reference. 

### Top-Level Layout

| Off |   Size | Field                 | Type                  | Meaning                                                                                        |
| --: | -----: | --------------------- | --------------------- | ---------------------------------------------------------------------------------------------- |
|  +0 |      4 | `game_tmp_blob_size`  | `u32`                 | Absolute file offset at which the map-section region ends; `post_maps` begins there            |
|  +4 |      4 | `journal_block_count` | `u32`                 | Count of the map sections that follow; it can differ from the visited-map count in `post_maps` |
|  +8 |      — | `maps`                | `Vec<MapSectionData>` | Per-map world state                                                                            |
|   — |      — | `game_tmp_blob_tail`  | `Vec<u8>`             | Opaque bytes between the end of the map sections and the offset in `game_tmp_blob_size`        |
|   — |      — | `post_maps`           | `PostMapsData`        | Session header and visited-map list                                                            |
|   — |  10148 | `map_viewport_state`  | `MapViewportState`    | Isometric map viewport state                                                                   |
|   — |    240 | `sprite_paths`        | `Vec<String>`         | Character sprite paths                                                                         |
|   — |    112 | `character`           | `CharacterData`       | Character stats and position                                                                   |
|   — |      — | `inventory`           | `InventoryData`       | Raw inventory data                                                                             |
|   — |      — | `character_state`     | `CharacterState`      | Character runtime state (serials, movement, bonuses, tile)                                     |
|   — |     35 | `character_identity`  | `CharacterIdentity`   | Character name, class, and spell-bar state                                                     |
|   — |   3984 | `inventory_slots`     | `InventorySlots`      | Equipment, belt, and placement state                                                           |
|   — |     41 | `learned_spells`      | `LearnedSpells`       | One flag per learned spell                                                                     |
|   — |      4 | `party_members_count` | `u32`                 | Serialized party-member count                                                                  |
|   — |      — | `party_members`       | `Vec<PartyMember>`    | Recruited party members                                                                        |
|   — | 639284 | `events`              | `Vec<EventRecord>`    | Event scripts                                                                                  |
|   — |      — | `post_events`         | `PostEventsData`      | Walk-event log between events and journal                                                      |
|   — |  11142 | `journal`             | `JournalData`         | Journal entries                                                                                |
|   — |      — | `post_journal_bytes`  | `Vec<u8>`             | Opaque trailing bytes after the journal                                                        |

## Section Details

### Header (8 bytes)

| Off | Size | Type  | Field                 | Meaning                                                                                        |
| --: | ---: | ----- | --------------------- | ---------------------------------------------------------------------------------------------- |
|  +0 |    4 | `u32` | `game_tmp_blob_size`  | Absolute file offset at which the map-section region ends; `post_maps` begins there            |
|  +4 |    4 | `u32` | `journal_block_count` | Count of the map sections that follow; it can differ from the visited-map count in `post_maps` |

### Map Sections (`maps`)

Each visited map is a self-describing block. `n_m`, `n_n` and `n_e` are the monster, NPC and extra-object counts, `n_t` the trailer-record count, and `w`/`h`/`e`/`m`/`v` the five ground-item counts. All counts are `u32` unless the table says otherwise.

|  Off |    Size | Field                                          |
| ---: | ------: | ---------------------------------------------- |
|   +0 |       4 | `map_id`                                       |
|   +4 |       4 | monster count (u32)                            |
|   +8 | 329·n_m | `monsters` (`MonsterRecord` × n_m)             |
|   +A |       4 | NPC count (u32)                                |
| +A+4 | 349·n_n | `npcs` (`NpcRecord` × n_n)                     |
|   +B |       4 | separator word, always stored as `0`           |
| +B+4 |       4 | extra-object count (u32)                       |
|   +C | 200·n_e | `extra_objects` (`ExtraObjectRecord` × n_e)    |
|   +D |       4 | `extra_objects_trailer.tail_size` (`u32`)      |
|   +E |       2 | trailer record count (u16)                     |
| +E+2 |  24·n_t | trailer records (`ExtraObjectTrailerRecord`)   |
|   +F |       5 | Armed or used item global ID                   |
|   +G |       2 | weapon ground-item count (u16)                 |
| +G+2 |   296·w | `draw_items_weapon` (`DrawItemWeaponItem` × w) |
|   +H |       2 | heal ground-item count (u16)                   |
| +H+2 |   264·h | `draw_items_heal` (`DrawItemHealItem` × h)     |
|   +I |       2 | edit ground-item count (u16)                   |
| +I+2 |   280·e | `draw_items_edit` (`DrawItemEditItem` × e)     |
|   +J |       2 | misc ground-item count (u16)                   |
| +J+2 |   268·m | `draw_items_misc` (`DrawItemMiscItem` × m)     |
|   +K |       2 | event ground-item count (u16)                  |
| +K+2 |   252·v | `draw_items_event` (`DrawItemEventItem` × v)   |

The cursor variables are byte offsets from the start of the section: `A = 12 + 329·n_m`, `B = A + 4 + 349·n_n`, `C = B + 8`, `D = C + 200·n_e`, `E = D + 4`, `F = E + 2 + 24·n_t`, `G = F + 5`, `H = G + 2 + 296·w`, `I = H + 2 + 264·h`, `J = I + 2 + 280·e`, `K = J + 2 + 268·m`. The section ends at `K + 2 + 252·v`.

The separator word before the extra-object count is zero in stored data and carries no information. The five ground-item sections follow the trailer words in the order weapon, heal, edit, misc, event.

Each ground-item record ends with a one-based `u16` ground-object ID and two preserved padding bytes. The item category sets the ID range.

#### MonsterRecord (329 bytes)

|  Off | Size | Type    | Field                                     | Meaning                                                                                                 |
| ---: | ---: | ------- | ----------------------------------------- | ------------------------------------------------------------------------------------------------------- |
|   +0 |    4 | u32     | `ai_action_state`                         | Runtime state.                                                                                          |
|   +4 |    4 | u32     | `record_index`                            | Index of this monster in the map record list.                                                           |
|   +8 |    4 | u32     | `sprite_frame_id`                         | ID of the current sprite frame.                                                                         |
|  +12 |   21 | string  | `name`                                    | Monster name in Windows-1250 encoding.                                                                  |
|  +33 |    4 | u32     | `monster_db_id`                           | Zero-based ID of the Monster.db record.                                                                 |
|  +37 |    2 | u16     | `hp_current`                              | Current health points.                                                                                  |
|  +39 |    2 | u16     | `hp_maximum`                              | Maximum health points.                                                                                  |
|  +41 |    2 | u16     | `mp_current`                              | Current mana points.                                                                                    |
|  +43 |    2 | u16     | `mp_maximum`                              | Maximum mana points.                                                                                    |
|  +45 |    1 | u8      | `attack_cooldown_ticks`                   | Movement speed.                                                                                         |
|  +46 |    1 | u8      | `hit_rate`                                | Hit rate.                                                                                               |
|  +47 |    1 | u8      | `dodge_rate`                              | Dodge rate.                                                                                             |
|  +48 |    2 | u16     | `offense_rate`                            | Physical offense rate.                                                                                  |
|  +50 |    2 | u16     | `defense_rate`                            | Physical defense rate.                                                                                  |
|  +52 |    2 | u16     | `magic_rate`                              | Magic rate.                                                                                             |
|  +54 |    1 | u8      | `is_undead`                               | Set for undead monsters.                                                                                |
|  +55 |    1 | u8      | `has_blood`                               | Set for monsters that have blood.                                                                       |
|  +56 |    1 | u8      | `monster_ai_type`                         | AI type from Monster.db. MonsterRef can override it for a new monster.                                  |
|  +57 |    2 | u16     | `experience_on_kill`                      | Experience awarded when this monster dies.                                                              |
|  +59 |    2 | u16     | `gold_drop_on_kill`                       | Gold awarded when this monster dies.                                                                    |
|  +61 |    1 | u8      | `distance_range_size`                     | Chase distance from Monster.db.                                                                         |
|  +62 |    1 | u8      | `detection_sight_size`                    | Detection distance from Monster.db.                                                                     |
|  +63 |    1 | u8      | `aggression_flag`                         | Computed aggression flag: zero for AI types 5/6, one otherwise.                                         |
|  +64 |    1 | i8      | `spell_slot_1`                            | —                                                                                                       |
|  +65 |    1 | i8      | `spell_slot_2`                            | —                                                                                                       |
|  +66 |    1 | i8      | `spell_slot_3`                            | —                                                                                                       |
|  +67 |    1 | u8      | `oversize`                                | —                                                                                                       |
|  +68 |    4 | u32     | `magic_level`                             | Magic level from Monster.db.                                                                            |
|  +72 |    1 | u8      | `patrol_countdown`                        | Countdown used while scanning/patrolling.                                                               |
|  +73 |    1 | u8      | `behavior_flag`                           | Behaviour flag; one skips an AI action.                                                                 |
|  +74 |    1 | u8      | `ai_state`                                | Current AI state.                                                                                       |
|  +75 |    1 | u8      | `ai_sub_state`                            | Current AI sub-state.                                                                                   |
|  +76 |    1 | u8      | `movement_direction`                      | Current movement direction.                                                                             |
|  +77 |    4 | u32     | `target_position_x`                       | Target tile X coordinate.                                                                               |
|  +81 |    4 | u32     | `target_position_y`                       | Target tile Y coordinate.                                                                               |
|  +85 |    4 | u32     | `status_effect_ticks_remaining`           | Remaining ticks for the active status effect.                                                           |
|  +89 |    4 | u32     | `status_effect_type`                      | Active status-effect type. Known values: `0`=none, `1`, `2`, `3`, `4`, `7`, `12`.                       |
|  +93 |    1 | u8      | `polymorph_transition_gate`               | Gate for the saved polymorph form.                                                                      |
|  +94 |    4 | u32     | `combat_target_entity_index`              | Runtime entity index of the current combat target.                                                      |
|  +98 |    4 | u32     | `event_id_on_kill`                        | Event ID that runs when this monster dies.                                                              |
| +102 |    4 | i32     | `status_effect_parameter`                 | Status-effect parameter. `-1` means no parameter; type 3 stores a monster ID here.                      |
| +106 |    2 | u16     | `current_position_x`                      | Current tile X coordinate.                                                                              |
| +108 |    2 | u16     | `current_position_y`                      | Current tile Y coordinate.                                                                              |
| +110 |    2 | u16     | `spawn_position_x`                        | Spawn tile X coordinate.                                                                                |
| +112 |    2 | u16     | `spawn_position_y`                        | Spawn tile Y coordinate.                                                                                |
| +114 |    2 | u16     | `path_target_x`                           | Target tile X coordinate of the current path.                                                           |
| +116 |    2 | u16     | `path_target_y`                           | Target tile Y coordinate of the current path.                                                           |
| +118 |    1 | u8      | `render_direction_flag`                   | Sprite mirroring flag: 0=normal, 1=mirrored.                                                            |
| +119 |    1 | u8      | `cell_offset_x`                           | Screen-space X offset while moving between cells.                                                       |
| +120 |    1 | u8      | `cell_offset_y`                           | Screen-space Y offset while moving between cells.                                                       |
| +121 |    2 | u16     | `own_entity_id`                           | This entity's own id.                                                                                   |
| +123 |    1 | u8      | `marker_byte`                             | Marker byte; `0xff` in stored records.                                                                  |
| +124 |    1 | u8      | `movement_animation_frame`                | Current frame within the active movement animation.                                                     |
| +125 |    1 | u8      | `dead_or_removed_flag`                    | Dead or removed flag                                                                                    |
| +126 |    1 | u8      | `sprite_render_override_pending`          | One-shot sprite-render override: 0=normal rendering, 1=use the override path once.                      |
| +127 |    4 | u32     | `movement_animation_frame_count`          | Number of sprite frames in one directional movement sequence.                                           |
| +131 |    4 | u32     | `periodic_status_animation_timer`         | Status-effect animation timer (type `1`)                                                                |
| +135 |    4 | u32     | `status_effect_animation_frame`           | Current frame of the active status-effect animation.                                                    |
| +139 |    1 | u8      | `status_effect_animation_active`          | Status-effect animation state: 0=inactive, 1=playing.                                                   |
| +140 |    4 | u32     | `status_effect_animation_ticks_remaining` | Remaining ticks for the active status-effect animation.                                                 |
| +144 |    1 | u8      | `ground_effect_animation_active`          | Ground-effect animation state: 0=inactive, 1=playing.                                                   |
| +145 |    4 | u32     | `ground_effect_animation_frame`           | Current frame of the ground-effect animation.                                                           |
| +149 |    4 | i32     | `selected_spell_id`                       | Selected spell id; `-1` means none.                                                                     |
| +153 |    4 | u32     | `path_buffer_length`                      | Number of entries in the movement path buffer.                                                          |
| +157 |    4 | u32     | `path_buffer_index`                       | Current entry in the movement path buffer.                                                              |
| +161 |    4 | i32     | `loot_item1`                              | First item that this monster can drop.                                                                  |
| +165 |    4 | i32     | `loot_item2`                              | Second item that this monster can drop.                                                                 |
| +169 |    4 | i32     | `loot_item3`                              | Third item that this monster can drop.                                                                  |
| +173 |    4 | u32     | `force_ai_update`                         | MonsterRef `force_ai_update`. The save format stores it before `drop_all_loot`.                         |
| +177 |    4 | u32     | `drop_all_loot`                           | MonsterRef `drop_all_loot`. The save format stores it after `force_ai_update`.                          |
| +181 |    4 | u32     | `respawn_timer`                           | Respawn countdown in ticks; starts at 12,000.                                                           |
| +185 |    4 | u32     | `saved_sprite_frame_id`                   | Sprite frame saved before a temporary animation replaces it.                                            |
| +189 |    4 | u32     | `saved_render_direction`                  | Render direction saved before a temporary animation replaces it.                                        |
| +193 |    4 | u32     | `special_attack`                          | Special attack ID from Monster.db (attack-rider status type: 1 = poison, 2 = paralysis; 0 = rider off). |
| +197 |    4 | u32     | `special_attack_chance`                   | Attack-rider trigger chance in percent                                                                  |
| +201 |    4 | u32     | `special_attack_duration`                 | Status duration in fixed 55 ms scheduler ticks.                                                         |
| +205 |    4 | u32     | `special_attack_effect_ticks_remaining`   | Remaining ticks for the special-attack visual effect (the journalled rider countdown on the victim).    |
| +209 |    4 | u32     | `special_attack_effect_frame`             | Current frame of the special-attack visual effect.                                                      |
| +213 |    4 | u32     | `boldness`                                | Boldness value from Monster.db.                                                                         |
| +217 |    4 | u32     | `attack_speed`                            | Attack speed from Monster.db.                                                                           |
| +221 |    1 | u8      | `guard_flag`                              | One for guard monsters.                                                                                 |
| +222 |    1 | u8      | `guard_effect_active`                     | Guard visual state: 0=inactive, 1=playing.                                                              |
| +223 |    4 | u32     | `guard_effect_frame`                      | Current frame of the guard visual effect.                                                               |
| +227 |    1 | u8      | `blood_effect_active`                     | Blood-hit visual state: 0=inactive, 1=playing.                                                          |
| +228 |    4 | u32     | `blood_effect_frame`                      | Current frame of the blood-hit visual effect.                                                           |
| +232 |    4 | u32     | `blood_effect_direction`                  | Blood-effect direction index (`0`-`7`)                                                                  |
| +236 |    1 | u8      | `timed_overlay_active`                    | Timed overlay state: 0=inactive, 1=active.                                                              |
| +237 |    4 | u32     | `timed_overlay_ticks_remaining`           | Remaining ticks for the timed overlay.                                                                  |
| +241 |    4 | u32     | `flee_throttle`                           | Throttle countdown before the next flee check.                                                          |
| +245 |    1 | u8      | `sight_backup`                            | Backup of `detection_sight_size`.                                                                       |
| +246 |    1 | u8      | `patrol_countdown_backup`                 | Backup of `patrol_countdown`.                                                                           |
| +247 |    1 | u8      | `hidden_or_delisted_flag`                 | Hides the monster from the active list when set.                                                        |
| +248 |    4 | u32     | `path_waypoint_x`                         | X coordinate of the one eight-byte path waypoint node.                                                  |
| +252 |    4 | u32     | `path_waypoint_y`                         | Y coordinate of the same path waypoint node. These two words form one node, not two separate positions. |
| +256 |    1 | u8      | `polymorph_form_present`                  | A 72-byte polymorph form record follows when this is non-zero.                                          |
| +257 |   72 | Vec<u8> | `polymorph_form_record`                   | Polymorph form record.                                                                                  |

`polymorph_form_record` is a 72-byte tail, present only when `polymorph_form_present` is non-zero.

#### NpcRecord (349 bytes)

|  Off | Size | Type   | Field                           | Meaning                                                                                   |
| ---: | ---: | ------ | ------------------------------- | ----------------------------------------------------------------------------------------- |
|   +0 |   64 | string | `name`                          | NPC name in Windows-1250 encoding.                                                        |
|  +64 |   64 | string | `role_description`              | NPC role or description in Windows-1250 encoding.                                         |
| +128 |    4 | u32    | `movement_state`                | Movement state: 0=idle, 1=following a path, 8=removed from normal movement.               |
| +132 |    4 | u32    | `tile_data_entry`               | —                                                                                         |
| +136 |    4 | u32    | `path_progress`                 | —                                                                                         |
| +140 |    2 | u16    | `current_position_x`            | —                                                                                         |
| +142 |    2 | u16    | `current_position_y`            | —                                                                                         |
| +144 |    2 | u16    | `last_position_x`               | —                                                                                         |
| +146 |    2 | u16    | `last_position_y`               | —                                                                                         |
| +148 |    2 | u16    | `target_position_x`             | —                                                                                         |
| +150 |    2 | u16    | `target_position_y`             | —                                                                                         |
| +152 |    2 | u16    | `path_destination_x`            | —                                                                                         |
| +154 |    2 | u16    | `path_destination_y`            | —                                                                                         |
| +156 |    1 | u8     | `render_direction_flag`         | Runtime render parameter.                                                                 |
| +157 |    1 | u8     | `cell_offset_x`                 | —                                                                                         |
| +158 |    1 | u8     | `cell_offset_y`                 | —                                                                                         |
| +159 |    2 | u16    | `map_npc_index_plus_500`        | Persistent NPC index plus 500.                                                            |
| +161 |    1 | u8     | `path_step_direction`           | Active path-step direction; values listed below                                           |
| +162 |    1 | u8     | `path_step_animation_frame`     | Animation frame within the active path step                                               |
| +163 |    4 | u32    | `path_handle`                   | —                                                                                         |
| +167 |    4 | u32    | `path_step_counter`             | —                                                                                         |
| +171 |    1 | u8     | `npc_ini_id`                    | NPC ID from the NpcRef record.                                                            |
| +172 |    1 | u8     | `patrol_waypoint_count`         | —                                                                                         |
| +173 |    1 | u8     | `current_patrol_waypoint_index` | —                                                                                         |
| +174 |    1 | u8     | `world_active`                  | Whether the NPC currently occupies and renders in the world: 0=inactive, 1=active.        |
| +175 |    1 | u8     | `transient_spawn`               | NPC lifetime: 0=map-defined, 1=created dynamically for the current runtime.               |
| +176 |    1 | u8     | `removed_from_world`            | Persistent removal state: 0=normal, 1=removed from the map.                               |
| +177 |    1 | u8     | `event_npc_origin`              | NPC source: 0=regular map NPC, 1=event-created NPC.                                       |
| +178 |    1 | u8     | `current_waypoint_index`        | —                                                                                         |
| +179 |    1 | u8     | `player_interaction_latched`    | Player-interaction latch: 0=not interacting, 1=interaction already started.               |
| +180 |    4 | u32    | `wait_tick_counter`             | —                                                                                         |
| +184 |    4 | u32    | `padding_0x90`                  | Alignment padding word; zero by default.                                                  |
| +188 |    4 | u32    | `footprint_flag`                | Large-footprint flag: zero means single-tile occupancy, one means a 3×3 footprint.        |
| +192 |    1 | u8     | `npc_ref_party_member_slot`     | Party-member slot from NpcRef.                                                            |
| +193 |    4 | u32    | `npc_ref_show_on_event_id`      | Event ID that controls NPC visibility.                                                    |
| +197 |    1 | u8     | `npc_ref_movement_mode`         | NpcRef movement mode: static, waypoint, or random-in-rectangle.                           |
| +198 |    4 | u32    | `waypoint1_filled`              | —                                                                                         |
| +202 |    4 | u32    | `waypoint1_x`                   | —                                                                                         |
| +206 |    4 | u32    | `waypoint1_y`                   | —                                                                                         |
| +210 |    4 | u32    | `waypoint1_wait_time`           | —                                                                                         |
| +214 |    4 | u32    | `waypoint1_facing_direction`    | —                                                                                         |
| +218 |    4 | u32    | `waypoint1_animation_category`  | Animation category for waypoint arrival (`0` = idle, `1` = walking); zero in stored saves |
| +222 |    4 | u32    | `waypoint2_filled`              | —                                                                                         |
| +226 |    4 | u32    | `waypoint2_x`                   | —                                                                                         |
| +230 |    4 | u32    | `waypoint2_y`                   | —                                                                                         |
| +234 |    4 | u32    | `waypoint2_wait_time`           | —                                                                                         |
| +238 |    4 | u32    | `waypoint2_facing_direction`    | —                                                                                         |
| +242 |    4 | u32    | `waypoint2_animation_category`  | Animation category for waypoint arrival (`0` = idle, `1` = walking); zero in stored saves |
| +246 |    4 | u32    | `waypoint3_filled`              | —                                                                                         |
| +250 |    4 | u32    | `waypoint3_x`                   | —                                                                                         |
| +254 |    4 | u32    | `waypoint3_y`                   | —                                                                                         |
| +258 |    4 | u32    | `waypoint3_wait_time`           | —                                                                                         |
| +262 |    4 | u32    | `waypoint3_facing_direction`    | —                                                                                         |
| +266 |    4 | u32    | `waypoint3_animation_category`  | Animation category for waypoint arrival (`0` = idle, `1` = walking); zero in stored saves |
| +270 |    4 | u32    | `waypoint4_filled`              | —                                                                                         |
| +274 |    4 | u32    | `waypoint4_x`                   | —                                                                                         |
| +278 |    4 | u32    | `waypoint4_y`                   | —                                                                                         |
| +282 |    4 | u32    | `waypoint4_wait_time`           | —                                                                                         |
| +286 |    4 | u32    | `waypoint4_facing_direction`    | —                                                                                         |
| +290 |    4 | u32    | `waypoint4_animation_category`  | Animation category for waypoint arrival (`0` = idle, `1` = walking); zero in stored saves |
| +294 |    4 | u32    | `activation_rect_x1`            | Activation rectangle, first X coordinate.                                                 |
| +298 |    4 | u32    | `activation_rect_y1`            | Activation rectangle, first Y coordinate.                                                 |
| +302 |    4 | u32    | `activation_rect_x2`            | Activation rectangle, second X coordinate.                                                |
| +306 |    4 | u32    | `activation_rect_y2`            | Activation rectangle, second Y coordinate.                                                |
| +310 |    1 | u8     | `npc_ref_interaction_mode`      | NpcRef interaction mode.                                                                  |
| +311 |    4 | u32    | `npc_ref_interaction_result`    | Packed NpcRef interaction result (`item \| parameter << 16`).                             |
| +315 |    1 | u8     | `npc_ref_interaction_range`     | NpcRef interaction range offset plus one.                                                 |
| +316 |    4 | u32    | `npc_ref_dialog_id`             | —                                                                                         |
| +320 |    1 | u8     | `dialogue_face_sprite_id`       | —                                                                                         |
| +321 |    4 | u32    | `move_mode`                     | Zero is normal movement. One moves to the target.                                         |
| +325 |    4 | u32    | `start_dialogue_on_arrival`     | Arrival action: 0=normal arrival, 1=start the configured dialogue on arrival.             |
| +329 |    4 | u32    | `runtime_target_position_x`     | —                                                                                         |
| +333 |    4 | u32    | `runtime_target_position_y`     | —                                                                                         |
| +337 |    4 | u32    | `arrival_dialogue_id`           | Dialogue ID used when `start_dialogue_on_arrival` is 1.                                   |
| +341 |    4 | u32    | `freeze_flag`                   | —                                                                                         |
| +345 |    4 | u32    | `freeze_counter`                | —                                                                                         |

#### ExtraObjectRecord (200 bytes)

|  Off | Size | Type    | Field                            | Meaning                                                                                                      |
| ---: | ---: | ------- | -------------------------------- | ------------------------------------------------------------------------------------------------------------ |
|   +0 |    4 | u32     | `render_state_slot`              | Active render-state slot (`0`-`2`)                                                                           |
|   +4 |    4 | u32     | `render_variant_index`           | Render variant index for the active render-state slot                                                        |
|   +8 |    4 | u32     | `current_sprite_frame`           | Current frame index in the object's sprite animation.                                                        |
|  +12 |    2 | u16     | `map_object_id`                  | Maps to `ExtraRef.map_object_id`.                                                                            |
|  +14 |    1 | u8      | `extra_definition_id`            | `Extra.ini` record ID; each named extra maps to one `Extra.ini` record                                       |
|  +15 |   32 | string  | `object_name`                    | —                                                                                                            |
|  +47 |    1 | u8      | `object_type`                    | —                                                                                                            |
|  +48 |    4 | u32     | `map_x`                          | Tile coordinate X — structural parallel to `ExtraRef.map_x`.                                                 |
|  +52 |    4 | u32     | `map_y`                          | Tile coordinate Y — structural parallel to `ExtraRef.map_y`.                                                 |
|  +56 |    1 | u8      | `direction`                      | Structural parallel to `ExtraRef.direction`.                                                                 |
|  +57 |    3 | [u8; 3] | `direction_padding`              | —                                                                                                            |
|  +60 |    4 | u32     | `interaction_state`              | `ExtraRef.interaction_state`; the object's mutable activation state.                                         |
|  +64 |    4 | u32     | `requires_key`                   | Key/requirement configuration from `ExtraRef.requires_key`.                                                  |
|  +68 |    4 | u32     | `required_item`                  | Required item, stored as one packed inventory-item word (see `ExtraRef.required_item`)                       |
|  +72 |    4 | u32     | `required_item2`                 | Second required item, stored as one packed inventory-item word.                                              |
|  +76 |    4 | u32     | `requirement_range_2_start`      | —                                                                                                            |
|  +80 |    4 | u32     | `requirement_range_2_end`        | —                                                                                                            |
|  +84 |    4 | u32     | `requirement_range_3_start`      | —                                                                                                            |
|  +88 |    4 | u32     | `requirement_range_3_end`        | —                                                                                                            |
|  +92 |    4 | u32     | `gold_amount`                    | —                                                                                                            |
|  +96 |    4 | u32     | `loot_item`                      | Loot item, stored as one packed inventory-item word (see `ExtraRef.loot_item`).                              |
| +100 |    4 | u32     | `loot_item_count`                | —                                                                                                            |
| +104 |    4 | u32     | `additional_loot_1`              | —                                                                                                            |
| +108 |    4 | u32     | `additional_loot_1_count`        | —                                                                                                            |
| +112 |    4 | u32     | `additional_loot_2`              | —                                                                                                            |
| +116 |    4 | u32     | `additional_loot_2_count`        | Quantity of the third loot item. See `ExtraRef`.                                                             |
| +120 |    4 | u32     | `loot_delivery_mode`             | Loot delivery mode. See `ExtraRef`.                                                                          |
| +124 |    4 | u32     | `is_trapped`                     | Trap arming flag. See `ExtraRef`.                                                                            |
| +128 |    4 | u32     | `trap_spell_id`                  | Trap spell id. See `ExtraRef`.                                                                               |
| +132 |    4 | u32     | `padding_0x78`                   | Padding word; zero in all records                                                                            |
| +136 |    4 | u32     | `padding_0x7c`                   | Padding word; zero in all records                                                                            |
| +140 |    4 | u32     | `use_counter`                    | Remaining interaction uses. See `ExtraRef`.                                                                  |
| +144 |    4 | u32     | `interaction_event_id`           | —                                                                                                            |
| +148 |    4 | u32     | `interaction_message_id`         | —                                                                                                            |
| +152 |    4 | u32     | `footprint_width`                | —                                                                                                            |
| +156 |    4 | u32     | `footprint_height`               | —                                                                                                            |
| +160 |    1 | u8      | `footprint_orientation`          | —                                                                                                            |
| +161 |    1 | u8      | `interaction_range`              | `ExtraRef.interaction_range`.                                                                                |
| +162 |    2 | [u8; 2] | `interaction_range_padding`      | —                                                                                                            |
| +164 |    4 | u32     | `is_quest_element`               | —                                                                                                            |
| +168 |    4 | u32     | `post_activation_tile_flag`      | —                                                                                                            |
| +172 |    4 | u32     | `post_activation_footprint_mode` | —                                                                                                            |
| +176 |    4 | u32     | `reset_to_base_sprite_frame`     | —                                                                                                            |
| +180 |    4 | u32     | `alternate_render_mode`          | —                                                                                                            |
| +184 |    4 | u32     | `wave_index`                     | Wave.ini open-SFX index. See `ExtraRef`.                                                                     |
| +188 |    4 | u32     | `active_overlay_enabled`         | Active-object overlay: 0=disabled, non-zero=enabled.                                                         |
| +192 |    4 | u32     | `map_object_active`              | Map-grid/update participation: 0=inactive, non-zero=active.                                                  |
| +196 |    4 | u32     | `interaction_pending`            | Pending interaction latch, cleared after the interaction runs. Values: 0=no request, 1=activation requested. |

#### MapExtraObjectsTrailer

A byte-length-framed block. `tail_size` covers everything after its own field: the `u16` pending count, the pending records, the three offer words and the five ground-item section counts.

|       Off |   Size | Type  | Field                      | Meaning                                                                 |
| --------: | -----: | ----- | -------------------------- | ----------------------------------------------------------------------- |
|        +0 |      4 | `u32` | `tail_size`                | Byte size of the block that follows this field                          |
|        +4 |      2 | `u16` | pending record count       | Number of `records` that follow                                         |
|        +6 | 24·n_t | —     | `records`                  | Pending mid-flight ground-item drops (`ExtraObjectTrailerRecord` × n_t) |
| +6+24·n_t |      1 | `u8`  | `give_offer_active`        | Give-item offer active flag                                             |
| +7+24·n_t |      2 | `u16` | `pending_target_object_id` | Pending target extra-object ID (object ID + 700)                        |
| +9+24·n_t |      2 | `u16` | `armed_item_global_id`     | Armed or used item global ID                                            |

`tail_size` equals `17 + 24·n_t + 296·w + 264·h + 280·e + 268·m + 252·v`: the 17 fixed bytes are the pending count, the three offer words and the five ground-item counts.

#### ExtraObjectTrailerRecord (24 bytes)

| Off | Size | Type    | Field                  | Meaning                                                                                                                               |
| --: | ---: | ------- | ---------------------- | ------------------------------------------------------------------------------------------------------------------------------------- |
|  +0 |    1 | u8      | `item_category`        | Ground-item category: 1 weapon, 2 heal, 3 edit, 4 misc/gold, 5 event.                                                                 |
|  +1 |    1 | u8      | `padding_0x01`         | Padding byte at offset `0x01`.                                                                                                        |
|  +2 |    2 | u16     | `global_item_id`       | Global cross-category item id: category base (`0x000`/`0x100`/ `0x200`/`0x300`/`0x400`) plus the per-category def id.                 |
|  +4 |    1 | u8      | `landing_draw_count`   | Landing-animation draw counter; starts at 0                                                                                           |
|  +5 |    1 | u8      | `landing_draw_limit`   | Draw-visit limit of the landing animation; 3 by default. The commit into the tile happens on the visit where count reaches the limit. |
|  +6 |    2 | [u8; 2] | `padding_0x06_0x07`    | Padding bytes at offsets `0x06`-`0x07`.                                                                                               |
|  +8 |    4 | u32     | `category_table_index` | Index of the placed definition copy in the per-category ground-item instance table                                                    |
| +12 |    2 | u16     | `owner_player_id`      | -                                                                                                               |
| +14 |    2 | [u8; 2] | `padding_0x0e_0x0f`    | Padding bytes at offsets `0x0e`-`0x0f`.                                                                                               |
| +16 |    4 | i32     | `map_x`                | Drop position X (map tile coordinate).                                                                                                |
| +20 |    4 | i32     | `map_y`                | Drop position Y (map tile coordinate).                                                                                                |

Five fixed-size records, one per item category, stored in the map section after the trailer words. All five carry a copy of the item definition from its database file followed by the map coordinates and the ground-object ID.

#### DrawItemWeaponItem (296 bytes)

|  Off | Size | Type    | Field                           | Meaning                                                                  |
| ---: | ---: | ------- | ------------------------------- | ------------------------------------------------------------------------ |
|   +0 |   30 | string  | `name`                          | Item name                                                                |
|  +30 |  202 | string  | `description`                   | Item description                                                         |
| +232 |    4 | u32     | `base_price`                    | Shop value                                                               |
| +236 |    4 | u32     | `weapon_item_id`                | Slot word; zero in the file, not a stable ID                             |
| +240 |    2 | i16     | `health_points`                 | HP bonus                                                                 |
| +242 |    2 | i16     | `mana_points`                   | MP bonus                                                                 |
| +244 |    2 | i16     | `strength`                      | Strength bonus                                                           |
| +246 |    2 | i16     | `agility`                       | Agility bonus                                                            |
| +248 |    2 | i16     | `wisdom`                        | Wisdom/magic bonus                                                       |
| +250 |    2 | i16     | `constitution`                  | Constitution bonus                                                       |
| +252 |    2 | i16     | `to_dodge`                      | Evasion bonus                                                            |
| +254 |    2 | i16     | `to_hit`                        | Accuracy bonus                                                           |
| +256 |    2 | i16     | `attack`                        | Attack bonus                                                             |
| +258 |    2 | i16     | `defense`                       | Defence bonus                                                            |
| +260 |    2 | i16     | `magical_strength`              | Magic-power bonus                                                        |
| +262 |    2 | i16     | `modification_budget`           | Remaining modification budget. An edit item charge is subtracted from it |
| +264 |    4 | i32     | `weapon_proc`                   | Proc carried by the weapon; the proc ID is the low byte                  |
| +268 |    4 | i32     | `req_strength`                  | Strength requirement, stored as the 32-bit word at offset `270`.         |
| +272 |    4 | i32     | `req_agility`                   | Agility requirement, 32-bit word at offset `274`.                        |
| +276 |    4 | i32     | `req_wisdom`                    | Wisdom requirement, 32-bit word at offset `278`.                         |
| +280 |    4 | i32     | `req_constitution`              | Constitution requirement, 32-bit word at offset `282`.                   |
| +284 |    4 | u32     | `map_coordinate_x`              | —                                                                        |
| +288 |    4 | u32     | `map_coordinate_y`              | —                                                                        |
| +292 |    2 | u16     | `ground_item_object_id`         | One-based ground-object ID for the map grid                              |
| +294 |    2 | [u8; 2] | `ground_item_object_id_padding` | Preserved bytes following the ground-item object ID.                     |

#### DrawItemHealItem (264 bytes)

|  Off | Size | Type    | Field                           | Meaning                                                                       |
| ---: | ---: | ------- | ------------------------------- | ----------------------------------------------------------------------------- |
|   +0 |   30 | string  | `name`                          | Item name                                                                     |
|  +30 |  202 | string  | `description`                   | Item description                                                              |
| +232 |    4 | u32     | `base_price`                    | Shop value                                                                    |
| +236 |    4 | u32     | `heal_item_id`                  | —                                                                             |
| +240 |    2 | i16     | `health_points`                 | —                                                                             |
| +242 |    2 | i16     | `mana_points`                   | —                                                                             |
| +244 |    1 | u8      | `restore_full_health`           | —                                                                             |
| +245 |    1 | u8      | `restore_full_mana`             | —                                                                             |
| +246 |    1 | u8      | `poison_heal`                   | —                                                                             |
| +247 |    1 | u8      | `cures_paralysis`               | —                                                                             |
| +248 |    1 | u8      | `polimorph_heal`                | —                                                                             |
| +249 |    1 | u8      | `reserved_0xf9`                 | Padding byte at offset `0xf9` of the item definition.                         |
| +250 |    2 | u16     | `stock_instance_count`          | Stock instance count from the item definition's `0xfa` word; zero by default. |
| +252 |    4 | u32     | `map_coordinate_x`              | —                                                                             |
| +256 |    4 | u32     | `map_coordinate_y`              | —                                                                             |
| +260 |    2 | u16     | `ground_item_object_id`         | One-based ground-object ID for the map grid                                   |
| +262 |    2 | [u8; 2] | `ground_item_object_id_padding` | Preserved bytes following the ground-item object ID.                          |

#### DrawItemEditItem (280 bytes)

|  Off | Size | Type    | Field                           | Meaning                                              |
| ---: | ---: | ------- | ------------------------------- | ---------------------------------------------------- |
|   +0 |   30 | string  | `name`                          | Item name                                            |
|  +30 |  202 | string  | `description`                   | Item description                                     |
| +232 |    4 | u32     | `base_price`                    | Shop value                                           |
| +236 |    4 | u32     | `edit_item_id`                  | —                                                    |
| +240 |    2 | i16     | `health_points`                 | —                                                    |
| +242 |    2 | i16     | `mana_points`                   | —                                                    |
| +244 |    2 | i16     | `strength`                      | —                                                    |
| +246 |    2 | i16     | `agility`                       | —                                                    |
| +248 |    2 | i16     | `wisdom`                        | —                                                    |
| +250 |    2 | i16     | `constitution`                  | —                                                    |
| +252 |    2 | i16     | `to_dodge`                      | —                                                    |
| +254 |    2 | i16     | `to_hit`                        | —                                                    |
| +256 |    2 | i16     | `offense`                       | —                                                    |
| +258 |    2 | i16     | `defense`                       | —                                                    |
| +260 |    2 | i16     | `magical_power`                 | —                                                    |
| +262 |    2 | i16     | `modification_cost`             | —                                                    |
| +264 |    1 | u8      | `reserved_0x108`                | Padding byte at offset `0x108`; zero by default.     |
| +265 |    1 | u8      | `modifies_item`                 | —                                                    |
| +266 |    2 | i16     | `additional_effect`             | —                                                    |
| +268 |    4 | u32     | `map_coordinate_x`              | —                                                    |
| +272 |    4 | u32     | `map_coordinate_y`              | —                                                    |
| +276 |    2 | u16     | `ground_item_object_id`         | One-based ground-object ID for the map grid          |
| +278 |    2 | [u8; 2] | `ground_item_object_id_padding` | Preserved bytes following the ground-item object ID. |

#### DrawItemMiscItem (268 bytes)

|  Off | Size | Type    | Field                           | Meaning                                              |
| ---: | ---: | ------- | ------------------------------- | ---------------------------------------------------- |
|   +0 |   30 | string  | `name`                          | Item name                                            |
|  +30 |  202 | string  | `description`                   | Item description                                     |
| +232 |    4 | u32     | `base_price`                    | Shop value                                           |
| +236 |    4 | u32     | `rune_mark_x`                   | —                                                    |
| +240 |    4 | u32     | `rune_mark_y`                   | —                                                    |
| +244 |    4 | u32     | `rune_mark_map_id`              | —                                                    |
| +248 |    4 | u32     | `unassigned_word`               | —                                                    |
| +252 |    4 | u32     | `misc_item_id`                  | —                                                    |
| +256 |    4 | u32     | `map_coordinate_x`              | —                                                    |
| +260 |    4 | u32     | `map_coordinate_y`              | —                                                    |
| +264 |    2 | u16     | `ground_item_object_id`         | One-based ground-object ID for the map grid          |
| +266 |    2 | [u8; 2] | `ground_item_object_id_padding` | Preserved bytes following the ground-item object ID. |

#### DrawItemEventItem (252 bytes)

|  Off | Size | Type    | Field                           | Meaning                                              |
| ---: | ---: | ------- | ------------------------------- | ---------------------------------------------------- |
|   +0 |   30 | string  | `name`                          | Item name                                            |
|  +30 |  202 | string  | `description`                   | Item description                                     |
| +232 |    4 | u32     | `base_price`                    | Shop value                                           |
| +236 |    4 | u32     | `event_item_id`                 | —                                                    |
| +240 |    4 | u32     | `map_coordinate_x`              | —                                                    |
| +244 |    4 | u32     | `map_coordinate_y`              | —                                                    |
| +248 |    2 | u16     | `ground_item_object_id`         | One-based ground-object ID for the map grid          |
| +250 |    2 | [u8; 2] | `ground_item_object_id_padding` | Preserved bytes following the ground-item object ID. |

### Post-Maps Data (`post_maps`)

`P` is the byte length of the preserved world-object records (`8 × world_object_count`) and `K` the visited-map count.

|   Off | Size | Type  | Field                   | Meaning                                                                                          |
| ----: | ---: | ----- | ----------------------- | ------------------------------------------------------------------------------------------------ |
|    +0 |    4 | `u32` | `world_object_count`    | World object count of the final map block (saves store zero)                                     |
|    +4 |    P | —     | `world_object_bytes`    | Preserved 8-byte world-object records, `world_object_count` of them                              |
|  +4+P |    4 | `f32` | `game_version`          | Game version value stored in the save header                                                     |
|  +8+P |    4 | `u32` | `current_allmap_id`     | `AllMap.ini.id` for the loaded map's files, geometry, name, dialogue, and lighting               |
| +12+P |    4 | `u32` | `entrance_row_index`    | `Ref/Map.ini.id` for the entrance configuration, including spawn coordinates and placement files |
| +16+P |    4 | `u32` | `avatar_layer_index`    | Reserved header word (zero by default)                                                           |
| +20+P |    4 | `u32` | `monster_record_stride` | Size of a MonsterRecord (329 in saves)                                                           |
| +24+P |    4 | `u32` | `npc_record_stride`     | Size of an NpcRecord (349 in saves)                                                              |
| +28+P |    4 | `u32` | `spell_state_stride`    | Record size for an unused map-object section (zero by default)                                   |
| +32+P |    4 | `u32` | `extra_record_stride`   | Size of an ExtraObjectRecord (200 in saves)                                                      |
| +36+P |    4 | `u32` | `journal_block_count`   | Number of visited maps in the session header                                                     |
| +40+P |  4·K | `u32` | `map_ids`               | IDs of the visited maps                                                                          |

The two map identifiers address different tables. `current_allmap_id` refers to the map entry in `AllMap.ini`. `entrance_row_index` refers to an entrance record in `Ref/Map.ini`. Several `Ref/Map.ini` records can share one `AllMap.ini` ID with different spawn coordinates.

### Map Viewport State (`map_viewport_state`)

A fixed-size block of 10,148 bytes:

|     Off |   Size | Type                  | Field                          | Meaning                                                          |
| ------: | -----: | --------------------- | ------------------------------ | ---------------------------------------------------------------- |
|      +0 |     16 | MapViewportRect       | `viewport_clip_rect`           | Fixed screen rectangle in which the map is drawn.                |
|     +16 |     16 | MapViewportRect       | `map_projection_rect`          | Projected map rectangle translated as the camera scrolls.        |
|     +32 |     96 | [MapTileReference; 8] | `camera_boundary_tiles`        | Eight map-tile references for the camera bounds                  |
|    +128 | 10,000 | Vec<MapViewportCell>  | `cells`                        | Cached screen-to-map lookup cells.                               |
| +10,128 |      4 | i32                   | `scroll_direction`             | Smooth-scroll direction (`-1` = idle, `0`-`7` clockwise from up) |
| +10,132 |      4 | u32                   | `smooth_scroll_offset_x`       | Accumulated horizontal sub-tile offset during smooth scrolling.  |
| +10,136 |      4 | u32                   | `smooth_scroll_offset_y`       | Accumulated vertical sub-tile offset during smooth scrolling.    |
| +10,140 |      4 | u32                   | `scroll_animation_frame`       | Current frame of the smooth-scroll animation.                    |
| +10,144 |      4 | u32                   | `scroll_animation_frame_count` | Number of frames in the active smooth-scroll animation.          |

The 10,000-byte `cells` array holds 500 `MapViewportCell` records of 20 bytes each.

#### MapViewportRect (16 bytes)

| Off | Size | Type | Field    | Meaning |
| --: | ---: | ---- | -------- | ------- |
|  +0 |    4 | u32  | `left`   | —       |
|  +4 |    4 | u32  | `top`    | —       |
|  +8 |    4 | u32  | `right`  | —       |
| +12 |    4 | u32  | `bottom` | —       |

#### MapTileReference (12 bytes)

| Off | Size | Type | Field            | Meaning |
| --: | ---: | ---- | ---------------- | ------- |
|  +0 |    4 | u32  | `map_x`          | —       |
|  +4 |    4 | u32  | `map_y`          | —       |
|  +8 |    4 | u32  | `map_tile_index` | —       |

#### MapViewportCell (20 bytes)

| Off | Size | Type | Field            | Meaning |
| --: | ---: | ---- | ---------------- | ------- |
|  +0 |    4 | u32  | `screen_x`       | —       |
|  +4 |    4 | u32  | `screen_y`       | —       |
|  +8 |    4 | u32  | `map_x`          | —       |
| +12 |    4 | u32  | `map_y`          | —       |
| +16 |    4 | u32  | `map_tile_index` | —       |

`map_tile_index` is computed as `map_y * map_width + map_x`.

### Sprite Paths (240 bytes)

Four fixed-size null-terminated WINDOWS-1250 strings:

|  Off | Size | Type     | Field         | Meaning               |
| ---: | ---: | -------- | ------------- | --------------------- |
|   +0 |   60 | `string` | sprite path 1 | Character sprite path |
|  +60 |   60 | `string` | sprite path 2 | Character sprite path |
| +120 |   60 | `string` | sprite path 3 | Character sprite path |
| +180 |   60 | `string` | sprite path 4 | Character sprite path |

### Character Data (`character`)

112 bytes of character position, stats and runtime state:

|  Off | Size | Type | Field                        | Meaning                                                                                                                                    |
| ---: | ---: | ---- | ---------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------ |
|   +0 |    4 | u32  | `script_event_active`        | Whether a script or event is active                                                                                                        |
|   +4 |    4 | u32  | `armor_display_mode`         | Armor rendering mode by gender                                                                                                             |
|   +8 |    2 | i16  | `character_position_x`       | —                                                                                                                                          |
|  +10 |    2 | i16  | `character_position_y`       | —                                                                                                                                          |
|  +12 |    1 | u8   | `is_moving`                  | Whether the character is moving                                                                                                            |
|  +13 |    1 | u8   | `tile_value_under_player`    | Ground-tile ID under the player                                                                                                            |
|  +14 |    1 | u8   | `busy_event_flag`            | Non-combat interaction flag                                                                                                                |
|  +15 |    1 | u8   | `target_tile_value`          | Tile value of the tile the character is stepping onto during a move, used for collision checks. Cleared to 0 once the move completes.      |
|  +16 |    1 | u8   | `sub_action_state`           | Current movement sub-state: 0=idle, 1=start walk-to, 2=walking, 3=action.                                                                  |
|  +17 |    1 | u8   | `selected_spell_id`          | —                                                                                                                                          |
|  +18 |    2 | i16  | `attack_anim_frame`          | Current frame of the attack/cast animation, advanced while the attack or cast action is in progress and capped by the spell's frame count. |
|  +20 |    1 | u8   | `attack_action_state`        | Current attack/cast state: idle, attack started, or actively attacking/casting.                                                            |
|  +21 |    1 | u8   | `action_mode`                | Transient action or interaction-mode selector (`0`-`4`)                                                                                    |
|  +22 |    1 | u8   | `anim_frame_delay_counter`   | Counter that advances the animation's frame delay, resetting once it reaches the delay threshold.                                          |
|  +23 |    1 | u8   | `anim_frame_delay_threshold` | Number of frames to wait before the animation advances (default 50).                                                                       |
|  +24 |    1 | u8   | `movement_state`             | The character's movement mode: 0=idle, 1=running (shift held), 2=walking to destination, 3=special move.                                   |
|  +25 |    1 | u8   | `animation_frame`            | Current index into the character's animation frames, advanced and wrapped as the animation cycle progresses.                               |
|  +26 |    1 | u8   | `level_up_pending`           | Set right after a level-up and cleared once it is handled. Blocks combat actions while set.                                                |
|  +27 |    2 | i16  | `elapsed_frame_counter`      | Held-action frame counter                                                                                                                  |
|  +29 |    2 | i16  | `hit_buildup_counter`        | Counts rapid hits or clicks (up to 4), then counts down as a delay before the next action can be queued.                                   |
|  +31 |    2 | i16  | `selected_action_index`      | Index of the currently selected action - skill (<500), item (500–699), or spell (700+). Reset to 0 when deselected.                        |
|  +33 |    1 | u8   | `clickable_item_count`       | Count of clickable map entities                                                                                                            |
|  +34 |    1 | u8   | `active_status_effect`       | The status effect currently affecting the character (0=none, 1=poison, 2–8=others.).                                                       |
|  +35 |    1 | u8   | `pending_status_effect`      | A status effect queued to be applied next, promoted to the active status effect when it takes effect.                                      |
|  +36 |    2 | i16  | `poison_tick_interval`       | Number of frames between poison damage ticks (default 25).                                                                                 |
|  +38 |    2 | i16  | `poison_tick_counter`        | Frames accumulated toward the next poison damage tick                                                                                      |
|  +40 |    2 | u16  | `strength`                   | —                                                                                                                                          |
|  +42 |    2 | u16  | `agility`                    | —                                                                                                                                          |
|  +44 |    2 | u16  | `wisdom`                     | —                                                                                                                                          |
|  +46 |    2 | u16  | `constitution`               | —                                                                                                                                          |
|  +48 |    2 | i16  | `karma`                      | Karma stored as a signed word. Legacy JSON above 32767 is reinterpreted as a negative value on load.                                       |
|  +50 |    2 | u16  | `hp_current`                 | —                                                                                                                                          |
|  +52 |    2 | u16  | `hp_maximum`                 | —                                                                                                                                          |
|  +54 |    2 | u16  | `mp_current`                 | —                                                                                                                                          |
|  +56 |    2 | u16  | `mp_maximum`                 | —                                                                                                                                          |
|  +58 |    4 | u32  | `experience`                 | —                                                                                                                                          |
|  +62 |    1 | u8   | `level`                      | —                                                                                                                                          |
|  +63 |    1 | u8   | `unspent_stat_points`        | Unspent stat/skill points. +10 per level-up, -1 per stat allocation.                                                                       |
|  +64 |    4 | u32  | `gold`                       | —                                                                                                                                          |
|  +68 |    2 | u16  | `offense`                    | —                                                                                                                                          |
|  +70 |    2 | u16  | `defense`                    | —                                                                                                                                          |
|  +72 |    1 | u8   | `dodge_rate`                 | —                                                                                                                                          |
|  +73 |    1 | u8   | `hit_rate`                   | —                                                                                                                                          |
|  +74 |    2 | u16  | `magic_power`                | —                                                                                                                                          |
|  +76 |    1 | u8   | `attack_modifier`            | —                                                                                                                                          |
|  +77 |    1 | u8   | `swords_proficiency_seed`    | —                                                                                                                                          |
|  +78 |    1 | u8   | `axes_proficiency_seed`      | —                                                                                                                                          |
|  +79 |    1 | u8   | `bows_proficiency_seed`      | —                                                                                                                                          |
|  +80 |    1 | u8   | `polearms_proficiency_seed`  | —                                                                                                                                          |
|  +81 |    1 | u8   | `wizardry_proficiency_seed`  | —                                                                                                                                          |
|  +82 |    1 | u8   | `swords_level`               | —                                                                                                                                          |
|  +83 |    2 | u16  | `swords_experience`          | —                                                                                                                                          |
|  +85 |    1 | u8   | `axes_level`                 | —                                                                                                                                          |
|  +86 |    2 | u16  | `axes_experience`            | —                                                                                                                                          |
|  +88 |    1 | u8   | `archery_level`              | —                                                                                                                                          |
|  +89 |    2 | u16  | `archery_experience`         | —                                                                                                                                          |
|  +91 |    1 | u8   | `polearm_level`              | —                                                                                                                                          |
|  +92 |    2 | u16  | `polearm_experience`         | —                                                                                                                                          |
|  +94 |    1 | u8   | `magic_level`                | —                                                                                                                                          |
|  +95 |    2 | u16  | `magic_experience`           | —                                                                                                                                          |
|  +97 |    1 | u8   | `holy_magic_level`           | —                                                                                                                                          |
|  +98 |    2 | u16  | `holy_magic_experience`      | —                                                                                                                                          |
| +100 |    1 | u8   | `dark_magic_level`           | —                                                                                                                                          |
| +101 |    2 | u16  | `dark_magic_experience`      | —                                                                                                                                          |
| +103 |    2 | u16  | `cached_tile_value`          | Tile value cached by the pathfinder while planning a move.                                                                                 |
| +105 |    1 | u8   | `combat_action_state`        | Current combat action state: 0=idle, 1=attack initiated, 2=targeting.                                                                      |
| +106 |    2 | u16  | `reserved_05c`               | Reserved.                                                                                                                                  |
| +108 |    2 | u16  | `reserved_05d`               | Reserved.                                                                                                                                  |
| +110 |    1 | u8   | `ui_hover_active`            | Whether the cursor is over an inventory or equipment region. Blocks movement while a UI element is active.                                 |
| +111 |    1 | u8   | `status_effect_stack`        | Count of status-effect applications                                                                                                        |

`karma` is stored as a signed 16-bit word.

### Character State (`character_state`)

A variable-length block: a fixed prefix, the waypoint path, then a fixed suffix. `W` is the byte length of the waypoint path (`8 × waypoint_count`); the suffix offsets are relative to the start of the suffix, which sits at `22 + W`.

| Off | Size | Type  | Field                 | Meaning                                                  |
| --: | ---: | ----- | --------------------- | -------------------------------------------------------- |
|  +0 |    2 | `u16` | `event_items_serial`  | Next-slot serial for the Event item category             |
|  +2 |    2 | `u16` | `misc_items_serial`   | Next-slot serial for the Misc item category              |
|  +4 |    2 | `u16` | `edit_items_serial`   | Next-slot serial for the Edit item category              |
|  +6 |    2 | `u16` | `weapon_items_serial` | Next-slot serial for the Weapon item category            |
|  +8 |    2 | `u16` | `heal_items_serial`   | Next-slot serial for the Heal item category              |
| +10 |    4 | `u32` | `animation_mode`      | Animation category (`-1` when idle)                      |
| +14 |    4 | `u32` | `waypoint_index`      | Index of the current waypoint in the path being followed |
| +18 |    4 | `u32` | `waypoint_count`      | Number of waypoints in the path                          |
| +22 |    W | —     | `waypoint_data`       | `waypoint_count` × 8-byte `{u32 x, u32 y}` records       |

The suffix starts at `22 + W`:

| Off | Size | Type  | Field                           | Meaning                                                     |
| --: | ---: | ----- | ------------------------------- | ----------------------------------------------------------- |
|  +0 |    1 | `u8`  | `move_requested`                | Pending move latch                                          |
|  +1 |    4 | `u32` | `click_target_x`                | Destination tile X of the requested move                    |
|  +5 |    4 | `u32` | `click_target_y`                | Destination tile Y of the requested move                    |
|  +9 |    1 | `u8`  | `store_ui_input_gate`           | Input gate while movement is blocked                        |
| +10 |    1 | `u8`  | `spell_targeting_latch`         | Teleport mode selector                                      |
| +11 |    1 | `u8`  | `warp_armed`                    | Teleport-queued flag                                        |
| +12 |    1 | `u8`  | `warp_execute`                  | Teleport-execute flag                                       |
| +13 |    2 | `u16` | `status_form_sprite_id`         | Model animation-table index for this character              |
| +15 |    4 | `u32` | `teleport_target_x`             | Teleport target tile X                                      |
| +19 |    4 | `u32` | `teleport_target_y`             | Teleport target tile Y                                      |
| +23 |    4 | `u32` | `destination_map_id`            | Teleport target map value                                   |
| +27 |    1 | `u8`  | `scripted_move_halt_at_arrival` | Halt-at-arrival flag                                        |
| +28 |    1 | `u8`  | `scripted_move_mode`            | Movement sub-state: 0=idle, 1=started, 2=walking, 3=arrived |
| +29 |    1 | `u8`  | `title_tier`                    | Character class: 1=Paladin, 2=Hero                          |
| +30 |    1 | `u8`  | `self_target_latch`             | Position-change latch                                       |
| +31 |    4 | `u32` | `inventory_instance_id_next`    | Monotonic counter of spawned world objects                  |
| +35 |    1 | `u8`  | `ceremony_lock`                 | Current interaction state                                   |
| +36 |    1 | `u8`  | `freeze_latch`                  | Paired interaction state                                    |
| +37 |    1 | `u8`  | `title_attack_bonus`            | Offense bonus applied to the Warrior class                  |
| +38 |    1 | `u8`  | `title_defense_bonus`           | Defense bonus applied to the Knight class                   |
| +39 |    1 | `u8`  | `title_accuracy_bonus`          | Dodge-rate bonus applied to the Archer class                |
| +40 |    1 | `u8`  | `title_dodge_bonus`             | Hit-rate bonus applied to the Archer class                  |
| +41 |    1 | `u8`  | `title_magic_bonus`             | Magic-power bonus applied to the Mage class                 |
| +42 |    4 | `u32` | `entity_action_state`           | Index of the current action                                 |
| +46 |    4 | `u32` | `pathfinding_scratch_a`         | Transient pathfinding scratch value                         |
| +50 |    4 | `u32` | `pathfinding_scratch_b`         | Transient pathfinding scratch value                         |
| +54 |    4 | `u32` | `reserved_500`                  | Reserved                                                    |
| +58 |    4 | `u32` | `animation_step_index`          | Current step of the action in progress                      |
| +62 |    4 | `u32` | `animation_step_limit`          | Total steps of the action in progress                       |
| +66 |    4 | `u32` | `screen_anchor_x`               | Character map position (tile X)                             |
| +70 |    4 | `u32` | `screen_anchor_y`               | Character map position (tile Y)                             |

The suffix is 74 bytes, so the whole block is `96 + 8 × waypoint_count` bytes: five serials, three control words, the waypoint array and 31 suffix fields.

### Character Identity (`character_identity`)

35 bytes:

| Off | Size | Type   | Field                     | Meaning                                                   |
| --: | ---: | ------ | ------------------------- | --------------------------------------------------------- |
|  +0 |   11 | string | `player_name`             | Player name (11 bytes, null-terminated string).           |
| +11 |    2 | u16    | `base_class_id`           | Player class ID.                                          |
| +13 |   20 | string | `rank_title`              | Player class name (20-byte WINDOWS-1250 null-terminated). |
| +33 |    2 | u16    | `selected_spell_ui_index` | UI index of the selected spell                            |

This block holds only these 35 bytes. The runtime fields — inventory serial counters, waypoint data, movement state and pathfinding scratch — belong to the `character_state` block that precedes it.

### Inventory Data (`inventory`)

Each of the five categories is prefixed with a `u16` count. The records hold a copy of the database definition followed by save-runtime fields.

| Category     | Record Size | Record type           |
| ------------ | ----------- | --------------------- |
| Event items  | 244 bytes   | `InventoryEventItem`  |
| Misc items   | 264 bytes   | `InventoryMiscItem`   |
| Edit items   | 272 bytes   | `InventoryEditItem`   |
| Weapon items | 292 bytes   | `InventoryWeaponItem` |
| Heal items   | 256 bytes   | `InventoryHealItem`   |

The runtime category uses zero-based values: `0` for weapon, `1` for heal, `2` for edit, `3` for misc and `4` for event. Other map and object files use one-based item types. The global inventory-instance ID links a weapon to equipped slots, and links weapon and miscellaneous items to inventory placement cells. Heal runtime scratch bytes are usually zero; some saved games store other values.

#### InventoryEventItem (244 bytes)

|  Off | Size | Type   | Field                    | Meaning                                                                             |
| ---: | ---: | ------ | ------------------------ | ----------------------------------------------------------------------------------- |
|   +0 |   30 | string | `name`                   | Item name                                                                           |
|  +30 |  202 | string | `description`            | Item description                                                                    |
| +232 |    4 | u32    | `base_price`             | Shop value                                                                          |
| +236 |    4 | u32    | `event_item_id`          | —                                                                                   |
| +240 |    2 | u16    | `item_category`          | Zero-based inventory category: `0`=weapon, `1`=heal, `2`=edit, `3`=misc, `4`=event. |
| +242 |    2 | u16    | `inventory_record_index` | Zero-based index of this record in the save's event-item array.                     |

#### InventoryMiscItem (264 bytes)

|  Off | Size | Type   | Field                    | Meaning                                                                                            |
| ---: | ---: | ------ | ------------------------ | -------------------------------------------------------------------------------------------------- |
|   +0 |   30 | string | `name`                   | Item name                                                                                          |
|  +30 |  202 | string | `description`            | Item description                                                                                   |
| +232 |    4 | u32    | `base_price`             | Shop value                                                                                         |
| +236 |    4 | i32    | `rune_mark_x`            | X coordinate of a Rune Stone mark. Zero when no mark is stored.                                    |
| +240 |    4 | i32    | `rune_mark_y`            | Y coordinate of a Rune Stone mark. Zero when no mark is stored.                                    |
| +244 |    4 | u32    | `rune_mark_map_id`       | Map ID of a Rune Stone mark. Zero when no mark is stored.                                          |
| +248 |    4 | u32    | `unassigned_word`        | Fourth tail word of the miscellaneous-item definition (offset `0xf8` in the def). Zero by default. |
| +252 |    4 | u32    | `misc_item_id`           | Zero-based index of the corresponding miscellaneous-item definition.                               |
| +256 |    2 | u16    | `item_category`          | Zero-based inventory category: `0`=weapon, `1`=heal, `2`=edit, `3`=misc, `4`=event.                |
| +258 |    2 | u16    | `inventory_record_index` | Zero-based index of this record in the save's miscellaneous-item array.                            |
| +260 |    4 | u32    | `inventory_instance_id`  | Per-save item identity referenced by inventory placement cells.                                    |

#### InventoryEditItem (272 bytes)

|  Off | Size | Type   | Field                    | Meaning                                                                             |
| ---: | ---: | ------ | ------------------------ | ----------------------------------------------------------------------------------- |
|   +0 |   30 | string | `name`                   | Item name                                                                           |
|  +30 |  202 | string | `description`            | Item description                                                                    |
| +232 |    4 | u32    | `base_price`             | Shop value                                                                          |
| +236 |    4 | u32    | `edit_item_id`           | Runtime index of the corresponding EditItem database definition.                    |
| +240 |    2 | i16    | `health_points`          | —                                                                                   |
| +242 |    2 | i16    | `mana_points`            | —                                                                                   |
| +244 |    2 | i16    | `strength`               | —                                                                                   |
| +246 |    2 | i16    | `agility`                | —                                                                                   |
| +248 |    2 | i16    | `wisdom`                 | —                                                                                   |
| +250 |    2 | i16    | `constitution`           | —                                                                                   |
| +252 |    2 | i16    | `to_dodge`               | —                                                                                   |
| +254 |    2 | i16    | `to_hit`                 | —                                                                                   |
| +256 |    2 | i16    | `offense`                | —                                                                                   |
| +258 |    2 | i16    | `defense`                | —                                                                                   |
| +260 |    2 | i16    | `magical_power`          | —                                                                                   |
| +262 |    2 | i16    | `modification_cost`      | —                                                                                   |
| +264 |    1 | u8     | `reserved_0x108`         | Padding byte at offset `0x108` of the edit-item definition; zero by default.        |
| +265 |    1 | u8     | `modifies_item`          | —                                                                                   |
| +266 |    2 | i16    | `additional_effect`      | —                                                                                   |
| +268 |    2 | u16    | `item_category`          | Zero-based inventory category: `0`=weapon, `1`=heal, `2`=edit, `3`=misc, `4`=event. |
| +270 |    2 | u16    | `inventory_record_index` | Zero-based index of this record in the save's edit-item array.                      |

#### InventoryWeaponItem (292 bytes)

|  Off | Size | Type   | Field                   | Meaning                                                                             |
| ---: | ---: | ------ | ----------------------- | ----------------------------------------------------------------------------------- |
|   +0 |   30 | string | `name`                  | Item name                                                                           |
|  +30 |  202 | string | `description`           | Item description                                                                    |
| +232 |    4 | u32    | `base_price`            | Shop value                                                                          |
| +236 |    4 | u32    | `weapon_item_id`        | Slot word; zero in the file, not a stable ID                                        |
| +240 |    2 | i16    | `health_points`         | HP bonus                                                                            |
| +242 |    2 | i16    | `mana_points`           | MP bonus                                                                            |
| +244 |    2 | i16    | `strength`              | Strength bonus                                                                      |
| +246 |    2 | i16    | `agility`               | Agility bonus                                                                       |
| +248 |    2 | i16    | `wisdom`                | Wisdom/magic bonus                                                                  |
| +250 |    2 | i16    | `constitution`          | Constitution bonus                                                                  |
| +252 |    2 | i16    | `to_dodge`              | Evasion bonus                                                                       |
| +254 |    2 | i16    | `to_hit`                | Accuracy bonus                                                                      |
| +256 |    2 | i16    | `attack`                | Attack bonus                                                                        |
| +258 |    2 | i16    | `defense`               | Defence bonus                                                                       |
| +260 |    2 | i16    | `magical_strength`      | Magic-power bonus                                                                   |
| +262 |    2 | i16    | `modification_budget`   | Remaining modification budget. An edit item charge is subtracted from it            |
| +264 |    4 | i32    | `weapon_proc`           | Proc carried by the weapon; the proc ID is the low byte                             |
| +268 |    4 | i32    | `req_strength`          | Strength requirement.                                                               |
| +272 |    4 | i32    | `req_agility`           | Agility requirement.                                                                |
| +276 |    4 | i32    | `req_wisdom`            | Wisdom requirement.                                                                 |
| +280 |    4 | i32    | `req_constitution`      | Constitution requirement.                                                           |
| +284 |    4 | u32    | `item_category`         | Zero-based inventory category: `0`=weapon, `1`=heal, `2`=edit, `3`=misc, `4`=event. |
| +288 |    4 | u32    | `inventory_instance_id` | Per-save item identity referenced by equipped slots and inventory placement cells.  |

#### InventoryHealItem (256 bytes)

|  Off | Size | Type    | Field                    | Meaning                                                                             |
| ---: | ---: | ------- | ------------------------ | ----------------------------------------------------------------------------------- |
|   +0 |   30 | string  | `name`                   | Item name                                                                           |
|  +30 |  202 | string  | `description`            | Item description                                                                    |
| +232 |    4 | u32     | `base_price`             | Shop value                                                                          |
| +236 |    4 | u32     | `heal_item_id`           | —                                                                                   |
| +240 |    2 | i16     | `health_points`          | —                                                                                   |
| +242 |    2 | i16     | `mana_points`            | —                                                                                   |
| +244 |    1 | u8      | `restore_full_health`    | —                                                                                   |
| +245 |    1 | u8      | `restore_full_mana`      | —                                                                                   |
| +246 |    1 | u8      | `poison_heal`            | —                                                                                   |
| +247 |    1 | u8      | `cures_paralysis`        | —                                                                                   |
| +248 |    1 | u8      | `polimorph_heal`         | —                                                                                   |
| +249 |    1 | u8      | `reserved_0xf9`          | Padding byte at offset `0xf9` of the heal-item definition; zero by default.         |
| +250 |    2 | u16     | `item_category`          | Zero-based inventory category: `0`=weapon, `1`=heal, `2`=edit, `3`=misc, `4`=event. |
| +252 |    2 | u16     | `inventory_record_index` | Zero-based index of this record in the save's heal-item array.                      |
| +254 |    2 | [u8; 2] | `reserved_runtime_bytes` | Scratch bytes at the end of the record; normally zero, preserved verbatim.          |

### Inventory Slots (`inventory_slots`)

3,984 bytes:

|  Off | Size | Type | Field                 | Meaning                                                                                        |
| ---: | ---: | ---- | --------------------- | ---------------------------------------------------------------------------------------------- |
|   +0 |  108 | —    | `equipped_equipment`  | 12 `EquipmentSlot` records of 9 bytes                                                          |
| +108 |   96 | —    | `belt_potions`        | 6 `BeltPotionSlot` records of 16 bytes                                                         |
| +204 | 3780 | —    | `inventory_placement` | 189 `InventoryPlacementEntry` records of 20 bytes: 3 pages × 7 columns × 9 cells, column-major |

#### EquipmentSlot (9 bytes)

| Off | Size | Type | Field                          | Meaning                                                                             |
| --: | ---: | ---- | ------------------------------ | ----------------------------------------------------------------------------------- |
|  +0 |    1 | u8   | `panel_slot_marker`            | Equipment-panel slot marker; `0xff` is empty.                                       |
|  +1 |    4 | i32  | `weapon_catalog_index`         | Zero-based index in the weapon-item catalog; `100` is empty.                        |
|  +5 |    4 | i32  | `weapon_inventory_instance_id` | `InventoryWeaponItem::inventory_instance_id` of the equipped weapon; zero is empty. |

#### BeltPotionSlot (16 bytes)

| Off | Size | Type | Field                | Meaning                                                         |
| --: | ---: | ---- | -------------------- | --------------------------------------------------------------- |
|  +0 |    4 | i32  | `item_category`      | Item category; the belt uses category `1` for an occupied item. |
|  +4 |    4 | i32  | `item_catalog_index` | Zero-based index in that category's catalog; `100` is empty.    |
|  +8 |    4 | i32  | `icon_x`             | Horizontal pixel coordinate at which the belt icon is drawn.    |
| +12 |    4 | i32  | `icon_y`             | Vertical pixel coordinate at which the belt icon is drawn.      |

#### InventoryPlacementEntry (20 bytes)

| Off | Size | Type | Field                 | Meaning                                                                                      |
| --: | ---: | ---- | --------------------- | -------------------------------------------------------------------------------------------- |
|  +0 |    4 | i32  | `item_category`       | Zero-based item category; `10` marks an empty cell                                           |
|  +4 |    4 | i32  | `item_catalog_index`  | Zero-based index of the item's definition within `item_category`; `100` marks an empty cell. |
|  +8 |    4 | i32  | `icon_x`              | Horizontal pixel coordinate at which the inventory icon is drawn.                            |
| +12 |    4 | i32  | `icon_y`              | Vertical pixel coordinate at which the inventory icon is drawn.                              |
| +16 |    4 | i32  | `item_instance_index` | Category-local index of the instantiated inventory item represented by this placement.       |

### Learned Spells (`learned_spells`)

| Off | Size | Type       | Field    | Meaning                                                            |
| --: | ---: | ---------- | -------- | ------------------------------------------------------------------ |
|  +0 |   41 | `[u8; 41]` | `spells` | One learned flag per spell slot (`0` = not learned, `1` = learned) |

The slot index is the spell id minus one.

### Party Members (`party_members`)

A `u32` count precedes the records. Each record is 321 bytes, plus an optional 52-byte combat snapshot. `S` marks the optional tail.

|  Off | Size | Type     | Field             | Meaning                                                         |
| ---: | ---: | -------- | ----------------- | --------------------------------------------------------------- |
|   +0 |   21 | `string` | `name`            | Party character display name (WINDOWS-1250, null-terminated)    |
|  +21 |  300 | —        | `record`          | `PartyMemberBinaryRecord`: stats, AI, movement and combat state |
| +321 |    S | —        | `combat_snapshot` | Optional 48-byte snapshot stream plus a 4-byte terminator       |

The last word of the 300-byte record (`combat_snapshot_presence`) gates the optional tail: a non-zero first byte means the 52 bytes follow.

#### PartyMemberBinaryRecord (300 bytes)

|  Off | Size | Type    | Field                                      | Meaning                                                                                                                                       |
| ---: | ---: | ------- | ------------------------------------------ | --------------------------------------------------------------------------------------------------------------------------------------------- |
|   +0 |    2 | u16     | `maximum_health_points`                    | Maximum health points from the party-level progression record.                                                                                |
|   +2 |    2 | u16     | `maximum_mana_points`                      | Maximum mana points from the party-level progression record.                                                                                  |
|   +4 |    2 | Vec<u8> | `maximum_mana_points_overlap`              | Duplicate maximum-mana bytes from the next overlapping four-byte snapshot.                                                                    |
|   +6 |    1 | u8      | `class_id`                                 | Party character class ID from `PrtIni.db`.                                                                                                    |
|   +7 |    1 | u8      | `level`                                    | Current progression level.                                                                                                                    |
|   +8 |    2 | Vec<u8> | `class_and_level_overlap`                  | Duplicate class and level bytes from an overlapping runtime snapshot.                                                                         |
|  +10 |    1 | u8      | `class_behaviour`                          | Class-specific runtime behaviour selected during companion creation.                                                                          |
|  +11 |    1 | u8      | `ai_target_search_range`                   | Combat target-search range                                                                                                                    |
|  +12 |   12 | Vec<u8> | `class_ai_snapshot_overlaps`               | Overlapping tails of the level, class-behaviour, and AI-range snapshots.                                                                      |
|  +24 |    4 | u32     | `ai_runtime_state`                         | AI action-state value                                                                                                                         |
|  +28 |    4 | u32     | `strength`                                 | Strength from `PrtLevel.db` for this character and level.                                                                                     |
|  +32 |    4 | u32     | `constitution`                             | Constitution from `PrtLevel.db` for this character and level.                                                                                 |
|  +36 |    4 | u32     | `wisdom`                                   | Wisdom from `PrtLevel.db` for this character and level.                                                                                       |
|  +40 |    1 | u8      | `agility`                                  | Agility from `PrtLevel.db` for this character and level.                                                                                      |
|  +41 |    1 | u8      | `attack`                                   | Attack stat from `PrtLevel.db` for this character and level.                                                                                  |
|  +42 |    6 | Vec<u8> | `agility_attack_snapshot_tails`            | Overlapping tails of the agility and attack snapshots.                                                                                        |
|  +48 |    1 | u8      | `magic_spell_id_1`                         | First magic spell unlocked at the member's current level. A value of `0xff` means that the slot is empty.                                     |
|  +49 |    1 | u8      | `magic_spell_id_2`                         | Second magic spell unlocked at the member's current level. A value of `0xff` means that the slot is empty.                                    |
|  +50 |    1 | u8      | `magic_spell_id_3`                         | Third magic spell unlocked at the member's current level. A value of `0xff` means that the slot is empty.                                     |
|  +51 |    9 | Vec<u8> | `magic_spell_snapshot_tails`               | Overlapping tails of the three one-byte spell-ID snapshots.                                                                                   |
|  +60 |    1 | u8      | `party_character_index`                    | Zero-based index of this companion in the party-character table                                                                               |
|  +61 |    3 | Vec<u8> | `party_character_index_snapshot_tail`      | Remaining bytes of the four-byte party-character-index snapshot.                                                                              |
|  +64 |    4 | u32     | `party_class_variant`                      | Visual/class variant selected for this companion from the party-character table.                                                              |
|  +68 |    4 | u32     | `weapon_skill_level`                       | Weapon-skill level from `PrtLevel.db` for this character and level.                                                                           |
|  +72 |    4 | u32     | `experience_points`                        | Experience points accumulated by this party member.                                                                                           |
|  +76 |    4 | u32     | `party_slot_index`                         | Position of this companion in the active two-member party UI.                                                                                 |
|  +80 |    2 | u16     | `current_health_points`                    | Health points remaining at the time the save was written.                                                                                     |
|  +82 |    2 | Vec<u8> | `current_health_snapshot_tail`             | Remaining bytes of the four-byte current-health snapshot.                                                                                     |
|  +84 |    2 | u16     | `current_mana_points`                      | Mana points remaining at the time the save was written.                                                                                       |
|  +86 |    2 | Vec<u8> | `current_mana_snapshot_tail`               | Remaining bytes of the four-byte current-mana snapshot.                                                                                       |
|  +88 |    1 | i8      | `sprite_offset_x`                          | Horizontal screen-pixel offset used while drawing the companion sprite.                                                                       |
|  +89 |    3 | Vec<u8> | `sprite_offset_x_snapshot_tail`            | Remaining bytes of the four-byte horizontal-offset snapshot.                                                                                  |
|  +92 |    1 | i8      | `sprite_offset_y`                          | Vertical screen-pixel offset used while drawing the companion sprite.                                                                         |
|  +93 |    3 | Vec<u8> | `sprite_offset_y_snapshot_tail`            | Remaining bytes of the four-byte vertical-offset snapshot.                                                                                    |
|  +96 |    1 | u8      | `animation_frame_index`                    | Current frame within the companion's active animation.                                                                                        |
|  +97 |    3 | Vec<u8> | `animation_frame_snapshot_tail`            | Remaining bytes of the four-byte animation-frame snapshot.                                                                                    |
| +100 |    1 | u8      | `map_occupancy_id`                         | Map occupancy ID written into tiles and supplied to pathfinding for this companion.                                                           |
| +101 |    3 | Vec<u8> | `map_occupancy_id_snapshot_tail`           | Remaining bytes of the four-byte occupancy-ID snapshot.                                                                                       |
| +104 |    1 | i8      | `facing_direction`                         | Current facing direction; `-1` means that no directional animation is active.                                                                 |
| +105 |    3 | Vec<u8> | `facing_direction_snapshot_tail`           | Remaining bytes of the four-byte facing-direction snapshot.                                                                                   |
| +108 |    4 | u32     | `movement_transition_state`                | Movement-transition state word                                                                                                                |
| +112 |    4 | u32     | `movement_transition_substate`             | Movement-transition substate word                                                                                                             |
| +116 |    2 | i16     | `selected_map_object_id`                   | ID of the map object currently selected as this companion's movement or action target. A negative value means that no map object is selected. |
| +118 |    2 | Vec<u8> | `selected_map_object_snapshot_tail`        | Remaining bytes of the four-byte selected-map-object snapshot.                                                                                |
| +120 |    4 | u32     | `movement_animation_phase`                 | Phase value for the active movement animation.                                                                                                |
| +124 |    4 | u32     | `animation_tick_count`                     | Number of animation frames processed in the current action.                                                                                   |
| +128 |    4 | u32     | `movement_sprite_direction`                | Direction index of the sprite's current movement state.                                                                                       |
| +132 |    4 | i32     | `follow_target_x`                          | Map-cell X coordinate the companion is currently following.                                                                                   |
| +136 |    4 | i32     | `follow_target_y`                          | Map-cell Y coordinate the companion is currently following.                                                                                   |
| +140 |    1 | u8      | `hit_animation_pending`                    | Whether the companion's one-frame hit reaction still needs to be drawn.                                                                       |
| +141 |    3 | Vec<u8> | `hit_animation_snapshot_tail`              | Remaining bytes of the four-byte hit-animation snapshot.                                                                                      |
| +144 |    4 | u32     | `combat_action_delay_animation_frame`      | Current visual frame while the combat action waits for execution.                                                                             |
| +148 |    1 | u8      | `combat_action_delay_active`               | Whether the selected combat action is waiting for its execution delay (boolean).                                                              |
| +149 |    3 | Vec<u8> | `combat_action_delay_active_snapshot_tail` | Remaining bytes of the four-byte combat-delay-active snapshot.                                                                                |
| +152 |    4 | u32     | `combat_action_delay_ticks_remaining`      | Ticks remaining before the delayed combat action is executed.                                                                                 |
| +156 |    1 | u8      | `combat_action_ready`                      | Whether a delayed combat action has become ready for execution (boolean).                                                                     |
| +157 |    3 | Vec<u8> | `combat_action_ready_snapshot_tail`        | Remaining bytes of the four-byte combat-ready snapshot.                                                                                       |
| +160 |    4 | u32     | `combat_action_resolution_animation_frame` | Current visual frame while the ready combat action is resolved.                                                                               |
| +164 |    4 | i32     | `selected_combat_action_id`                | Selected combat action or spell. Negative values are runtime sentinels.                                                                       |
| +168 |    1 | u8      | `combat_action_completion_latched`         | Whether the combat action's completion frame has been reached (boolean).                                                                      |
| +169 |    3 | Vec<u8> | `combat_action_completion_snapshot_tail`   | Remaining bytes of the four-byte completion-latch snapshot.                                                                                   |
| +172 |    4 | i32     | `status_effect_auxiliary_value`            | Auxiliary value for a timed status effect; `-1` means inactive.                                                                               |
| +176 |    4 | u32     | `automatic_health_restorations_remaining`  | Remaining automatic full-health restorations available to this companion.                                                                     |
| +180 |    4 | u32     | `automatic_mana_restorations_remaining`    | Remaining automatic full-mana restorations available to this companion.                                                                       |
| +184 |    4 | u32     | `active_status_effect_id`                  | Active status-effect kind (`0` = none, `1` = poison)                                                                                          |
| +188 |    4 | u32     | `status_effect_ticks_remaining`            | Ticks remaining before the active status effect is processed or expires.                                                                      |
| +192 |    4 | u32     | `poison_damage_tick_countdown`             | Countdown to the next poison-damage tick while poisoned.                                                                                      |
| +196 |    4 | u32     | `blocked_path_reposition_attempts`         | Number of attempts made to find a nearby walkable cell when the path is blocked.                                                              |
| +200 |    4 | i32     | `blocked_path_target_x`                    | X coordinate of the blocked-path recovery target                                                                                              |
| +204 |    4 | i32     | `blocked_path_target_y`                    | Y coordinate of the blocked-path recovery target                                                                                              |
| +208 |    1 | u8      | `blocked_path_recovery_active`             | Whether the companion is actively recovering from a blocked path (boolean).                                                                   |
| +209 |    1 | u8      | `rejoin_leader_requested`                  | Whether the companion has been instructed to rejoin the party leader (boolean).                                                               |
| +210 |    3 | Vec<u8> | `rejoin_leader_requested_overlap`          | Preserved bytes from an overlapping runtime-field snapshot.                                                                                   |
| +213 |    1 | u8      | `rejoin_leader_in_progress`                | Whether the companion is currently moving to rejoin the party leader (boolean).                                                               |
| +214 |    1 | u8      | `level_up_pending`                         | Whether this companion has earned a level and awaits the level-up sequence (boolean).                                                         |
| +215 |    5 | Vec<u8> | `rejoin_level_up_snapshot_overlaps`        | Overlapping tails of the rejoin and pending-level-up snapshots.                                                                               |
| +220 |    1 | u8      | `level_up_animation_active`                | Whether the level-up animation is currently active (boolean).                                                                                 |
| +221 |    3 | Vec<u8> | `level_up_animation_active_snapshot_tail`  | Remaining bytes of the four-byte level-up-animation-active snapshot.                                                                          |
| +224 |    1 | u8      | `level_up_runtime_state`                   | Preserved runtime byte following the level-up state.                                                                                          |
| +225 |    3 | Vec<u8> | `level_up_runtime_state_snapshot_tail`     | Remaining bytes of the four-byte level-up runtime-state snapshot.                                                                             |
| +228 |    4 | u32     | `level_up_animation_frame`                 | Current frame of the level-up animation.                                                                                                      |
| +232 |    4 | u32     | `level_up_animation_variant`               | Variant of the level-up animation selected for this companion's class.                                                                        |
| +236 |    4 | u32     | `last_render_buffer_address`               | Last render-buffer address word; not stable between saves                                                                                     |
| +240 |    4 | i32     | `last_render_parameter`                    | Last render parameter word; not stable between saves                                                                                          |
| +244 |    4 | u32     | `path_node_index`                          | Index of the next node in the active movement path.                                                                                           |
| +248 |    2 | u16     | `map_x`                                    | Current map-cell X coordinate.                                                                                                                |
| +250 |    2 | u16     | `map_y`                                    | Current map-cell Y coordinate.                                                                                                                |
| +252 |    4 | Vec<u8> | `current_position_snapshot_overlap`        | Duplicate map-Y and following coordinate bytes from an overlapping snapshot.                                                                  |
| +256 |    2 | u16     | `previous_map_x`                           | Previous map-cell X coordinate                                                                                                                |
| +258 |    2 | u16     | `previous_map_y`                           | Previous map-cell Y coordinate                                                                                                                |
| +260 |    4 | Vec<u8> | `previous_position_snapshot_overlap`       | Duplicate previous-map-Y and following coordinate bytes from an overlapping snapshot.                                                         |
| +264 |    1 | u8      | `sprite_horizontal_flip`                   | Whether the companion sprite is rendered horizontally flipped (boolean).                                                                      |
| +265 |    3 | Vec<u8> | `sprite_horizontal_flip_snapshot_tail`     | Remaining bytes of the four-byte horizontal-flip snapshot.                                                                                    |
| +268 |    4 | u32     | `movement_state`                           | Runtime movement state for the companion.                                                                                                     |
| +272 |    4 | u32     | `path_node_count`                          | Number of nodes in the active movement path.                                                                                                  |
| +276 |    4 | u32     | `tactical_action_chance`                   | Percentage threshold used after level ten to trigger a tactical action.                                                                       |
| +280 |    2 | u16     | `active_path_node_1_x`                     | X coordinate of the first node in the saved active-path buffer.                                                                               |
| +282 |    2 | u16     | `active_path_node_1_y`                     | Y coordinate of the first node in the saved active-path buffer.                                                                               |
| +284 |    2 | u16     | `active_path_node_2_x`                     | X coordinate of the second node in the saved active-path buffer.                                                                              |
| +286 |    2 | u16     | `active_path_node_2_y`                     | Y coordinate of the second node in the saved active-path buffer.                                                                              |
| +288 |    4 | u32     | `base_actor_state`                         | Base actor lifecycle state saved alongside the active-path buffer.                                                                            |
| +292 |    2 | u16     | `base_actor_current_health_points`         | Current health in the inherited base-actor state.                                                                                             |
| +294 |    2 | u16     | `base_actor_maximum_health_points`         | Maximum health in the inherited base-actor state.                                                                                             |
| +296 |    4 | u32     | `combat_snapshot_presence`                 | Presence word for the optional 52-byte combat snapshot: a zero first byte means no snapshot follows                                           |

The payload holds overlapping four-byte runtime snapshots. Adjacent snapshots often start one or two bytes apart. The stream repeats parts of health, mana, class, level, spell IDs, animation flags, coordinates and other fields. The primary values appear as fields; each repeated tail or overlap is kept in a `*_snapshot_tail` or `*_snapshot_overlap` field.

#### PartyMemberCombatSnapshot (48 bytes + 4-byte terminator)

The snapshot is a 48-byte stream of four-byte windows. The fields below sit at fixed strides; the bytes between them belong to the preserved stream (`serialized_snapshot`) and are stored verbatim. The terminator word follows the stream.

| Off | Size | Type  | Field                    | Meaning                                           |
| --: | ---: | ----- | ------------------------ | ------------------------------------------------- |
|  +0 |    2 | `u16` | `current_health_points`  | Current health points in the active combat object |
|  +4 |    2 | `u16` | `maximum_health_points`  | Maximum health points in the active combat object |
|  +8 |    1 | `u8`  | `agility`                | Agility copied into the active combat object      |
| +12 |    1 | `u8`  | `attack`                 | Attack stat copied into the active combat object  |
| +16 |    2 | `u16` | `strength`               | Strength copied into the active combat object     |
| +20 |    2 | `u16` | `constitution`           | Constitution copied into the active combat object |
| +24 |    2 | `u16` | `wisdom`                 | Wisdom copied into the active combat object       |
| +28 |    1 | `u8`  | `class_behaviour`        | Class-specific combat AI behaviour                |
| +32 |    1 | `u8`  | `ai_target_search_range` | Combat AI target-search range                     |
| +36 |    1 | `u8`  | `magic_spell_id_1`       | First combat spell ID                             |
| +40 |    1 | `u8`  | `magic_spell_id_2`       | Second combat spell ID                            |
| +44 |    1 | `u8`  | `magic_spell_id_3`       | Third combat spell ID                             |
| +48 |    4 | `u32` | `terminator`             | Terminator word written after the 48-byte stream  |

### Events (`events`)

Events are records loaded from the `Event.ini`.

2,251 fixed-size records of 284 bytes each:

|  Off | Size | Type   | Field               | Meaning                                                                        |
| ---: | ---: | ------ | ------------------- | ------------------------------------------------------------------------------ |
|   +0 |    4 | u32    | `event_id`          | Event identifier and index in the fixed event table.                           |
|   +4 |    4 | u32    | `required_event_id` | Event whose triggered state controls this event for types `3`-`8`.             |
|   +8 |    4 | u32    | `event_type`        | Dispatch rule `0`-`8`; the nine values are listed below                        |
|  +12 |  260 | string | `script_filename`   | Event script filename, or an empty string when no script is assigned.          |
| +272 |    4 | u32    | `quest_threshold`   | Maximum trigger count for event types `1`, `4` and `7`                         |
| +276 |    4 | u32    | `quest_progress`    | Number of times this event has started dispatching.                            |
| +280 |    4 | u32    | `quest_satisfied`   | Whether this event has started dispatching (`0`=not triggered, `1`=triggered). |

Dispatch rule:

- `0`=once unconditionally,
- `1`=limited unconditionally,
- `2`=always unconditionally,
- `3`=once while required event is untriggered,
- `4`=limited while required event is untriggered,
- `5`=always while required event is untriggered,
- `6`=once after required event triggers,
- `7`=limited after required event triggers,
- `8`=always after required event triggers

### Post-Events Data (`post_events`)

Character movement-event log between the events and journal sections. `W` and `G` are the walk-milestone and walk-completion payload lengths (`24 × count` each).

|     Off | Size | Type          | Field                                  | Meaning                                                                                       |
| ------: | ---: | ------------- | -------------------------------------- | --------------------------------------------------------------------------------------------- |
|      +0 |    4 | `u32`         | `shake_active`                         | Screen-shake active flag (zero by default)                                                    |
|      +4 |    4 | `u32`         | `shake_frames_remaining`               | Screen-shake frames remaining (zero by default)                                               |
|      +8 |    4 | `u32`         | walk milestone count                   | Number of `WalkMilestoneRecord` entries                                                       |
|     +12 |    W | —             | `walk_milestones`                      | Footprint decal track entries                                                                 |
|   +12+W |    4 | `u32`         | walk completion count                  | Number of `WalkCompletionRecord` entries                                                      |
|   +16+W |    G | —             | `walk_completions`                     | Gore decal track entries                                                                      |
| +16+W+G |   32 | `[u32; 8]`    | `recruitable_companion_world_presence` | World-presence state per recruitable companion (`0`=removed from map, `1`=available in world) |
| +48+W+G |   24 | `[u8; 3] × 8` | `dismissed_companion_progression`      | Retained progression for companions that previously left the party                            |

Milestone records are footprint decal track entries; completion records are gore decal track entries.

#### WalkMilestoneRecord (24 bytes)

| Off | Size | Type | Field             | Meaning                                                                                                                                     |
| --: | ---: | ---- | ----------------- | ------------------------------------------------------------------------------------------------------------------------------------------- |
|  +0 |    4 | u32  | `decal_ttl`       | Decal lifetime (ttl) bucket: `400` by default, `10`/`100`/`200`/`300` freshness buckets (`100` for a fresh decal). Doubles as the draw ttl. |
|  +4 |    4 | u32  | `footprint_group` | Footprint group `0`-`4` indexing the authored groups in `footprint.spr`; not a compass direction.                                           |
|  +8 |    4 | u32  | `mirror_byte`     | Entity mirror flag.                                                                                                                         |
| +12 |    4 | u32  | `decal_slot`      | Decal slot or variant                                                                                                                       |
| +16 |    4 | u32  | `x`               | X coordinate.                                                                                                                               |
| +20 |    4 | u32  | `y`               | Y coordinate.                                                                                                                               |

#### WalkCompletionRecord (24 bytes)

| Off | Size | Type | Field             | Meaning                                                                             |
| --: | ---: | ---- | ----------------- | ----------------------------------------------------------------------------------- |
|  +0 |    4 | u32  | `task_tag`        | Task-queue tag: `2000` for a completed walk cycle; doubles as the gore overlay ttl. |
|  +4 |    4 | u32  | `direction`       | Normalized walk direction (0-3; walk directions 4-7 map to 0-3).                    |
|  +8 |    4 | u32  | `diagonal`        | Diagonal flag: `1` when the walk direction is diagonal.                             |
| +12 |    4 | u32  | `character_index` | Character index.                                                                    |
| +16 |    4 | u32  | `x`               | X coordinate.                                                                       |
| +20 |    4 | u32  | `y`               | Y coordinate.                                                                       |

#### DismissedCompanionProgression (3 bytes)

| Off | Size | Type | Field             | Meaning                                                      |
| --: | ---: | ---- | ----------------- | ------------------------------------------------------------ |
|  +0 |    1 | u8   | `released`        | Whether retained progression exists (`0`=none, `1`=present). |
|  +1 |    1 | u8   | `companion_level` | Companion level when the progression was retained.           |
|  +2 |    1 | u8   | `player_level`    | Player level when the progression was retained.              |

### Journal Data (`journal`)

|   Off | Size | Type | Field    | Meaning                               |
| ----: | ---: | ---- | -------- | ------------------------------------- |
|    +0 |   42 | —    | `header` | `JournalHeader`: journal UI state     |
|   +42 | 3700 | —    | `main`   | Main quest entries: 100 × 37 bytes    |
| +3742 | 3700 | —    | `side`   | Side quest entries: 100 × 37 bytes    |
| +7442 | 3700 | —    | `trade`  | Trading offer entries: 100 × 37 bytes |

#### JournalHeader (42 bytes)

| Off | Size | Type                    | Field                           | Meaning                                                                              |
| --: | ---: | ----------------------- | ------------------------------- | ------------------------------------------------------------------------------------ |
|  +0 |    1 | u8                      | `is_world_map_open`             | Screen shown by the combined map and journal interface (`0`=journal, `1`=world map). |
|  +1 |    1 | u8                      | `selected_map_layer`            | Selected world-map layer (`0`-`2`).                                                  |
|  +2 |   30 | WorldMapMarkerDiscovery | `map_marker_discovery`          | Persistent discovery state for world-map markers.                                    |
| +32 |    1 | u8                      | `active_section`                | Journal section currently displayed (`0`=main, `1`=side, `2`=trade).                 |
| +33 |    3 | [u8; 3]                 | `section_first_visible_entries` | Index of the first visible entry in each journal section.                            |
| +36 |    3 | [u8; 3]                 | `section_selected_entries`      | Selected entry index in each journal section.                                        |
| +39 |    3 | [u8; 3]                 | `section_entry_counts`          | Number of active entries in main, side, and trade sections respectively.             |

#### WorldMapMarkerDiscovery (30 bytes)

The marker storage behind `map_marker_discovery`:

| Off | Size | Type     | Field                  | Meaning                                                              |
| --: | ---: | -------- | ---------------------- | -------------------------------------------------------------------- |
|  +0 |   10 | [u8; 10] | `layer_0`              | Marker flags for map layer 0 (10 slots; `0`=hidden, `1`=discovered). |
| +10 |   10 | [u8; 10] | `layer_1`              | Marker flags for map layer 1 (10 slots; `0`=hidden, `1`=discovered). |
| +20 |    7 | [u8; 7]  | `layer_2`              | Marker flags for map layer 2 (7 slots; `0`=hidden, `1`=discovered).  |
| +27 |    3 | [u8; 3]  | `unused_layer_2_slots` | Unused tail of the ten-slot storage allocated for map layer 2.       |

#### JournalEntry (37 bytes)

| Off | Size | Type   | Field                | Meaning                                                                   |
| --: | ---: | ------ | -------------------- | ------------------------------------------------------------------------- |
|  +0 |    1 | u8     | `entry_index`        | Zero-based slot within this journal section.                              |
|  +1 |   32 | string | `cached_quest_title` | Title copied from the corresponding quest definition in `Quest.scr`.      |
| +33 |    1 | u8     | `quest_id`           | ID of the quest definition.                                               |
| +34 |    1 | u8     | `successor_slot_1`   | First follow-up quest ID linked to this journal entry, or `0` if absent.  |
| +35 |    1 | u8     | `successor_slot_2`   | Second follow-up quest ID linked to this journal entry, or `0` if absent. |
| +36 |    1 | u8     | `is_completed`       | Whether this journal entry is complete (`0`=active, `1`=completed).       |
