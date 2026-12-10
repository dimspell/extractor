//! Save file viewer/editor.
//!
//! Opens `.sav` files and displays parsed game state through sectioned tabs:
//! Overview, Maps, Saved Viewport, Stats, Inventory, Party Members, Spells,
//! Runtime, Events, Journal.
//!
//! The Overview, Saved Viewport, Party Members (Members), Stats, Inventory
//! (Items and Slots sub-views), Runtime (Overview scalar fields and waypoint
//! table, plus Walk Decals) and Events → Session sections are editable
//! using the same spreadsheet idiom as the standard editors: selecting a row
//! opens an Inspector aside panel (pane grid, like `view_spreadsheet`) whose
//! field `text_input`s bind to the model values and apply every keystroke
//! immediately (validate → apply → undo history), and the arrow / Home / End
//! keys move the table selection row by row. That covers the 38 character
//! stat fields, the overview identity/metadata fields, the saved-viewport
//! scalars/boundary tiles/cells, the party-member records, every inventory
//! item record, the paperdoll/belt/placement
//! slot cells, the runtime scalar fields and waypoint table (Runtime →
//! Overview), the per-map entity tables (monsters, NPCs, extra objects,
//! ground items, pending placements), the learned-spells table (Spells tab),
//! the events script table, the journal tables, the screen-shake scalars
//! (Events → Session), the walk decal tracks (Runtime → Walk Decals) and
//! the companion presence / dismissed-progression tables (Party Members →
//! Companions). Saving validates and writes atomically with a `.sav.bak`
//! backup. All other sections stay read-only.

pub use message::SaveFileLoaded;
pub use message::SaveFileViewerMessage;
pub use state::SaveFileViewerState;
pub use update::handle;
pub use view::view;

pub(crate) mod edit_fields;
pub(crate) mod event_journal_fields;
pub(crate) mod events;
pub(crate) mod field_labels;
pub(crate) mod helpers;
pub(crate) mod inspector;
pub(crate) mod inventory;
pub(crate) mod inventory_fields;
pub(crate) mod journal;
pub(crate) mod journal_header_fields;
pub(crate) mod map_fields;
pub(crate) mod map_preview;
pub(crate) mod maps;
pub(crate) mod message;
pub(crate) mod overview;
pub(crate) mod overview_fields;
pub(crate) mod party_fields;
pub(crate) mod party_members;
pub(crate) mod post_event_fields;
pub(crate) mod post_event_view;
pub(crate) mod row_edit;
pub(crate) mod runtime;
pub(crate) mod runtime_fields;
pub(crate) mod saved_viewport;
pub(crate) mod slot_fields;
pub(crate) mod slots;
pub(crate) mod spell_fields;
pub(crate) mod spells;
pub(crate) mod state;
pub(crate) mod stats;
pub(crate) mod update;
pub(crate) mod view;
pub(crate) mod viewport_fields;
