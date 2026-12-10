use super::codec::{read_fixed_string, write_fixed_string};
use byteorder::{LittleEndian, ReadBytesExt, WriteBytesExt};
use dispel_macros::BinaryRecord;
use serde::{Deserialize, Deserializer, Serialize};
use std::io::{Read, Write};

/// Read karma as a signed value, reinterpreting legacy unsigned words.
fn read_karma<'de, D>(deserializer: D) -> Result<i16, D::Error>
where
    D: Deserializer<'de>,
{
    let value = i64::deserialize(deserializer)?;
    if value > i16::MAX as i64 {
        Ok((value - 65536) as i16)
    } else {
        Ok(value as i16)
    }
}

pub(super) const SPRITE_PATH_COUNT: usize = 4;
pub(super) const SPRITE_PATH_SIZE: usize = 60;
pub(super) const CHARACTER_DATA_SIZE: usize = 112;
pub(super) const CHARACTER_IDENTITY_SIZE: usize = 35;
const PLAYER_NAME_SIZE: usize = 11;
const PLAYER_CLASS_NAME_SIZE: usize = 20;
pub(super) const LEARNED_SPELL_COUNT: usize = 41;
const WAYPOINT_SIZE: usize = 8;

pub(super) fn read_sprite_paths<R: Read>(
    reader: &mut R,
) -> std::io::Result<(Vec<String>, Vec<Vec<u8>>)> {
    let mut paths = Vec::with_capacity(SPRITE_PATH_COUNT);
    let mut raw = Vec::with_capacity(SPRITE_PATH_COUNT);
    for _ in 0..SPRITE_PATH_COUNT {
        let (path, bytes) = read_fixed_string(reader, SPRITE_PATH_SIZE)?;
        paths.push(path);
        raw.push(bytes);
    }
    Ok((paths, raw))
}

pub(super) fn write_sprite_paths<W: Write>(
    paths: &[String],
    raw: &[Vec<u8>],
    writer: &mut W,
) -> std::io::Result<()> {
    for (index, path) in paths.iter().enumerate() {
        let cached = raw.get(index).map(Vec::as_slice).unwrap_or(&[]);
        write_fixed_string(writer, path, cached, SPRITE_PATH_SIZE)?;
    }
    Ok(())
}

/// Parse actual position, character stats, and some unknown bytes (112 bytes).
/// The CharacterData bytes are after 4 x 60B blocks (sprites).
///
/// Layout:
///   `[script_event_active u32][armor_display_mode u32]
///    [screen_anchor_x: i16][screen_anchor_y: i16]
///    [is_moving u8][tile_value_under_player u8][busy_event_flag u8]
///    [target_tile_value u8][sub_action_state u8][selected_spell_id u8]
///    [attack_anim_frame i16][attack_action_state u8][action_mode u8]
///    [anim_frame_delay_counter u8][anim_frame_delay_threshold u8]
///    [movement_state u8][animation_frame u8][level_up_pending u8]
///    [elapsed_frame_counter i16][hit_buildup_counter i16][selected_action_index i16]
///    [clickable_item_count u8][active_status_effect u8][pending_status_effect u8]
///    [poison_tick_interval i16][poison_tick_counter i16]
///    [strength u16][agility u16][wisdom u16][constitution u16]
///    [karma u16][hp_cur u16][hp_max u16][mp_cur u16][mp_max u16]
///    [xp u32][level u8][unspent_stat_points u8][gold u32][offense u16][defense u16]
///    [dodge u8][hit u8][magic_power u16][attack_mod u8]
///    [thievery u8][lockpick u8][haggle u8][polearms_proficiency_seed u8][wizardry_proficiency_seed u8]
///    [sword_lv u8][sword_kills u16][axe_lv u8][axe_kills u16]
///    [archery_lv u8][archery_experience u16][polearm_lv u8][polearm_experience u16]
///    [magic_lv u8][magic_experience u16][holy_lv u8][holy_kills u16]
///    [dark_lv u8][dark_kills u16]
///    [cached_tile_value u16][combat_action_state u8][reserved_05c u16]
///    [reserved_05d u16][ui_hover_active u8][status_effect_stack u8]`
#[derive(Debug, Clone, Serialize, Deserialize, Default, BinaryRecord)]
pub struct CharacterData {
    /// Whether a script or event is currently running (dialogue being one
    /// case). While set, normal player input is suspended and the event takes
    /// over. Set to 1 when event script executes.
    pub script_event_active: u32,

