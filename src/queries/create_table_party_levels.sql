CREATE TABLE IF NOT EXISTS party_levels
(
    npc_index              INTEGER,
    level                  INTEGER,
    magic_spell_id_1       INTEGER,
    magic_spell_id_2       INTEGER,
    magic_spell_id_3       INTEGER,
    padding_0x03           INTEGER,
    strength               INTEGER,
    constitution           INTEGER,
    wisdom                 INTEGER,
    health_points          INTEGER,
    mana_points            INTEGER,
    accuracy               INTEGER,
    padding_0x15           INTEGER,
    padding_0x16           INTEGER,
    padding_0x17           INTEGER,
    dodge                  INTEGER,
    padding_0x19           INTEGER,
    padding_0x1a           INTEGER,
    padding_0x1b           INTEGER,
    weapon_skill_level     INTEGER,
    tactical_action_chance INTEGER
)
