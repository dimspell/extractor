use std::collections::HashMap;
use std::path::PathBuf;

use crate::components::filter::{ColumnFilterAction, GlobalFilterMode};
use crate::editors::save_file_viewer::map_preview::PreviewMessage;
use crate::editors::save_file_viewer::state::{
    InventoryCategory, InventorySubView, JournalSection, MapsTableKind, PartySubView,
    PostEventTableKind, RuntimeSubView, SaveFileSection, SlotTableKind, ViewportSubView,
};

/// Messages for the save file viewer.
#[derive(Debug, Clone)]
#[allow(clippy::large_enum_variant)]
pub enum SaveFileViewerMessage {
    /// Load a save file from disk.
    Load(PathBuf),
    /// Result of loading a save file, tagged with the tab that issued the load.
    Loaded(usize, Result<SaveFileLoaded, String>),
    /// Switch to a different section.
    SelectSection(SaveFileSection),
    /// Switch between viewport detail and cell sub-view.
    SelectViewportSubView(ViewportSubView),
    /// Select an inventory category to view.
    SelectCategory(InventoryCategory),
    /// Select a slot table (equipment/belt/inventory placement) to view in
    /// the Inventory → Slots sub-view.
    SelectSlotKind(SlotTableKind),
    /// Toggle the collapsible slot-grid panel of a slot table.
    ToggleSlotGrid(SlotTableKind),
    /// Switch the Inventory section sub-view (Items / Slots).
    SelectInventorySubView(InventorySubView),
    /// Switch the Runtime section sub-view (Overview / Walk Decals).
    SelectRuntimeSubView(RuntimeSubView),
    /// A runtime scalar field's edit buffer changed (applied per keystroke).
    RuntimeFieldChanged { field: String, value: String },
    /// An overview field's edit buffer changed (applied per keystroke).
    OverviewFieldChanged { field: String, value: String },
    /// A saved-viewport scalar field's edit buffer changed (per keystroke).
    ViewportScalarChanged { field: String, value: String },
    /// A camera boundary tile field changed (per keystroke).
    ViewportBoundaryChanged {
        index: usize,
        field: String,
        value: String,
    },
    /// Select a journal sub-section (Main/Side/Trade).
    SelectJournalSection(JournalSection),
    /// Show the Journal section's Header tab.
    ShowJournalHeader,
    /// A journal header field's edit buffer changed (per keystroke).
    JournalHeaderFieldChanged { field: String, value: String },
    /// Select a map in the Maps section.
    SelectMap(usize),
    /// Show the selected map's extra-objects trailer tab.
    ShowMapTrailer,
    /// A trailer header field's edit buffer changed (per keystroke).
    MapTrailerFieldChanged { field: String, value: String },
    /// Toggle between entity table and map preview.
    TogglePreview,
    /// Async map file loaded.
    MapPreviewLoaded(usize, Result<MapPreviewLoaded, String>),
    /// Async tileset decode completed.
    MapPreviewTilesReady(usize, Result<MapPreviewTiles, String>),
    /// Async entity sprite loading completed.
    PreviewSpritesReady(usize, Result<PreviewSpritesLoaded, String>),
    /// Select which entity sub-table (monsters, NPCs, ground items, etc.) to view.
    SelectEntityKind(MapsTableKind),
    /// A field of the selected row of any viewer table changed (applied per
    /// keystroke, like the standard editors' `FieldChanged`).
    TableFieldChanged {
        key: TableKey,
        field: String,
        value: String,
    },
    /// Select a row in any viewer table (opens the Inspector aside).
    TableSelect { key: TableKey, visible_idx: usize },
    /// Toggle sort by a column in any viewer table.
    TableSort { key: TableKey, col: usize },
    /// Begin dragging a column resize handle in any viewer table.
    TableStartResize { key: TableKey, col: usize },
    /// Reset a column to its default width (double-click on resize handle).
    TableResetColumnWidth { key: TableKey, col: usize },
    /// A viewer table scrolled; persist the offset for stable re-renders.
    TableScroll {
        key: TableKey,
        x: f32,
        y: f32,
        viewport_height: f32,
    },
    /// Cursor moved while a column resize drag is active. The active table is
    /// carried by `state.resizing`, so the message does not name a table.
    TableResizeCursor(f32),
    /// Column resize drag finished.
    TableEndResize,
    /// A unified column-filtering action routed to one of the viewer tables.
    TableFilter {
        /// Which table (same key as `TableSelect`/`TableSort`).
        key: TableKey,
        /// What to do with that table's filter state.
        action: TableFilterAction,
    },
    /// Export a table to CSV (triggers async save dialog).
    ExportCsv(TableKey),
    /// Result of an async CSV export.
    CsvExported(Result<std::path::PathBuf, String>),
    /// Map preview interaction (pan, zoom, layer toggles).
    MapPreview(PreviewMessage),
    /// Save the loaded save file back to its path (validate + backup + atomic write).
    Save,
    /// Result of a save attempt.
    Saved(Result<(), String>),
    /// A character-stat field's edit buffer changed (applied per keystroke,
    /// like the standard editors' `FieldChanged`).
    StatFieldChanged { field: String, value: String },
    /// Append a default item record to a category.
    InventoryAddItem(InventoryCategory),
    /// Remove the selected row of a category.
    InventoryRemoveSelected(InventoryCategory),
    /// Switch the active post-event table (in its home section: Runtime
    /// for walk decals, Party Members for companion tables).
    SelectPostEventKind(PostEventTableKind),
    /// Switch the Party Members section sub-view (Members / Companions).
    SelectPartySubView(PartySubView),
    /// A post-event scalar (screen shake) changed (applied per keystroke).
    PostEventScalarChanged { field: String, value: String },
    /// The selected-spell UI index changed (applied per keystroke).
    SelectedSpellUiIndexChanged { value: String },
    /// Spreadsheet-style messages routed from the global keyboard
    /// subscription (arrow / Home / End row navigation). Only the navigation
    /// variants are handled; everything else is ignored.
    Spreadsheet(crate::view::editor::SpreadsheetMessage),
    /// The editor pane grid (table | inspector) was resized.
    ViewerPaneResized(iced::widget::pane_grid::ResizeEvent),
    /// A pane of the editor pane grid was clicked.
    ViewerPaneClicked(iced::widget::pane_grid::Pane),
    /// Close the inspector aside (the X button in its header).
    CloseInspector,
}

