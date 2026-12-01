use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Default)]
pub enum TileExportFormat {
    /// One PNG file per tile, written into a subdirectory.
    #[default]
    SeparateTiles,
    /// All tiles packed into a single atlas PNG.
    Atlas,
}

#[derive(Debug, Clone)]
pub enum TilesetEditorMessage {
    SetZoom(f32),
    // ── Export dialog ────────────────────────────────────────────────────────
    ShowExportDialog,
    CloseExportDialog,
    SetExportFormat(TileExportFormat),
    ChooseExportDir,
    /// Folder selection result, tagged with the tab that opened the dialog.
    ExportDirChosen(usize, Option<PathBuf>),
    ExportConfirm,
    /// Export result, tagged with the tab that issued the export.
    ExportDone(usize, Result<String, String>),
}
