INSERT OR REPLACE INTO misc_items(id,
                                 name,
                                 description,
                                 base_price,
                                 rune_mark_x,
                                 rune_mark_y,
                                 rune_mark_map_id,
                                 unassigned_word,
                                 runtime_record_index_slot
                                 )
VALUES (?1,
        ?2,
        ?3,
        ?4,
        ?5,
        ?6,
        ?7,
        ?8,
        ?9);