/// Identifies a single save-file-viewer table for filter routing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TableKey {
    /// One of a map's entity tables (map position + table kind).
    Map(usize, MapsTableKind),
    /// An inventory table for a single category.
    Inventory(InventoryCategory),
    /// A slot table (equipment/belt/inventory placement) for a single kind.
    Slot(SlotTableKind),
    /// The single events table.
    Events,
    /// The learned-spells table.
    Spells,
    /// A journal table for one sub-section.
    Journal(JournalSection),
    /// Waypoint nodes from the character runtime block.
    Waypoints,
    /// Decoded post-event walk milestones (footprint decal track).
    WalkMilestones,
    /// Decoded post-event walk completions (gore decal track).
    WalkCompletions,
    /// Recruitable-companion world-presence flags.
    CompanionPresence,
    /// Dismissed-companion retained progression.
    DismissedProgression,
    /// Saved viewport lookup cells.
    ViewportCells,
    /// The party members table.
    PartyMembers,
}

impl TableKey {
    /// Human-readable table name, used for inspector titles.
    pub fn label(&self) -> &'static str {
        use crate::editors::save_file_viewer::state::PostEventTableKind;
        match self {
            TableKey::Map(_, kind) => kind.label(),
            TableKey::Inventory(cat) => cat.label(),
            TableKey::Slot(kind) => kind.label(),
            TableKey::Events => "Events",
            TableKey::Spells => "Spells",
            TableKey::Journal(section) => section.label(),
            TableKey::Waypoints => "Waypoints",
            TableKey::WalkMilestones => PostEventTableKind::WalkMilestones.label(),
            TableKey::WalkCompletions => PostEventTableKind::WalkCompletions.label(),
            TableKey::CompanionPresence => PostEventTableKind::CompanionPresence.label(),
            TableKey::DismissedProgression => PostEventTableKind::DismissedProgression.label(),
            TableKey::ViewportCells => "Viewport Cells",
            TableKey::PartyMembers => "Party Members",
        }
    }
}

