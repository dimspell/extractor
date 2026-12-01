use crate::components::FileTree;
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub enum SystemMessage {
    CloseRequested,
    CloseApp,
    Undo,
    Redo,
    Save,
    /// Index result tagged with the game path that requested it.
    IndexLoaded(
        String,
        Result<crate::indexation::search_index::SearchIndex, String>,
    ),
    /// Cache result tagged with the game path that requested it.
    CacheIndexationComplete(String, crate::indexation::file_index_cache::FileIndexCache),
    CacheIndexationFailed(String),
    IndexSaveRequested,
    IndexComplete,
    IndexSaveComplete,
    RebuildIndex,
    ClearWorkspace,
    BrowseSharedGamePath,
    /// Scan result tagged with the game path that requested it.
    FileTreeScanned(String, FileTree),
    FileSelected {
        field: String,
        path: Option<PathBuf>,
    },
    ShowError(String),
    DismissError,
}