    /// Rendering mode for the character's armor by gender. Selects between the
    /// `armor1_sp` and `armor1_w_` sprites when rendering the character.
    pub armor_display_mode: u32,

    pub character_position_x: i16,
    pub character_position_y: i16,

    /// Whether the character is currently moving. Selects the walk vs idle animation.
    pub is_moving: u8,

    /// Ground-tile ID of the tile the player is currently standing on.
    /// Updated as the player moves, so it always reflects the terrain beneath
    /// them. Used by the pathfinder and to carry terrain/footprint state to
    /// the tile the player is moving onto.
    pub tile_value_under_player: u8,

    /// Whether the character is engaged in a non-combat interaction (menu or
    /// event). While set to 1, click and key input is routed to that interaction
    /// instead of normal movement.
    pub busy_event_flag: u8,

    /// Tile value of the tile the character is stepping onto during a move,
    /// used for collision checks. Cleared to 0 once the move completes.
    pub target_tile_value: u8,

    /// Current movement sub-state: 0=idle, 1=start walk-to, 2=walking, 3=action.
    pub sub_action_state: u8,

    pub selected_spell_id: u8,

    /// Current frame of the attack/cast animation, advanced while the attack
    /// or cast action is in progress and capped by the spell's frame count.
    pub attack_anim_frame: i16,

    /// Current attack/cast state: idle, attack started, or actively
    /// attacking/casting.
    pub attack_action_state: u8,

    /// Transient action/interaction-mode selector (0–4) on the character.
    /// Value 1 or 2 picks between two interaction/action handlers, value 4
    /// enables a special mode that widens the pathfinding search radius and
    /// changes how a targeted action is resolved. Derived from a classified
    /// character code during rendering/equipment setup and reset to 0 when the
    /// interaction ends.
    pub action_mode: u8,

    /// Counter that advances the animation's frame delay, resetting once it
    /// reaches the delay threshold.
    pub anim_frame_delay_counter: u8,

    /// Number of frames to wait before the animation advances (default 50).
    pub anim_frame_delay_threshold: u8,

    /// The character's movement mode: 0=idle, 1=running (shift held), 2=walking to
    /// destination, 3=special move.
    pub movement_state: u8,

    /// Current index into the character's animation frames, advanced and
    /// wrapped as the animation cycle progresses.
    pub animation_frame: u8,

    /// Set right after a level-up and cleared once it is handled. Blocks
    /// combat actions while set.
    pub level_up_pending: u8,

    /// Frame counter for held actions. Ticks up each frame while an action is
    /// held; when it reaches the hold timeout it resets and consumes a charge
    /// from `hit_buildup_counter`. Reset whenever the held action ends.
    pub elapsed_frame_counter: i16,

    /// Counts rapid hits or clicks (up to 4), then counts down as a delay
    /// before the next action can be queued.
    pub hit_buildup_counter: i16,

    /// Index of the currently selected action - skill (<500), item (500–699), or spell (700+).
    /// Reset to 0 when deselected.
    pub selected_action_index: i16,

    /// Number of interactive map entities currently available to click
    /// (portals, NPCs, doors, ground items). Kept in sync with the list of
    /// click targets as the world changes; used to resolve which entity a
    /// click landed on.
    pub clickable_item_count: u8,

    /// The status effect currently affecting the character (0=none, 1=poison, 2–8=others.).
    pub active_status_effect: u8,

    /// A status effect queued to be applied next, promoted to the active
    /// status effect when it takes effect.
    pub pending_status_effect: u8,

    /// Number of frames between poison damage ticks (default 25).
    pub poison_tick_interval: i16,

    /// Frames accumulated toward the next poison damage tick; resets once the
    /// damage is applied.
    pub poison_tick_counter: i16,

    // Parsed character stats (core, combat, skills, weapon skills) (63 bytes).
    // ── Core attributes ──
    pub strength: u16,
    pub agility: u16,
    pub wisdom: u16,
    pub constitution: u16,
    /// Karma stored as a signed word. Legacy JSON above 32767 is reinterpreted
    /// as a negative value on load.
    #[serde(deserialize_with = "read_karma")]
    pub karma: i16,
    pub hp_current: u16,
    pub hp_maximum: u16,
    pub mp_current: u16,
    pub mp_maximum: u16,
    pub experience: u32,
    pub level: u8,

    /// Unspent stat/skill points. +10 per level-up, −1 per stat allocation.
    pub unspent_stat_points: u8,

