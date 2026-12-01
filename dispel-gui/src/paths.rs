//! Base directories for config and cache files.

use std::path::{Path, PathBuf};

#[derive(Clone, Debug)]
pub struct AppPaths {
    pub config_dir: PathBuf,
    pub cache_dir: PathBuf,
}

impl AppPaths {
    pub fn from_dirs() -> Self {
        Self {
            config_dir: dirs::config_dir().unwrap_or_else(|| PathBuf::from(".")),
            cache_dir: dirs::cache_dir().unwrap_or_else(|| PathBuf::from(".")),
        }
    }

    pub fn test_paths(root: &Path) -> Self {
        Self {
            config_dir: root.join("config"),
            cache_dir: root.join("cache"),
        }
    }

    pub fn workspace_path(&self) -> PathBuf {
        self.config_dir.join("dispel-gui").join("workspace.json")
    }
}
