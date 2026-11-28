use std::path::Path;

use crate::references::enums::{MagicType, TargetSelectionFlag};
use crate::references::extractor::Extractor;
use dispel_macros::{Extractor, RecordLayout, RecordPatcher};
use rusqlite::{Connection, Result, params};
use serde::{Deserialize, Serialize};

/// MagicSpell.db - Magic Spells
///
/// Stores the binary spell definitions used by the combat engine.
///
/// Reads file: `MagicInGame/Magic.db` or `MagicInGame/MulMagic.db`
///
/// # Binary Format
///
/// - **Encoding**: Little-endian for all values (u32)
/// - **Record Size**: 88 bytes (22 × u32)
/// - **Header**: None; parse until EOF (no record count)
///
/// ```text
/// +--------------------------------------+
/// | MagicSpell.db - Magic Spells       |
/// +--------------------------------------+
/// | Encoding: Binary (Little-Endian)     |
/// | Record Size: 88 bytes (22 × u32)    |
/// | Header: None (parse until EOF)       |
/// +--------------------------------------+
/// | [Record 1] - 88 bytes               |
/// | - id: i32 (auto-generated)           |
/// | - requires_target: u32 (TargetSelectionFlag) |
/// | - effect_visual_blends_with_background: u32 (0=Off, 1=On) |
/// | - base_damage: u32                    |
/// | - base_success_rate: u32              |
/// | - mana_cost: u32                      |
/// | - reserved_0x14: u32                  |
/// | - reserved_0x18: u32                  |
/// | - effect_animation_repeats: u32 (0=Off, 1=On)       |
/// | - range: u32                          |
/// | - reserved_0x24: u32                  |
/// | - cast_duration: u32                  |
/// | - animation_data_index: u32            |
/// | - effect_value: u32                   |
/// | - effect_type: u32                   |
/// | - effect_modifier: u32                |
/// | - reserved_0x3c: u32                  |
/// | - magic_type: u32 (MagicType)          |
/// | - target_animation_blends_with_background: u32 (0=Off, 1=On) |
/// | - animation_set_id: u32               |
/// | - effect_visual_id: u32               |
/// | - icon_id: u32                       |
/// | - target_animation_cycles: u32 (FX count)|
/// +--------------------------------------+
/// | [Record 2]                           |
/// | ... (same structure) ...             |
/// +--------------------------------------+
/// ```
///
/// # Observed behavior
///
/// Combat calculations consume `base_damage`, `base_success_rate`, `mana_cost`,
/// `range`, `cast_duration`, `magic_type`, `animation_set_id`, and
/// `effect_visual_id`. Effective mana cost is reduced by the caster's
/// magic-school skill, with a minimum of 5; effective success chance also
/// includes that skill. Offset-based names are retained for the effect
/// configuration words whose purpose has not been established.
///
/// # File Purpose
///
/// Defines all magic spells with costs, effects, targeting,
/// and visual properties. Used for spell casting system,
/// magic combat, and spell learning mechanics.
#[derive(Debug, Clone, Default, Serialize, Deserialize, Extractor, RecordPatcher, RecordLayout)]
#[extractor(property_item_size = 88, counter_size = 0)]
#[patcher(filename = "Magic.db", alias = "MulMagic.db")]
pub struct MagicSpell {
    /// Record index (0-based)
    #[extractor(index)]
    pub id: i32,

    /// Whether casting the spell requires a target.
    #[extractor(enum_from_u32(type = "TargetSelectionFlag"))]
    #[serde(alias = "enabled")]
    #[patcher(field_alias = "enabled")]
    pub requires_target: TargetSelectionFlag,

    /// Selects blended rendering (`1`) rather than direct blitting (`0`) for
    /// the spell's initial visual effect.
    #[extractor(primitive(type = "u32"))]
    pub effect_visual_blends_with_background: u32,

    /// Base damage used in the spell-damage calculation.
    #[extractor(primitive(type = "u32"))]
    pub base_damage: u32,

    /// Base casting-success chance before the magic-school skill adjustment.
    #[extractor(primitive(type = "u32"))]
    pub base_success_rate: u32,

    /// Base mana cost before the magic-school skill reduction (minimum 5).
    #[extractor(primitive(type = "u32"))]
    pub mana_cost: u32,