    pub gold: u32,

    // ── Combat stats ──
    pub offense: u16,
    pub defense: u16,
    pub dodge_rate: u8,
    pub hit_rate: u8,
    pub magic_power: u16,
    pub attack_modifier: u8,

    // ── Skills (5 × u8) ──
    pub swords_proficiency_seed: u8,
    pub axes_proficiency_seed: u8,
    pub bows_proficiency_seed: u8,
    pub polearms_proficiency_seed: u8,
    pub wizardry_proficiency_seed: u8,

    // ── Weapon skills (7 types × {level: u8, kills: u16}) ──
    pub swords_level: u8,
    pub swords_experience: u16,
    pub axes_level: u8,
    pub axes_experience: u16,
    pub archery_level: u8,
    pub archery_experience: u16,
    pub polearm_level: u8,
    pub polearm_experience: u16,
    pub magic_level: u8,
    pub magic_experience: u16,
    pub holy_magic_level: u8,
    pub holy_magic_experience: u16,
    pub dark_magic_level: u8,
    pub dark_magic_experience: u16,

    /// Tile value cached by the pathfinder while planning a move.
    pub cached_tile_value: u16,

    /// Current combat action state: 0=idle, 1=attack initiated, 2=targeting.
    pub combat_action_state: u8,

    /// Reserved. Persisted in the save file but not currently used by the
    /// game.
    pub reserved_05c: u16,

    /// Reserved. Persisted in the save file but not currently used by the
    /// game.
    pub reserved_05d: u16,

    /// Whether the cursor is over an inventory or equipment region. Blocks
    /// movement while a UI element is active.
    pub ui_hover_active: u8,

    /// Running count of status-effect applications, reset when the effect is
    /// cured.
    pub status_effect_stack: u8,
}

impl CharacterData {
    pub(super) fn read_from<R: Read>(reader: &mut R) -> std::io::Result<Self> {
        let mut data = [0u8; CHARACTER_DATA_SIZE];
        reader.read_exact(&mut data)?;
        Self::parse(&data)
    }
}

