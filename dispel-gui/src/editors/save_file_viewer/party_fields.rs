//! Editable party-member fields for the save-file viewer.
//!
//! The Party Members -> Members sub-view shows one row per recruited member in
//! a table; the Inspector aside edits the selected member's fields. History
//! field names carry a `party:` prefix so undo/redo can route edits back:
//! `party:count` for the member count and `party:<index>:<field>` for a
//! member field (`name`, a record field, or `snapshot:<name>` for the
//! optional combat snapshot).

use dispel_core::localization::TextEncoding;
use dispel_core::references::save_file::party_members::PartyMember;

/// Maximum encoded byte length of the member name buffer.
pub const MEMBER_NAME_MAX: usize = 21;

fn windows_1250_len(s: &str) -> usize {
    TextEncoding::Windows1250.encoding_rs().encode(s).0.len()
}

/// Editable record fields of one party member as `(field name, display label)`.
pub static MEMBER_FIELDS: &[(&str, &str)] = &[
    ("name", "Name"),
    ("maximum_health_points", "Max HP"),
    ("maximum_mana_points", "Max MP"),
    ("class_id", "Class ID"),
    ("level", "Level"),
    ("class_behaviour", "Class Behaviour"),
    ("ai_target_search_range", "AI Target Search Range"),
    ("ai_runtime_state", "AI Runtime State"),
    ("strength", "Strength"),
    ("constitution", "Constitution"),
    ("wisdom", "Wisdom"),
    ("agility", "Agility"),
    ("attack", "Attack"),
    ("magic_spell_id_1", "Spell 1"),
    ("magic_spell_id_2", "Spell 2"),
    ("magic_spell_id_3", "Spell 3"),
    ("party_character_index", "Party Character Index"),
    ("party_class_variant", "Class Variant"),
    ("weapon_skill_level", "Weapon Skill Level"),
    ("experience_points", "XP"),
    ("party_slot_index", "Party Slot"),
    ("current_health_points", "Current HP"),
    ("current_mana_points", "Current MP"),
    ("sprite_offset_x", "Sprite Offset X"),
    ("sprite_offset_y", "Sprite Offset Y"),
    ("animation_frame_index", "Animation Frame"),
    ("map_occupancy_id", "Map Occupancy ID"),
    ("facing_direction", "Facing Direction"),
    ("movement_transition_state", "Movement Transition State"),
    (
        "movement_transition_substate",
        "Movement Transition Substate",
    ),
    ("selected_map_object_id", "Selected Map Object ID"),
    ("movement_animation_phase", "Movement Animation Phase"),
    ("animation_tick_count", "Animation Tick Count"),
    ("movement_sprite_direction", "Movement Sprite Direction"),
    ("follow_target_x", "Follow Target X"),
    ("follow_target_y", "Follow Target Y"),
    ("hit_animation_pending", "Hit Animation Pending"),
    ("combat_action_delay_animation_frame", "Combat Delay Frame"),
    ("combat_action_delay_active", "Combat Delay Active"),
    ("combat_action_delay_ticks_remaining", "Combat Delay Ticks"),
    ("combat_action_ready", "Combat Action Ready"),
    (
        "combat_action_resolution_animation_frame",
        "Combat Resolution Frame",
    ),
    ("selected_combat_action_id", "Selected Combat Action"),
    (
        "combat_action_completion_latched",
        "Combat Completion Latched",
    ),
    ("status_effect_auxiliary_value", "Status Effect Aux Value"),
    (
        "automatic_health_restorations_remaining",
        "Auto Health Restores",
    ),
    (
        "automatic_mana_restorations_remaining",
        "Auto Mana Restores",
    ),
    ("active_status_effect_id", "Active Status Effect"),
    ("status_effect_ticks_remaining", "Status Ticks Remaining"),
    ("poison_damage_tick_countdown", "Poison Tick Countdown"),
    ("blocked_path_reposition_attempts", "Blocked Path Attempts"),
    ("blocked_path_target_x", "Blocked Path Target X"),
    ("blocked_path_target_y", "Blocked Path Target Y"),
    ("blocked_path_recovery_active", "Blocked Path Recovery"),
    ("rejoin_leader_requested", "Rejoin Leader Requested"),
    ("rejoin_leader_in_progress", "Rejoin Leader In Progress"),
    ("level_up_pending", "Level Up Pending"),
    ("level_up_animation_active", "Level Up Animation Active"),
    ("level_up_runtime_state", "Level Up Runtime State"),
    ("level_up_animation_frame", "Level Up Frame"),
    ("level_up_animation_variant", "Level Up Variant"),
    ("last_render_buffer_address", "Last Render Buffer Address"),
    ("last_render_parameter", "Last Render Parameter"),
    ("path_node_index", "Path Node Index"),
    ("map_x", "Map X"),
    ("map_y", "Map Y"),
    ("previous_map_x", "Previous Map X"),
    ("previous_map_y", "Previous Map Y"),
    ("sprite_horizontal_flip", "Sprite Horizontal Flip"),
    ("movement_state", "Movement State"),
    ("path_node_count", "Path Node Count"),
    ("tactical_action_chance", "Tactical Action Chance"),
    ("active_path_node_1_x", "Path Node 1 X"),
    ("active_path_node_1_y", "Path Node 1 Y"),
    ("active_path_node_2_x", "Path Node 2 X"),
    ("active_path_node_2_y", "Path Node 2 Y"),
    ("base_actor_state", "Base Actor State"),
    ("base_actor_current_health_points", "Base Actor HP"),
    ("base_actor_maximum_health_points", "Base Actor Max HP"),
];

