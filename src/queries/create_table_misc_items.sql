CREATE TABLE IF NOT EXISTS misc_items
(
    id                        INTEGER PRIMARY KEY,
    name                      TEXT,
    description               TEXT,
    base_price                INTEGER,
    rune_mark_x               INTEGER,
    rune_mark_y               INTEGER,
    rune_mark_map_id          INTEGER,
    unassigned_word           INTEGER,
    runtime_record_index_slot INTEGER
);