/// Character runtime state block that precedes the identity block in the
/// save file.
///
/// Holds the per-category inventory serial counters, the scripted-action
/// state machine, the movement waypoint path, the movement/teleport state,
/// the class stat bonuses, and the character's map position. The game
/// persists this block so that in-progress movement, teleports, and
/// scripted actions survive a save/load cycle.
///
/// Layout (all integers little-endian):
///   `[5 × inventory_item_serial u16]
///    [animation_mode u32][waypoint_index u32][waypoint_count u32]
///    [waypoint_data: waypoint_count × 8 bytes]
///    [move_requested u8][click_target_x u32][click_target_y u32]
///    [store_ui_input_gate u8][spell_targeting_latch u8][warp_armed u8]
///    [warp_execute u8][status_form_sprite_id u16]
///    [teleport_target_x u32][teleport_target_y u32][destination_map_id u32]
///    [scripted_move_halt_at_arrival u8][scripted_move_mode u8][title_tier u8]
///    [self_target_latch u8][inventory_instance_id_next u32]
///    [ceremony_lock u8][freeze_latch u8]
///    [title_attack_bonus u8][title_defense_bonus u8][title_accuracy_bonus u8]
///    [title_dodge_bonus u8][title_magic_bonus u8]
///    [entity_action_state u32][pathfinding_scratch_a u32][pathfinding_scratch_b u32]
///    [reserved_500 u32][animation_step_index u32][animation_step_limit u32]
///    [screen_anchor_x u32][screen_anchor_y u32]`
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CharacterState {
    /// Next-slot serial for the Event item category. Each new item in the
    /// category is stamped with this serial, which is then incremented.
    /// Kept in sync with the event-item count read from the inventory
    /// section.
    pub event_items_serial: u16,

    /// Next-slot serial for the Misc item category.
    pub misc_items_serial: u16,

    /// Next-slot serial for the Edit item category.
    pub edit_items_serial: u16,

    /// Next-slot serial for the Weapon item category.
    pub weapon_items_serial: u16,

    /// Next-slot serial for the Heal item category.
    pub heal_items_serial: u16,

    /// Current scripted action (0–7), or −1 when idle. Drives scripted
    /// movement and action sequences.
    pub animation_mode: u32,

    /// Index of the current waypoint in the path being followed.
    pub waypoint_index: u32,

    /// Number of waypoints in the path.
    pub waypoint_count: u32,

    /// Movement waypoint path: `waypoint_count` records of {u16 x, u16 y}
    /// tile coordinates (8 bytes each).
    pub waypoint_data: Vec<u8>,

    /// Pending move latch: set when a move to the destination is requested
    /// and cleared once the move completes.
    pub move_requested: u8,

    /// Destination tile X of the requested move.
    pub click_target_x: u32,

    /// Destination tile Y of the requested move.
    pub click_target_y: u32,

    /// Set while movement is blocked (event or cutscene in progress).
    pub store_ui_input_gate: u8,

    /// Teleport mode selector.
    pub spell_targeting_latch: u8,

    /// Set when a teleport destination has been queued.
    pub warp_armed: u8,

    /// Set when the queued teleport is about to execute.
    pub warp_execute: u8,

    /// Index into the model animation table used to render the character.
    pub status_form_sprite_id: u16,

    /// Teleport target tile X.
    pub teleport_target_x: u32,

    /// Teleport target tile Y.
    pub teleport_target_y: u32,

    /// Teleport target value.
    pub destination_map_id: u32,

    /// Set to stop the character once the waypoint path is exhausted.
    pub scripted_move_halt_at_arrival: u8,

    /// Movement sub-state: 0=idle, 1=started, 2=walking, 3=arrived.
    pub scripted_move_mode: u8,

    /// Character class: 1=Paladin, 2=Hero. Derived from the karma
    /// (good/evil path), the class, and the level.
    pub title_tier: u8,

    /// Latch set when the position changed; used to sync the position to
    /// the character's map coordinates.
    pub self_target_latch: u8,

    /// Monotonic counter of spawned world objects.
    pub inventory_instance_id_next: u32,

    /// Current interaction state.
    pub ceremony_lock: u8,

    /// Paired interaction state.
    pub freeze_latch: u8,

    /// Offense stat bonus applied to the Warrior class.
    pub title_attack_bonus: u8,

    /// Defense stat bonus applied to the Knight class.
    pub title_defense_bonus: u8,

    /// Dodge-rate stat bonus applied to the Archer class.
    pub title_accuracy_bonus: u8,

    /// Hit-rate stat bonus applied to the Archer class.
    pub title_dodge_bonus: u8,

    /// Magic-power stat bonus applied to the Mage class.
    pub title_magic_bonus: u8,

    /// Index of the current action.
    pub entity_action_state: u32,

    /// Transient pathfinding scratch value.
    pub pathfinding_scratch_a: u32,

    /// Transient pathfinding scratch value.
    pub pathfinding_scratch_b: u32,

    /// Reserved. Persisted in the save file but not currently used by the
    /// game.
    pub reserved_500: u32,

    /// Current step of the action in progress.
    pub animation_step_index: u32,

    /// Total steps of the action in progress.
    pub animation_step_limit: u32,

    /// Character map position (tile X).
    pub screen_anchor_x: u32,

    /// Character map position (tile Y).
    pub screen_anchor_y: u32,
}