/// Editable combat-snapshot fields, addressed as `snapshot:<field>`.
pub static SNAPSHOT_FIELDS: &[(&str, &str)] = &[
    ("current_health_points", "Snapshot HP"),
    ("maximum_health_points", "Snapshot Max HP"),
    ("agility", "Snapshot Agility"),
    ("attack", "Snapshot Attack"),
    ("strength", "Snapshot Strength"),
    ("constitution", "Snapshot Constitution"),
    ("wisdom", "Snapshot Wisdom"),
    ("class_behaviour", "Snapshot Class Behaviour"),
    ("ai_target_search_range", "Snapshot AI Range"),
    ("magic_spell_id_1", "Snapshot Spell 1"),
    ("magic_spell_id_2", "Snapshot Spell 2"),
    ("magic_spell_id_3", "Snapshot Spell 3"),
    ("terminator", "Snapshot Terminator"),
];

/// History field name for the party-member count.
pub const COUNT_FIELD: &str = "party:count";

/// History field name for a member edit: `party:<index>:<field>`.
pub fn member_history_field(idx: usize, field: &str) -> String {
    format!("party:{idx}:{field}")
}

/// Read one member field as a string. Returns `None` for unknown names.
pub fn get_member_field(m: &PartyMember, field: &str) -> Option<String> {
    if field == "name" {
        return Some(m.name.clone());
    }
    if let Some(snap_field) = field.strip_prefix("snapshot:") {
        let s = m.combat_snapshot.as_ref()?;
        return match snap_field {
            "current_health_points" => Some(s.current_health_points.to_string()),
            "maximum_health_points" => Some(s.maximum_health_points.to_string()),
            "agility" => Some(s.agility.to_string()),
            "attack" => Some(s.attack.to_string()),
            "strength" => Some(s.strength.to_string()),
            "constitution" => Some(s.constitution.to_string()),
            "wisdom" => Some(s.wisdom.to_string()),
            "class_behaviour" => Some(s.class_behaviour.to_string()),
            "ai_target_search_range" => Some(s.ai_target_search_range.to_string()),
            "magic_spell_id_1" => Some(s.magic_spell_id_1.to_string()),
            "magic_spell_id_2" => Some(s.magic_spell_id_2.to_string()),
            "magic_spell_id_3" => Some(s.magic_spell_id_3.to_string()),
            "terminator" => Some(s.terminator.to_string()),
            _ => None,
        };
    }
    match field {
        "maximum_health_points" => Some(m.record.maximum_health_points.to_string()),
        "maximum_mana_points" => Some(m.record.maximum_mana_points.to_string()),
        "class_id" => Some(m.record.class_id.to_string()),
        "level" => Some(m.record.level.to_string()),
        "class_behaviour" => Some(m.record.class_behaviour.to_string()),
        "ai_target_search_range" => Some(m.record.ai_target_search_range.to_string()),
        "ai_runtime_state" => Some(m.record.ai_runtime_state.to_string()),
        "strength" => Some(m.record.strength.to_string()),
        "constitution" => Some(m.record.constitution.to_string()),
        "wisdom" => Some(m.record.wisdom.to_string()),
        "agility" => Some(m.record.agility.to_string()),
        "attack" => Some(m.record.attack.to_string()),
        "magic_spell_id_1" => Some(m.record.magic_spell_id_1.to_string()),
        "magic_spell_id_2" => Some(m.record.magic_spell_id_2.to_string()),
        "magic_spell_id_3" => Some(m.record.magic_spell_id_3.to_string()),
        "party_character_index" => Some(m.record.party_character_index.to_string()),
        "party_class_variant" => Some(m.record.party_class_variant.to_string()),
        "weapon_skill_level" => Some(m.record.weapon_skill_level.to_string()),
        "experience_points" => Some(m.record.experience_points.to_string()),
        "party_slot_index" => Some(m.record.party_slot_index.to_string()),
        "current_health_points" => Some(m.record.current_health_points.to_string()),
        "current_mana_points" => Some(m.record.current_mana_points.to_string()),
        "sprite_offset_x" => Some(m.record.sprite_offset_x.to_string()),
        "sprite_offset_y" => Some(m.record.sprite_offset_y.to_string()),
        "animation_frame_index" => Some(m.record.animation_frame_index.to_string()),
        "map_occupancy_id" => Some(m.record.map_occupancy_id.to_string()),
        "facing_direction" => Some(m.record.facing_direction.to_string()),
        "movement_transition_state" => Some(m.record.movement_transition_state.to_string()),
        "movement_transition_substate" => Some(m.record.movement_transition_substate.to_string()),
        "selected_map_object_id" => Some(m.record.selected_map_object_id.to_string()),
        "movement_animation_phase" => Some(m.record.movement_animation_phase.to_string()),
        "animation_tick_count" => Some(m.record.animation_tick_count.to_string()),
        "movement_sprite_direction" => Some(m.record.movement_sprite_direction.to_string()),
        "follow_target_x" => Some(m.record.follow_target_x.to_string()),
        "follow_target_y" => Some(m.record.follow_target_y.to_string()),
        "hit_animation_pending" => Some(m.record.hit_animation_pending.to_string()),
        "combat_action_delay_animation_frame" => {
            Some(m.record.combat_action_delay_animation_frame.to_string())
        }
        "combat_action_delay_active" => Some(m.record.combat_action_delay_active.to_string()),
        "combat_action_delay_ticks_remaining" => {
            Some(m.record.combat_action_delay_ticks_remaining.to_string())
        }
        "combat_action_ready" => Some(m.record.combat_action_ready.to_string()),
        "combat_action_resolution_animation_frame" => Some(
            m.record
                .combat_action_resolution_animation_frame
                .to_string(),
        ),
        "selected_combat_action_id" => Some(m.record.selected_combat_action_id.to_string()),
        "combat_action_completion_latched" => {
            Some(m.record.combat_action_completion_latched.to_string())
        }
        "status_effect_auxiliary_value" => Some(m.record.status_effect_auxiliary_value.to_string()),
        "automatic_health_restorations_remaining" => {
            Some(m.record.automatic_health_restorations_remaining.to_string())
        }
        "automatic_mana_restorations_remaining" => {
            Some(m.record.automatic_mana_restorations_remaining.to_string())
        }
        "active_status_effect_id" => Some(m.record.active_status_effect_id.to_string()),
        "status_effect_ticks_remaining" => Some(m.record.status_effect_ticks_remaining.to_string()),
        "poison_damage_tick_countdown" => Some(m.record.poison_damage_tick_countdown.to_string()),
        "blocked_path_reposition_attempts" => {
            Some(m.record.blocked_path_reposition_attempts.to_string())
        }
        "blocked_path_target_x" => Some(m.record.blocked_path_target_x.to_string()),
        "blocked_path_target_y" => Some(m.record.blocked_path_target_y.to_string()),
        "blocked_path_recovery_active" => Some(m.record.blocked_path_recovery_active.to_string()),
        "rejoin_leader_requested" => Some(m.record.rejoin_leader_requested.to_string()),
        "rejoin_leader_in_progress" => Some(m.record.rejoin_leader_in_progress.to_string()),
        "level_up_pending" => Some(m.record.level_up_pending.to_string()),
        "level_up_animation_active" => Some(m.record.level_up_animation_active.to_string()),
        "level_up_runtime_state" => Some(m.record.level_up_runtime_state.to_string()),
        "level_up_animation_frame" => Some(m.record.level_up_animation_frame.to_string()),
        "level_up_animation_variant" => Some(m.record.level_up_animation_variant.to_string()),
        "last_render_buffer_address" => Some(m.record.last_render_buffer_address.to_string()),
        "last_render_parameter" => Some(m.record.last_render_parameter.to_string()),
        "path_node_index" => Some(m.record.path_node_index.to_string()),
        "map_x" => Some(m.record.map_x.to_string()),
        "map_y" => Some(m.record.map_y.to_string()),
        "previous_map_x" => Some(m.record.previous_map_x.to_string()),
        "previous_map_y" => Some(m.record.previous_map_y.to_string()),
        "sprite_horizontal_flip" => Some(m.record.sprite_horizontal_flip.to_string()),
        "movement_state" => Some(m.record.movement_state.to_string()),
        "path_node_count" => Some(m.record.path_node_count.to_string()),
        "tactical_action_chance" => Some(m.record.tactical_action_chance.to_string()),
        "active_path_node_1_x" => Some(m.record.active_path_node_1_x.to_string()),
        "active_path_node_1_y" => Some(m.record.active_path_node_1_y.to_string()),
        "active_path_node_2_x" => Some(m.record.active_path_node_2_x.to_string()),
        "active_path_node_2_y" => Some(m.record.active_path_node_2_y.to_string()),
        "base_actor_state" => Some(m.record.base_actor_state.to_string()),
        "base_actor_current_health_points" => {
            Some(m.record.base_actor_current_health_points.to_string())
        }
        "base_actor_maximum_health_points" => {
            Some(m.record.base_actor_maximum_health_points.to_string())
        }
        _ => None,
    }
}

