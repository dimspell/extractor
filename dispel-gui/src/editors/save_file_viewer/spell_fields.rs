//! Editable fields of the learned-spells block (`LearnedSpells`): one learned
//! flag byte per spell slot (slot = spell id − 1, `0` = not learned,
//! `1` = learned). History fields encode as `spell:<slot>:learned`.

use dispel_core::references::save_file::{CharacterIdentity, LearnedSpells};

/// The single editable field of a spell slot.
pub fn spell_fields() -> &'static [(&'static str, &'static str)] {
    &[("learned", "learned")]
}

/// Read a field of the spell slot at `idx`.
pub fn get_spell_flag(spells: &LearnedSpells, idx: usize, name: &str) -> Option<String> {
    let flag = spells.spells.get(idx)?;
    match name {
        "learned" => Some(flag.to_string()),
        _ => None,
    }
}

/// Parse `value` and assign it to the named field of the spell slot at `idx`.
pub fn set_spell_flag(
    spells: &mut LearnedSpells,
    idx: usize,
    name: &str,
    value: &str,
) -> Result<(), String> {
    let slot = spells
        .spells
        .get_mut(idx)
        .ok_or_else(|| format!("no spell slot at index {idx}"))?;
    match name {
        "learned" => {
            *slot = value
                .parse::<u8>()
                .map_err(|_| format!("learned expects a u8 value, got \"{value}\""))?;
            Ok(())
        }
        _ => Err(format!("unknown spell field \"{name}\"")),
    }
}

/// Read the selected-spell UI index (spell-bar position) from the identity.
pub fn get_ui_index(identity: &CharacterIdentity) -> String {
    identity.selected_spell_ui_index.to_string()
}

/// Parse `value` and assign the selected-spell UI index.
pub fn set_ui_index(identity: &mut CharacterIdentity, value: &str) -> Result<(), String> {
    identity.selected_spell_ui_index = value
        .parse::<u16>()
        .map_err(|_| format!("selected_spell_ui_index expects a u16 value, got \"{value}\""))?;
    Ok(())
}

/// History field for a learned-spell edit.
pub fn history_field(idx: usize, field: &str) -> String {
    format!("spell:{idx}:{field}")
}

/// History field for the selected-spell UI index.
pub fn ui_history_field() -> String {
    "spellui:selected_spell_ui_index".to_string()
}

/// A parsed spell-related history field.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SpellHistoryField {
    /// `spell:<slot>:<field>` — a learned-spell slot field.
    Slot(usize, String),
    /// `spellui:selected_spell_ui_index` — the spell-bar UI index.
    UiIndex,
}

/// Parse a `spell:` / `spellui:` history field back.
pub fn parse_history_field(field: &str) -> Option<SpellHistoryField> {
    if field == "spellui:selected_spell_ui_index" {
        return Some(SpellHistoryField::UiIndex);
    }
    let rest = field.strip_prefix("spell:")?;
    let (idx, name) = rest.split_once(':')?;
    Some(SpellHistoryField::Slot(idx.parse().ok()?, name.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_spell_flag_round_trip() {
        let mut spells = LearnedSpells {
            spells: vec![0, 1, 0x13],
        };
        assert_eq!(get_spell_flag(&spells, 1, "learned").unwrap(), "1");
        set_spell_flag(&mut spells, 0, "learned", "1").unwrap();
        assert_eq!(spells.spells[0], 1);
        assert!(set_spell_flag(&mut spells, 0, "learned", "300").is_err());
        assert!(set_spell_flag(&mut spells, 9, "learned", "1").is_err());
        assert!(set_spell_flag(&mut spells, 0, "nope", "1").is_err());
        assert_eq!(get_spell_flag(&spells, 9, "learned"), None);
    }

    #[test]
    fn test_ui_index_get_set() {
        let mut identity = CharacterIdentity {
            selected_spell_ui_index: 3,
            ..Default::default()
        };
        assert_eq!(get_ui_index(&identity), "3");
        set_ui_index(&mut identity, "12").unwrap();
        assert_eq!(identity.selected_spell_ui_index, 12);
        assert!(set_ui_index(&mut identity, "70000").is_err());
        assert!(set_ui_index(&mut identity, "x").is_err());
    }

    #[test]
    fn test_history_field_round_trip() {
        let f = history_field(7, "learned");
        assert_eq!(
            parse_history_field(&f),
            Some(SpellHistoryField::Slot(7, "learned".into()))
        );
        assert_eq!(
            parse_history_field(&ui_history_field()),
            Some(SpellHistoryField::UiIndex)
        );
        assert_eq!(parse_history_field("gold"), None);
        assert_eq!(parse_history_field("spell:x:learned"), None);
    }
}