impl CharacterState {
    pub(super) fn read_from<R: Read>(reader: &mut R) -> std::io::Result<Self> {
        let event_items_serial = reader.read_u16::<LittleEndian>()?;
        let misc_items_serial = reader.read_u16::<LittleEndian>()?;
        let edit_items_serial = reader.read_u16::<LittleEndian>()?;
        let weapon_items_serial = reader.read_u16::<LittleEndian>()?;
        let heal_items_serial = reader.read_u16::<LittleEndian>()?;

        let animation_mode = reader.read_u32::<LittleEndian>()?;
        let waypoint_index = reader.read_u32::<LittleEndian>()?;
        let waypoint_count = reader.read_u32::<LittleEndian>()?;

        // Read waypoints one record at a time: the count is untrusted, so it
        // must not drive a preallocation before the bytes are read.
        let mut waypoint_data = Vec::new();
        let mut waypoint_record = [0u8; WAYPOINT_SIZE];
        for _ in 0..waypoint_count {
            reader.read_exact(&mut waypoint_record)?;
            waypoint_data.extend_from_slice(&waypoint_record);
        }

        let move_requested = reader.read_u8()?;
        let click_target_x = reader.read_u32::<LittleEndian>()?;
        let click_target_y = reader.read_u32::<LittleEndian>()?;
        let store_ui_input_gate = reader.read_u8()?;
        let spell_targeting_latch = reader.read_u8()?;
        let warp_armed = reader.read_u8()?;
        let warp_execute = reader.read_u8()?;
        let status_form_sprite_id = reader.read_u16::<LittleEndian>()?;
        let teleport_target_x = reader.read_u32::<LittleEndian>()?;
        let teleport_target_y = reader.read_u32::<LittleEndian>()?;
        let destination_map_id = reader.read_u32::<LittleEndian>()?;
        let scripted_move_halt_at_arrival = reader.read_u8()?;
        let scripted_move_mode = reader.read_u8()?;
        let title_tier = reader.read_u8()?;
        let self_target_latch = reader.read_u8()?;
        let inventory_instance_id_next = reader.read_u32::<LittleEndian>()?;
        let ceremony_lock = reader.read_u8()?;
        let freeze_latch = reader.read_u8()?;
        let title_attack_bonus = reader.read_u8()?;
        let title_defense_bonus = reader.read_u8()?;
        let title_accuracy_bonus = reader.read_u8()?;
        let title_dodge_bonus = reader.read_u8()?;
        let title_magic_bonus = reader.read_u8()?;
        let entity_action_state = reader.read_u32::<LittleEndian>()?;
        let pathfinding_scratch_a = reader.read_u32::<LittleEndian>()?;
        let pathfinding_scratch_b = reader.read_u32::<LittleEndian>()?;
        let reserved_500 = reader.read_u32::<LittleEndian>()?;
        let animation_step_index = reader.read_u32::<LittleEndian>()?;
        let animation_step_limit = reader.read_u32::<LittleEndian>()?;
        let screen_anchor_x = reader.read_u32::<LittleEndian>()?;
        let screen_anchor_y = reader.read_u32::<LittleEndian>()?;

        Ok(Self {
            event_items_serial,
            misc_items_serial,
            edit_items_serial,
            weapon_items_serial,
            heal_items_serial,
            animation_mode,
            waypoint_index,
            waypoint_count,
            waypoint_data,
            move_requested,
            click_target_x,
            click_target_y,
            store_ui_input_gate,
            spell_targeting_latch,
            warp_armed,
            warp_execute,
            status_form_sprite_id,
            teleport_target_x,
            teleport_target_y,
            destination_map_id,
            scripted_move_halt_at_arrival,
            scripted_move_mode,
            title_tier,
            self_target_latch,
            inventory_instance_id_next,
            ceremony_lock,
            freeze_latch,
            title_attack_bonus,
            title_defense_bonus,
            title_accuracy_bonus,
            title_dodge_bonus,
            title_magic_bonus,
            entity_action_state,
            pathfinding_scratch_a,
            pathfinding_scratch_b,
            reserved_500,
            animation_step_index,
            animation_step_limit,
            screen_anchor_x,
            screen_anchor_y,
        })
    }

    pub(super) fn write_to<W: Write>(&self, writer: &mut W) -> std::io::Result<()> {
        writer.write_u16::<LittleEndian>(self.event_items_serial)?;
        writer.write_u16::<LittleEndian>(self.misc_items_serial)?;
        writer.write_u16::<LittleEndian>(self.edit_items_serial)?;
        writer.write_u16::<LittleEndian>(self.weapon_items_serial)?;
        writer.write_u16::<LittleEndian>(self.heal_items_serial)?;

        writer.write_u32::<LittleEndian>(self.animation_mode)?;
        writer.write_u32::<LittleEndian>(self.waypoint_index)?;
        writer.write_u32::<LittleEndian>(self.waypoint_count)?;
        writer.write_all(&self.waypoint_data)?;

        writer.write_u8(self.move_requested)?;
        writer.write_u32::<LittleEndian>(self.click_target_x)?;
        writer.write_u32::<LittleEndian>(self.click_target_y)?;
        writer.write_u8(self.store_ui_input_gate)?;
        writer.write_u8(self.spell_targeting_latch)?;
        writer.write_u8(self.warp_armed)?;
        writer.write_u8(self.warp_execute)?;
        writer.write_u16::<LittleEndian>(self.status_form_sprite_id)?;
        writer.write_u32::<LittleEndian>(self.teleport_target_x)?;
        writer.write_u32::<LittleEndian>(self.teleport_target_y)?;
        writer.write_u32::<LittleEndian>(self.destination_map_id)?;
        writer.write_u8(self.scripted_move_halt_at_arrival)?;
        writer.write_u8(self.scripted_move_mode)?;
        writer.write_u8(self.title_tier)?;
        writer.write_u8(self.self_target_latch)?;
        writer.write_u32::<LittleEndian>(self.inventory_instance_id_next)?;
        writer.write_u8(self.ceremony_lock)?;
        writer.write_u8(self.freeze_latch)?;
        writer.write_u8(self.title_attack_bonus)?;
        writer.write_u8(self.title_defense_bonus)?;
        writer.write_u8(self.title_accuracy_bonus)?;
        writer.write_u8(self.title_dodge_bonus)?;
        writer.write_u8(self.title_magic_bonus)?;
        writer.write_u32::<LittleEndian>(self.entity_action_state)?;
        writer.write_u32::<LittleEndian>(self.pathfinding_scratch_a)?;
        writer.write_u32::<LittleEndian>(self.pathfinding_scratch_b)?;
        writer.write_u32::<LittleEndian>(self.reserved_500)?;
        writer.write_u32::<LittleEndian>(self.animation_step_index)?;
        writer.write_u32::<LittleEndian>(self.animation_step_limit)?;
        writer.write_u32::<LittleEndian>(self.screen_anchor_x)?;
        writer.write_u32::<LittleEndian>(self.screen_anchor_y)?;

        Ok(())
    }
}