    /// Reserved word at record offset `0x14`; zero by default.
    #[extractor(primitive(type = "u32"))]
    pub reserved_0x14: u32,

    /// Reserved word at record offset `0x18`; zero by default.
    #[extractor(primitive(type = "u32"))]
    pub reserved_0x18: u32,

    /// Repeats the target-effect animation after its final frame while the
    /// target remains valid. When clear, the effect stops at the final frame.
    #[extractor(primitive(type = "u32"))]
    pub effect_animation_repeats: u32,

    /// Maximum magic power a target may have for the spell to affect it.
    #[extractor(primitive(type = "u32"))]
    pub range: u32,

    /// Reserved word at record offset `0x24`; zero by default.
    #[extractor(primitive(type = "u32"))]
    pub reserved_0x24: u32,

    /// Casting/action duration, expressed as the maximum progress counter.
    #[extractor(primitive(type = "u32"))]
    pub cast_duration: u32,

    /// Index into the animation data table, resolved to a pointer by the
    /// game loader after reading the file. The raw value (typically 1)
    /// is reinterpreted as a runtime pointer by the combat engine.
    #[extractor(primitive(type = "u32"))]
    pub animation_data_index: u32,

    /// Secondary effect value
    #[extractor(primitive(type = "u32"))]
    pub effect_value: u32,

    /// Effect type ID (determines what the spell does)
    #[extractor(primitive(type = "u32"))]
    pub effect_type: u32,

    /// Effect modifier value
    #[extractor(primitive(type = "u32"))]
    pub effect_modifier: u32,

    /// Reserved word at record offset `0x3c`; zero by default.
    #[extractor(primitive(type = "u32"))]
    pub reserved_0x3c: u32,

    /// Magic type (Magic=0, HolyMagic=1, DarkMagic=2) — selects which character
    /// magic-skill attribute drives damage, success, and mana-cost calculations.
    #[extractor(enum_from_u32(type = "MagicType"))]
    pub magic_type: MagicType,

    /// Selects blended rendering (`1`) rather than direct blitting (`0`) for
    /// the target animation.
    #[extractor(primitive(type = "u32"))]
    pub target_animation_blends_with_background: u32,

    /// Animation-set ID used for this spell's cast animation.
    #[extractor(primitive(type = "u32"))]
    pub animation_set_id: u32,

    /// Visual/projectile mapping ID used when the spell is cast.
    #[extractor(primitive(type = "u32"))]
    pub effect_visual_id: u32,

    /// Icon or sprite ID for the spell
    #[extractor(primitive(type = "u32"))]
    pub icon_id: u32,

    /// Number of times the stationary target animation cycles.
    #[extractor(primitive(type = "u32"))]
    #[serde(alias = "targeting_mode")]
    #[patcher(field_alias = "targeting_mode")]
    pub target_animation_cycles: u32,
}

pub fn read_magic_db(source_path: &Path) -> std::io::Result<Vec<MagicSpell>> {
    MagicSpell::read_file(source_path)
}

pub fn save_magic_spells(conn: &mut Connection, spells: &[MagicSpell]) -> Result<()> {
    let tx = conn.transaction()?;
    {
        let mut stmt = tx.prepare(crate::database::insert_sql("magic_spells"))?;
        for spell in spells {
            stmt.execute(params![
                spell.id,
                u32::from(spell.requires_target),
                spell.effect_visual_blends_with_background,
                spell.base_damage,
                spell.base_success_rate,
                spell.mana_cost,
                spell.reserved_0x14,
                spell.reserved_0x18,
                spell.effect_animation_repeats,
                spell.range,
                spell.reserved_0x24,
                spell.cast_duration,
                spell.animation_data_index,
                spell.effect_value,
                spell.effect_type,
                spell.effect_modifier,
                spell.reserved_0x3c,
                u32::from(spell.magic_type),
                spell.target_animation_blends_with_background,
                spell.animation_set_id,
                spell.effect_visual_id,
                spell.icon_id,
                spell.target_animation_cycles,
            ])?;
        }
    }
    tx.commit()?;
    Ok(())
}

impl std::fmt::Display for MagicSpell {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "MagicSpell({} - mana: {}, damage: {})",
            self.id, self.mana_cost, self.base_damage
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::references::enums::MagicType;

