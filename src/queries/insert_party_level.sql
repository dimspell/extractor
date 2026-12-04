INSERT OR REPLACE INTO party_levels (
    npc_index,
    level,
    magic_spell_id_1,
    magic_spell_id_2,
    magic_spell_id_3,
    padding_0x03,
    strength,
    constitution,
    wisdom,
    health_points,
    mana_points,
    accuracy,
    padding_0x15,
    padding_0x16,
    padding_0x17,
    dodge,
    padding_0x19,
    padding_0x1a,
    padding_0x1b,
    weapon_skill_level,
    tactical_action_chance
)
VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