/// Character identity data (name, class, and persisted spell-bar state).
///
/// This is the trailing 35 bytes of the identity section. The preceding
/// runtime-state block is parsed separately as [`CharacterState`].
#[derive(Debug, Clone, Serialize, Deserialize, Default, BinaryRecord)]
pub struct CharacterIdentity {
    /// Player name (11 bytes, null-terminated string).
    #[binary_record(string(encoding = "WINDOWS-1250", size = 11))]
    pub player_name: String,
    /// Player class ID.
    pub base_class_id: u16,
    /// Player class name (20-byte WINDOWS-1250 null-terminated).
    #[binary_record(string(encoding = "WINDOWS-1250", size = 20))]
    pub rank_title: String,
    /// UI index of the currently selected spell, derived from the spell ID
    /// and used by the renderer to position the spell bar.
    pub selected_spell_ui_index: u16,
}

impl CharacterIdentity {
    pub(super) fn read_from<R: Read>(reader: &mut R) -> std::io::Result<(Self, Vec<u8>, Vec<u8>)> {
        let (player_name, player_name_bytes) = read_fixed_string(reader, PLAYER_NAME_SIZE)?;
        let base_class_id = reader.read_u16::<LittleEndian>()?;
        let (rank_title, player_class_name_bytes) =
            read_fixed_string(reader, PLAYER_CLASS_NAME_SIZE)?;
        let selected_spell_ui_index = reader.read_u16::<LittleEndian>()?;
        Ok((
            Self {
                player_name,
                base_class_id,
                rank_title,
                selected_spell_ui_index,
            },
            player_name_bytes,
            player_class_name_bytes,
        ))
    }
}

/// Write the identity block with cached fixed-width string buffers.
pub(super) fn write_character_identity<W: Write>(
    identity: &CharacterIdentity,
    player_name_raw: &[u8],
    player_class_name_raw: &[u8],
    writer: &mut W,
) -> std::io::Result<()> {
    let mut bytes = Vec::with_capacity(CHARACTER_IDENTITY_SIZE);
    write_fixed_string(
        &mut bytes,
        &identity.player_name,
        player_name_raw,
        PLAYER_NAME_SIZE,
    )?;
    bytes.write_u16::<LittleEndian>(identity.base_class_id)?;
    write_fixed_string(
        &mut bytes,
        &identity.rank_title,
        player_class_name_raw,
        PLAYER_CLASS_NAME_SIZE,
    )?;
    bytes.write_u16::<LittleEndian>(identity.selected_spell_ui_index)?;
    writer.write_all(&bytes)
}

/// Learned spells block (41 bytes).
///
/// One byte per spell, likely boolean flags indicating whether each
/// spell has been learned.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct LearnedSpells {
    pub spells: Vec<u8>,
}

impl LearnedSpells {
    pub(super) fn read_from<R: Read>(reader: &mut R) -> std::io::Result<Self> {
        let mut spells = vec![0u8; LEARNED_SPELL_COUNT];
        reader.read_exact(&mut spells)?;
        Ok(Self { spells })
    }

    pub(super) fn write_to<W: Write>(&self, writer: &mut W) -> std::io::Result<()> {
        writer.write_all(&self.spells)
    }
}