    use std::io::Cursor;

    fn spell_bytes(base_damage: u32, mana_cost: u32, target_animation_cycles: u32) -> Vec<u8> {
        let fields: [u32; 22] = [
            1, // enabled
            1, // effect_visual_blends_with_background
            base_damage,
            100, // base_success_rate
            mana_cost,
            0,
            0,  // reserved_0x14, reserved_0x18
            0,  // effect_animation_repeats
            10, // range
            0,  // reserved_0x24
            1,  // cast_duration
            1,  // animation_data_index
            0,  // effect_value
            1,  // effect_type
            0,  // effect_modifier
            0,  // reserved_0x3c
            1,  // magic_type (HolyMagic)
            0,  // target_animation_blends_with_background
            1,  // animation_set_id
            2,  // effect_visual_id
            3,  // icon_id
            target_animation_cycles,
        ];
        fields.iter().flat_map(|&v| v.to_le_bytes()).collect()
    }

    #[test]
    fn test_legacy_patcher_key_sets_requires_target() {
        use crate::modding::patcher::RecordPatcher;
        use crate::modding::value::Value;

        let data = spell_bytes(20, 50, 1);
        let out = MagicSpellPatcher
            .apply_field(&data, 0, "enabled", &Value::I64(1))
            .expect("the stored patcher key must still be accepted");
        let mut cursor = Cursor::new(&out[..]);
        let spells = MagicSpell::parse(&mut cursor, out.len() as u64).unwrap();
        assert_eq!(
            spells[0].requires_target,
            crate::references::enums::TargetSelectionFlag::Required
        );
    }

    #[test]
    fn test_legacy_patcher_key_sets_animation_cycles() {
        use crate::modding::patcher::RecordPatcher;
        use crate::modding::value::Value;

        let data = spell_bytes(20, 50, 1);
        let out = MagicSpellPatcher
            .apply_field(&data, 0, "targeting_mode", &Value::I64(7))
            .expect("the stored patcher key must still be accepted");
        let mut cursor = Cursor::new(&out[..]);
        let spells = MagicSpell::parse(&mut cursor, out.len() as u64).unwrap();
        assert_eq!(spells[0].target_animation_cycles, 7);
    }

    #[test]
    fn parse_single_spell() {
        let data = spell_bytes(20, 50, 1);
        assert_eq!(data.len(), 88);

        let mut c = Cursor::new(&data[..]);
        let spells = MagicSpell::parse(&mut c, 88).unwrap();

        assert_eq!(spells.len(), 1);
        assert_eq!(spells[0].id, 0);
        assert_eq!(
            spells[0].requires_target,
            crate::references::enums::TargetSelectionFlag::Required
        );
        assert_eq!(spells[0].base_damage, 20);
        assert_eq!(spells[0].mana_cost, 50);
        assert_eq!(spells[0].magic_type, MagicType::HolyMagic);
        assert_eq!(spells[0].target_animation_cycles, 1);
    }

    #[test]
    fn parse_two_spells() {
        let mut data = spell_bytes(10, 30, 2);
        data.extend(spell_bytes(40, 80, 3));
        assert_eq!(data.len(), 176);

        let mut c = Cursor::new(&data[..]);
        let spells = MagicSpell::parse(&mut c, 176).unwrap();

        assert_eq!(spells.len(), 2);
        assert_eq!(spells[0].mana_cost, 30);
        assert_eq!(spells[1].mana_cost, 80);
        assert_eq!(spells[1].target_animation_cycles, 3);
    }

    #[test]
    fn parse_invalid_size_returns_partial() {
        let data = [0u8; 90]; // not a multiple of 88
        let mut c = Cursor::new(&data[..]);
        // The macro doesn't validate file size - it just parses what it can (1 record from 90 bytes)
        let result = MagicSpell::parse(&mut c, 90);
        assert!(result.is_ok());
        assert_eq!(result.unwrap().len(), 1);
    }

    #[test]
    fn serialize_round_trip() {
        let data = spell_bytes(20, 50, 1);
        let mut c = Cursor::new(&data[..]);
        let records = MagicSpell::parse(&mut c, data.len() as u64).unwrap();
        let mut out = Vec::new();
        MagicSpell::to_writer(&records, &mut out).unwrap();
        assert_eq!(out, data);
    }
}
