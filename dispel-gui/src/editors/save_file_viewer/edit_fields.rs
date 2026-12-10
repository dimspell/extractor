//! Editable character-stat fields for the save-file viewer.
//!
//! The Stats section renders one row per entry of [`STAT_FIELDS`]. Values are
//! read/written as strings and parsed per field type, mirroring the
//! `EditableRecord` get/set idiom of the standard database editors.

use dispel_core::references::save_file::CharacterData;

macro_rules! stat_fields {
    ($($(#[$meta:meta])* $name:ident : $ty:ty => $label:expr),* $(,)?) => {
        /// Editable stat fields as `(field name, display label)`, in display order.
        pub static STAT_FIELDS: &[(&str, &str)] = &[$((stringify!($name), $label)),*];

        /// Read a stat field as a string. Returns `None` for unknown names.
        pub fn get_stat_field(c: &CharacterData, name: &str) -> Option<String> {
            match name {
                $(stringify!($name) => Some(c.$name.to_string()),)*
                _ => None,
            }
        }

        /// Parse `value` and assign it to the named stat field. The target
        /// type's `FromStr` performs the range check (e.g. `u8` rejects 300).
        pub fn set_stat_field(
            c: &mut CharacterData,
            name: &str,
            value: &str,
        ) -> Result<(), String> {
            match name {
                $(
                    stringify!($name) => {
                        c.$name = value.parse::<$ty>().map_err(|_| {
                            format!("{} expects a {} value, got \"{}\"", $label, stringify!($ty), value)
                        })?;
                        Ok(())
                    }
                )*
                _ => Err(format!("unknown stat field \"{name}\"")),
            }
        }
    };
}

stat_fields! {
    // Core attributes
    strength: u16 => "Strength",
    agility: u16 => "Agility",
    wisdom: u16 => "Wisdom",
    constitution: u16 => "Constitution",
    karma: i16 => "Karma",
    hp_current: u16 => "HP Current",
    hp_maximum: u16 => "HP Maximum",
    mp_current: u16 => "MP Current",
    mp_maximum: u16 => "MP Maximum",
    experience: u32 => "Experience",
    level: u8 => "Level",
    unspent_stat_points: u8 => "Unspent Points",
    gold: u32 => "Gold",
    // Combat stats
    offense: u16 => "Offense",
    defense: u16 => "Defense",
    dodge_rate: u8 => "Dodge Rate",
    hit_rate: u8 => "Hit Rate",
    magic_power: u16 => "Magic Power",
    attack_modifier: u8 => "Attack Modifier",
    // Skill seeds
    swords_proficiency_seed: u8 => "Swords Seed",
    axes_proficiency_seed: u8 => "Axes Seed",
    bows_proficiency_seed: u8 => "Bows Seed",
    polearms_proficiency_seed: u8 => "Polearms Seed",
    wizardry_proficiency_seed: u8 => "Wizardry Seed",
    // Weapon skills
    swords_level: u8 => "Swords Level",
    swords_experience: u16 => "Swords XP",
    axes_level: u8 => "Axes Level",
    axes_experience: u16 => "Axes XP",
    archery_level: u8 => "Archery Level",
    archery_experience: u16 => "Archery XP",
    polearm_level: u8 => "Polearm Level",
    polearm_experience: u16 => "Polearm XP",
    magic_level: u8 => "Magic Level",
    magic_experience: u16 => "Magic XP",
    holy_magic_level: u8 => "Holy Magic Level",
    holy_magic_experience: u16 => "Holy Magic XP",
    dark_magic_level: u8 => "Dark Magic Level",
    dark_magic_experience: u16 => "Dark Magic XP",
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_stat_fields_count_is_38() {
        assert_eq!(STAT_FIELDS.len(), 38);
    }

    #[test]
    fn test_get_and_set_round_trip() {
        let mut c = CharacterData::default();
        for (name, _) in STAT_FIELDS {
            let before = get_stat_field(&c, name).unwrap();
            set_stat_field(&mut c, name, "7").unwrap();
            assert_eq!(get_stat_field(&c, name).unwrap(), "7", "field {name}");
            set_stat_field(&mut c, name, &before).unwrap();
        }
    }

    #[test]
    fn test_set_rejects_out_of_range_and_non_numeric() {
        let mut c = CharacterData::default();
        assert!(set_stat_field(&mut c, "level", "300").is_err(), "u8 range");
        assert!(
            set_stat_field(&mut c, "gold", "-1").is_err(),
            "u32 rejects minus"
        );
        assert!(
            set_stat_field(&mut c, "karma", "-36").is_ok(),
            "i16 accepts minus"
        );
        assert!(set_stat_field(&mut c, "gold", "abc").is_err());
        assert!(set_stat_field(&mut c, "no_such_field", "1").is_err());
        assert_eq!(c.level, 0, "failed parses must not mutate the model");
    }
}
