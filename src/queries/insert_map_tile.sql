INSERT OR REPLACE INTO map_tiles (
    map_id,
    x,
    y,
    gtl_tile_id,
    btl_tile_id,
    collision,
    event_id,
    event_word,
    marked,
    under_roof_marker,
    no_spell_cast_zone,
    btl_overlay_draws_in_dark_map,
    shadow_level,
    light_flags,
    access_ref_word)
VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15);