/// Filtering actions shared by every viewer table (mirrors the spreadsheet editor).
#[derive(Debug, Clone)]
pub enum TableFilterAction {
    /// Open the multi-select filter modal for a column.
    OpenColumnFilter(usize),
    /// Toggle whether a single value is selected in the active column filter.
    ToggleColumnFilterValue(usize, String),
    /// Select every (search-filtered) value in the active column filter.
    SelectAllColumnFilter(usize),
    /// Clear every (search-filtered) value in the active column filter.
    ClearAllColumnFilter(usize),
    /// Update the search box text inside the column filter modal.
    ColumnFilterSearch(String),
    /// Close the column filter modal without applying (state is kept).
    CloseColumnFilterModal,
    /// Clear the hard filter on a specific column.
    ClearColumnFilter(usize),
    /// Right-click quick-filter: set this column's filter to exactly this value.
    QuickFilter(usize, String),
    /// Update the free-text global query box.
    QueryChanged(String),
    /// Switch between FilterOut and Highlight global query behaviour.
    SetMode(GlobalFilterMode),
    /// Clear every column filter and the global query.
    ClearAllFilters,
    /// Jump to the next highlighted row (Highlight mode).
    NextHighlight,
    /// Jump to the previous highlighted row (Highlight mode).
    PrevHighlight,
}

impl From<ColumnFilterAction> for TableFilterAction {
    fn from(a: ColumnFilterAction) -> Self {
        match a {
            ColumnFilterAction::ToggleColumnFilterValue(c, v) => {
                TableFilterAction::ToggleColumnFilterValue(c, v)
            }
            ColumnFilterAction::SelectAllColumnFilter(c) => {
                TableFilterAction::SelectAllColumnFilter(c)
            }
            ColumnFilterAction::ClearAllColumnFilter(c) => {
                TableFilterAction::ClearAllColumnFilter(c)
            }
            ColumnFilterAction::CloseColumnFilterModal => TableFilterAction::CloseColumnFilterModal,
            ColumnFilterAction::ColumnFilterSearch(q) => TableFilterAction::ColumnFilterSearch(q),
            ColumnFilterAction::SetMode(m) => TableFilterAction::SetMode(m),
            ColumnFilterAction::QueryChanged(q) => TableFilterAction::QueryChanged(q),
            ColumnFilterAction::ClearAllFilters => TableFilterAction::ClearAllFilters,
            ColumnFilterAction::NextHighlight => TableFilterAction::NextHighlight,
            ColumnFilterAction::PrevHighlight => TableFilterAction::PrevHighlight,
        }
    }
}

// ── Map preview messages ───────────────────────────────────────────────────

/// Async map preview load completed (after `.map` file parse + tileset decode).
#[derive(Clone)]
pub struct MapPreviewLoaded {
    pub map_data: std::sync::Arc<dispel_core::map::MapData>,
    pub diagonal: i32,
    pub map_stem: String,
}

impl std::fmt::Debug for MapPreviewLoaded {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MapPreviewLoaded")
            .field("diagonal", &self.diagonal)
            .field("map_stem", &self.map_stem)
            .finish_non_exhaustive()
    }
}

/// Decoded tile pixel data ready from async tileset decode.
#[derive(Clone)]
pub struct MapPreviewTiles {
    pub gtl: std::collections::HashMap<i32, iced::widget::image::Handle>,
    pub btl: std::collections::HashMap<i32, iced::widget::image::Handle>,
    /// Decoded internal sprites (thrones, decor, etc.) from the .map file.
    pub internal_sprites: Vec<crate::components::map_render::InternalSpriteHandle>,
}

impl std::fmt::Debug for MapPreviewTiles {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MapPreviewTiles")
            .field("gtl_len", &self.gtl.len())
            .field("btl_len", &self.btl.len())
            .field("internal_sprite_count", &self.internal_sprites.len())
            .finish()
    }
}

/// Decoded entity sprites ready from async sprite loading.
#[derive(Clone)]
pub struct PreviewSpritesLoaded {
    pub sprites: Vec<Option<crate::components::map_render::EntitySpriteHandle>>,
}

impl std::fmt::Debug for PreviewSpritesLoaded {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PreviewSpritesLoaded")
            .field("sprite_count", &self.sprites.len())
            .finish()
    }
}

/// Data returned after a successful save file load.
#[derive(Debug, Clone)]
pub struct SaveFileLoaded {
    pub save_file: dispel_core::references::save_file::SaveFile,
    /// Map ID → display name lookup from AllMap.ini (empty if unavailable).
    pub map_names: HashMap<u32, String>,
}