/// Parse `value` and assign it to the named member field. The name is
/// rejected when its WINDOWS-1250 encoding exceeds the 21-byte buffer.
/// Snapshot fields require the member to have a combat snapshot.
pub fn set_member_field(m: &mut PartyMember, field: &str, value: &str) -> Result<(), String> {
    if field == "name" {
        if windows_1250_len(value) > MEMBER_NAME_MAX {
            return Err(format!(
                "Name fits at most {MEMBER_NAME_MAX} bytes, got {}",
                windows_1250_len(value)
            ));
        }
        m.name = value.to_string();
        return Ok(());
    }
    if let Some(snap_field) = field.strip_prefix("snapshot:") {
        let s = m
            .combat_snapshot
            .as_mut()
            .ok_or_else(|| "this member has no combat snapshot".to_string())?;
        match snap_field {
            "current_health_points" => {
                s.current_health_points = value
                    .parse::<u16>()
                    .map_err(|_| format!("Snapshot HP expects a u16 value, got \"{value}\""))?;
            }
            "maximum_health_points" => {
                s.maximum_health_points = value
                    .parse::<u16>()
                    .map_err(|_| format!("Snapshot Max HP expects a u16 value, got \"{value}\""))?;
            }
            "agility" => {
                s.agility = value
                    .parse::<u8>()
                    .map_err(|_| format!("Snapshot Agility expects a u8 value, got \"{value}\""))?;
            }
            "attack" => {
                s.attack = value
                    .parse::<u8>()
                    .map_err(|_| format!("Snapshot Attack expects a u8 value, got \"{value}\""))?;
            }
            "strength" => {
                s.strength = value.parse::<u16>().map_err(|_| {
                    format!("Snapshot Strength expects a u16 value, got \"{value}\"")
                })?;
            }
            "constitution" => {
                s.constitution = value.parse::<u16>().map_err(|_| {
                    format!("Snapshot Constitution expects a u16 value, got \"{value}\"")
                })?;
            }
            "wisdom" => {
                s.wisdom = value
                    .parse::<u16>()
                    .map_err(|_| format!("Snapshot Wisdom expects a u16 value, got \"{value}\""))?;
            }
            "class_behaviour" => {
                s.class_behaviour = value.parse::<u8>().map_err(|_| {
                    format!("Snapshot Class Behaviour expects a u8 value, got \"{value}\"")
                })?;
            }
            "ai_target_search_range" => {
                s.ai_target_search_range = value.parse::<u8>().map_err(|_| {
                    format!("Snapshot AI Range expects a u8 value, got \"{value}\"")
                })?;
            }
            "magic_spell_id_1" => {
                s.magic_spell_id_1 = value
                    .parse::<u8>()
                    .map_err(|_| format!("Snapshot Spell 1 expects a u8 value, got \"{value}\""))?;
            }
            "magic_spell_id_2" => {
                s.magic_spell_id_2 = value
                    .parse::<u8>()
                    .map_err(|_| format!("Snapshot Spell 2 expects a u8 value, got \"{value}\""))?;
            }
            "magic_spell_id_3" => {
                s.magic_spell_id_3 = value
                    .parse::<u8>()
                    .map_err(|_| format!("Snapshot Spell 3 expects a u8 value, got \"{value}\""))?;
            }
            "terminator" => {
                s.terminator = value.parse::<u32>().map_err(|_| {
                    format!("Snapshot Terminator expects a u32 value, got \"{value}\"")
                })?;
            }
            _ => return Err(format!("unknown snapshot field \"{snap_field}\"")),
        }
        return Ok(());
    }
    match field {
        "maximum_health_points" => {
            m.record.maximum_health_points = value
                .parse::<u16>()
                .map_err(|_| format!("Max HP expects a u16 value, got \"{value}\""))?;
        }
        "maximum_mana_points" => {
            m.record.maximum_mana_points = value
                .parse::<u16>()
                .map_err(|_| format!("Max MP expects a u16 value, got \"{value}\""))?;
        }
        "class_id" => {
            m.record.class_id = value
                .parse::<u8>()
                .map_err(|_| format!("Class ID expects a u8 value, got \"{value}\""))?;
        }
        "level" => {
            m.record.level = value
                .parse::<u8>()
                .map_err(|_| format!("Level expects a u8 value, got \"{value}\""))?;
        }
        "class_behaviour" => {
            m.record.class_behaviour = value
                .parse::<u8>()
                .map_err(|_| format!("Class Behaviour expects a u8 value, got \"{value}\""))?;
        }
        "ai_target_search_range" => {
            m.record.ai_target_search_range = value.parse::<u8>().map_err(|_| {
                format!("AI Target Search Range expects a u8 value, got \"{value}\"")
            })?;
        }
        "ai_runtime_state" => {
            m.record.ai_runtime_state = value
                .parse::<u32>()
                .map_err(|_| format!("AI Runtime State expects a u32 value, got \"{value}\""))?;
        }
        "strength" => {
            m.record.strength = value
                .parse::<u32>()
                .map_err(|_| format!("Strength expects a u32 value, got \"{value}\""))?;
        }
        "constitution" => {
            m.record.constitution = value
                .parse::<u32>()
                .map_err(|_| format!("Constitution expects a u32 value, got \"{value}\""))?;
        }
        "wisdom" => {
            m.record.wisdom = value
                .parse::<u32>()
                .map_err(|_| format!("Wisdom expects a u32 value, got \"{value}\""))?;
        }
        "agility" => {
            m.record.agility = value
                .parse::<u8>()
                .map_err(|_| format!("Agility expects a u8 value, got \"{value}\""))?;
        }
        "attack" => {
            m.record.attack = value
                .parse::<u8>()
                .map_err(|_| format!("Attack expects a u8 value, got \"{value}\""))?;
        }
        "magic_spell_id_1" => {
            m.record.magic_spell_id_1 = value
                .parse::<u8>()
                .map_err(|_| format!("Spell 1 expects a u8 value, got \"{value}\""))?;
        }
        "magic_spell_id_2" => {
            m.record.magic_spell_id_2 = value
                .parse::<u8>()
                .map_err(|_| format!("Spell 2 expects a u8 value, got \"{value}\""))?;
        }
        "magic_spell_id_3" => {
            m.record.magic_spell_id_3 = value
                .parse::<u8>()
                .map_err(|_| format!("Spell 3 expects a u8 value, got \"{value}\""))?;
        }
        "party_character_index" => {
            m.record.party_character_index = value.parse::<u8>().map_err(|_| {
                format!("Party Character Index expects a u8 value, got \"{value}\"")
            })?;
        }
        "party_class_variant" => {
            m.record.party_class_variant = value
                .parse::<u32>()
                .map_err(|_| format!("Class Variant expects a u32 value, got \"{value}\""))?;
        }
        "weapon_skill_level" => {
            m.record.weapon_skill_level = value
                .parse::<u32>()
                .map_err(|_| format!("Weapon Skill Level expects a u32 value, got \"{value}\""))?;
        }
        "experience_points" => {
            m.record.experience_points = value
                .parse::<u32>()
                .map_err(|_| format!("XP expects a u32 value, got \"{value}\""))?;
        }
        "party_slot_index" => {
            m.record.party_slot_index = value
                .parse::<u32>()
                .map_err(|_| format!("Party Slot expects a u32 value, got \"{value}\""))?;
        }
        "current_health_points" => {
            m.record.current_health_points = value
                .parse::<u16>()
                .map_err(|_| format!("Current HP expects a u16 value, got \"{value}\""))?;
        }
        "current_mana_points" => {
            m.record.current_mana_points = value
                .parse::<u16>()
                .map_err(|_| format!("Current MP expects a u16 value, got \"{value}\""))?;
        }
        "sprite_offset_x" => {
            m.record.sprite_offset_x = value
                .parse::<i8>()
                .map_err(|_| format!("Sprite Offset X expects a i8 value, got \"{value}\""))?;
        }
        "sprite_offset_y" => {
            m.record.sprite_offset_y = value
                .parse::<i8>()
                .map_err(|_| format!("Sprite Offset Y expects a i8 value, got \"{value}\""))?;
        }
        "animation_frame_index" => {
            m.record.animation_frame_index = value
                .parse::<u8>()
                .map_err(|_| format!("Animation Frame expects a u8 value, got \"{value}\""))?;
        }
        "map_occupancy_id" => {
            m.record.map_occupancy_id = value
                .parse::<u8>()
                .map_err(|_| format!("Map Occupancy ID expects a u8 value, got \"{value}\""))?;
        }
        "facing_direction" => {
            m.record.facing_direction = value
                .parse::<i8>()
                .map_err(|_| format!("Facing Direction expects a i8 value, got \"{value}\""))?;
        }
        "movement_transition_state" => {
            m.record.movement_transition_state = value.parse::<u32>().map_err(|_| {
                format!("Movement Transition State expects a u32 value, got \"{value}\"")
            })?;
        }
        "movement_transition_substate" => {
            m.record.movement_transition_substate = value.parse::<u32>().map_err(|_| {
                format!("Movement Transition Substate expects a u32 value, got \"{value}\"")
            })?;
        }
        "selected_map_object_id" => {
            m.record.selected_map_object_id = value.parse::<i16>().map_err(|_| {
                format!("Selected Map Object ID expects a i16 value, got \"{value}\"")
            })?;
        }
        "movement_animation_phase" => {
            m.record.movement_animation_phase = value.parse::<u32>().map_err(|_| {
                format!("Movement Animation Phase expects a u32 value, got \"{value}\"")
            })?;
        }
        "animation_tick_count" => {
            m.record.animation_tick_count = value.parse::<u32>().map_err(|_| {
                format!("Animation Tick Count expects a u32 value, got \"{value}\"")
            })?;
        }
        "movement_sprite_direction" => {
            m.record.movement_sprite_direction = value.parse::<u32>().map_err(|_| {
                format!("Movement Sprite Direction expects a u32 value, got \"{value}\"")
            })?;
        }
        "follow_target_x" => {
            m.record.follow_target_x = value
                .parse::<i32>()
                .map_err(|_| format!("Follow Target X expects a i32 value, got \"{value}\""))?;
        }
        "follow_target_y" => {
            m.record.follow_target_y = value
                .parse::<i32>()
                .map_err(|_| format!("Follow Target Y expects a i32 value, got \"{value}\""))?;
        }
        "hit_animation_pending" => {
            m.record.hit_animation_pending = value.parse::<u8>().map_err(|_| {
                format!("Hit Animation Pending expects a u8 value, got \"{value}\"")
            })?;
        }
        "combat_action_delay_animation_frame" => {
            m.record.combat_action_delay_animation_frame = value
                .parse::<u32>()
                .map_err(|_| format!("Combat Delay Frame expects a u32 value, got \"{value}\""))?;
        }
        "combat_action_delay_active" => {
            m.record.combat_action_delay_active = value
                .parse::<u8>()
                .map_err(|_| format!("Combat Delay Active expects a u8 value, got \"{value}\""))?;
        }
        "combat_action_delay_ticks_remaining" => {
            m.record.combat_action_delay_ticks_remaining = value
                .parse::<u32>()
                .map_err(|_| format!("Combat Delay Ticks expects a u32 value, got \"{value}\""))?;
        }
        "combat_action_ready" => {
            m.record.combat_action_ready = value
                .parse::<u8>()
                .map_err(|_| format!("Combat Action Ready expects a u8 value, got \"{value}\""))?;
        }
        "combat_action_resolution_animation_frame" => {
            m.record.combat_action_resolution_animation_frame =
                value.parse::<u32>().map_err(|_| {
                    format!("Combat Resolution Frame expects a u32 value, got \"{value}\"")
                })?;
        }
        "selected_combat_action_id" => {
            m.record.selected_combat_action_id = value.parse::<i32>().map_err(|_| {
                format!("Selected Combat Action expects a i32 value, got \"{value}\"")
            })?;
        }
        "combat_action_completion_latched" => {
            m.record.combat_action_completion_latched = value.parse::<u8>().map_err(|_| {
                format!("Combat Completion Latched expects a u8 value, got \"{value}\"")
            })?;
        }
        "status_effect_auxiliary_value" => {
            m.record.status_effect_auxiliary_value = value.parse::<i32>().map_err(|_| {
                format!("Status Effect Aux Value expects a i32 value, got \"{value}\"")
            })?;
        }
        "automatic_health_restorations_remaining" => {
            m.record.automatic_health_restorations_remaining =
                value.parse::<u32>().map_err(|_| {
                    format!("Auto Health Restores expects a u32 value, got \"{value}\"")
                })?;
        }
        "automatic_mana_restorations_remaining" => {
            m.record.automatic_mana_restorations_remaining = value
                .parse::<u32>()
                .map_err(|_| format!("Auto Mana Restores expects a u32 value, got \"{value}\""))?;
        }
        "active_status_effect_id" => {
            m.record.active_status_effect_id = value.parse::<u32>().map_err(|_| {
                format!("Active Status Effect expects a u32 value, got \"{value}\"")
            })?;
        }
        "status_effect_ticks_remaining" => {
            m.record.status_effect_ticks_remaining = value.parse::<u32>().map_err(|_| {
                format!("Status Ticks Remaining expects a u32 value, got \"{value}\"")
            })?;
        }
        "poison_damage_tick_countdown" => {
            m.record.poison_damage_tick_countdown = value.parse::<u32>().map_err(|_| {
                format!("Poison Tick Countdown expects a u32 value, got \"{value}\"")
            })?;
        }
        "blocked_path_reposition_attempts" => {
            m.record.blocked_path_reposition_attempts = value.parse::<u32>().map_err(|_| {
                format!("Blocked Path Attempts expects a u32 value, got \"{value}\"")
            })?;
        }
        "blocked_path_target_x" => {
            m.record.blocked_path_target_x = value.parse::<i32>().map_err(|_| {
                format!("Blocked Path Target X expects a i32 value, got \"{value}\"")
            })?;
        }
        "blocked_path_target_y" => {
            m.record.blocked_path_target_y = value.parse::<i32>().map_err(|_| {
                format!("Blocked Path Target Y expects a i32 value, got \"{value}\"")
            })?;
        }
        "blocked_path_recovery_active" => {
            m.record.blocked_path_recovery_active = value.parse::<u8>().map_err(|_| {
                format!("Blocked Path Recovery expects a u8 value, got \"{value}\"")
            })?;
        }
        "rejoin_leader_requested" => {
            m.record.rejoin_leader_requested = value.parse::<u8>().map_err(|_| {
                format!("Rejoin Leader Requested expects a u8 value, got \"{value}\"")
            })?;
        }
        "rejoin_leader_in_progress" => {
            m.record.rejoin_leader_in_progress = value.parse::<u8>().map_err(|_| {
                format!("Rejoin Leader In Progress expects a u8 value, got \"{value}\"")
            })?;
        }
        "level_up_pending" => {
            m.record.level_up_pending = value
                .parse::<u8>()
                .map_err(|_| format!("Level Up Pending expects a u8 value, got \"{value}\""))?;
        }
        "level_up_animation_active" => {
            m.record.level_up_animation_active = value.parse::<u8>().map_err(|_| {
                format!("Level Up Animation Active expects a u8 value, got \"{value}\"")
            })?;
        }
        "level_up_runtime_state" => {
            m.record.level_up_runtime_state = value.parse::<u8>().map_err(|_| {
                format!("Level Up Runtime State expects a u8 value, got \"{value}\"")
            })?;
        }
        "level_up_animation_frame" => {
            m.record.level_up_animation_frame = value
                .parse::<u32>()
                .map_err(|_| format!("Level Up Frame expects a u32 value, got \"{value}\""))?;
        }
        "level_up_animation_variant" => {
            m.record.level_up_animation_variant = value
                .parse::<u32>()
                .map_err(|_| format!("Level Up Variant expects a u32 value, got \"{value}\""))?;
        }
        "last_render_buffer_address" => {
            m.record.last_render_buffer_address = value.parse::<u32>().map_err(|_| {
                format!("Last Render Buffer Address expects a u32 value, got \"{value}\"")
            })?;
        }
        "last_render_parameter" => {
            m.record.last_render_parameter = value.parse::<i32>().map_err(|_| {
                format!("Last Render Parameter expects a i32 value, got \"{value}\"")
            })?;
        }
        "path_node_index" => {
            m.record.path_node_index = value
                .parse::<u32>()
                .map_err(|_| format!("Path Node Index expects a u32 value, got \"{value}\""))?;
        }
        "map_x" => {
            m.record.map_x = value
                .parse::<u16>()
                .map_err(|_| format!("Map X expects a u16 value, got \"{value}\""))?;
        }
        "map_y" => {
            m.record.map_y = value
                .parse::<u16>()
                .map_err(|_| format!("Map Y expects a u16 value, got \"{value}\""))?;
        }
        "previous_map_x" => {
            m.record.previous_map_x = value
                .parse::<u16>()
                .map_err(|_| format!("Previous Map X expects a u16 value, got \"{value}\""))?;
        }
        "previous_map_y" => {
            m.record.previous_map_y = value
                .parse::<u16>()
                .map_err(|_| format!("Previous Map Y expects a u16 value, got \"{value}\""))?;
        }
        "sprite_horizontal_flip" => {
            m.record.sprite_horizontal_flip = value.parse::<u8>().map_err(|_| {
                format!("Sprite Horizontal Flip expects a u8 value, got \"{value}\"")
            })?;
        }
        "movement_state" => {
            m.record.movement_state = value
                .parse::<u32>()
                .map_err(|_| format!("Movement State expects a u32 value, got \"{value}\""))?;
        }
        "path_node_count" => {
            m.record.path_node_count = value
                .parse::<u32>()
                .map_err(|_| format!("Path Node Count expects a u32 value, got \"{value}\""))?;
        }
        "tactical_action_chance" => {
            m.record.tactical_action_chance = value.parse::<u32>().map_err(|_| {
                format!("Tactical Action Chance expects a u32 value, got \"{value}\"")
            })?;
        }
        "active_path_node_1_x" => {
            m.record.active_path_node_1_x = value
                .parse::<u16>()
                .map_err(|_| format!("Path Node 1 X expects a u16 value, got \"{value}\""))?;
        }
        "active_path_node_1_y" => {
            m.record.active_path_node_1_y = value
                .parse::<u16>()
                .map_err(|_| format!("Path Node 1 Y expects a u16 value, got \"{value}\""))?;
        }
        "active_path_node_2_x" => {
            m.record.active_path_node_2_x = value
                .parse::<u16>()
                .map_err(|_| format!("Path Node 2 X expects a u16 value, got \"{value}\""))?;
        }
        "active_path_node_2_y" => {
            m.record.active_path_node_2_y = value
                .parse::<u16>()
                .map_err(|_| format!("Path Node 2 Y expects a u16 value, got \"{value}\""))?;
        }
        "base_actor_state" => {
            m.record.base_actor_state = value
                .parse::<u32>()
                .map_err(|_| format!("Base Actor State expects a u32 value, got \"{value}\""))?;
        }
        "base_actor_current_health_points" => {
            m.record.base_actor_current_health_points = value
                .parse::<u16>()
                .map_err(|_| format!("Base Actor HP expects a u16 value, got \"{value}\""))?;
        }
        "base_actor_maximum_health_points" => {
            m.record.base_actor_maximum_health_points = value
                .parse::<u16>()
                .map_err(|_| format!("Base Actor Max HP expects a u16 value, got \"{value}\""))?;
        }
        _ => return Err(format!("unknown party member field \"{field}\"")),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn member_field_round_trip() {
        let mut m = PartyMember::default();
        set_member_field(&mut m, "name", "inja").unwrap();
        assert_eq!(m.name, "inja");
        set_member_field(&mut m, "level", "12").unwrap();
        assert_eq!(m.record.level, 12);
        assert_eq!(get_member_field(&m, "level"), Some("12".into()));
        assert!(set_member_field(&mut m, "level", "300").is_err());
        assert!(set_member_field(&mut m, "snapshot:strength", "5").is_err());
        assert_eq!(member_history_field(2, "level"), "party:2:level");
        let long = "x".repeat(MEMBER_NAME_MAX + 1);
        assert!(set_member_field(&mut m, "name", &long).is_err());
    }
}
