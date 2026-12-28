use std::path::{Path, PathBuf};

use crate::core::config::AppConfig;

use super::models::BuildLibraryState;

pub fn library_path() -> PathBuf {
    AppConfig::config_dir().join("build_guides.json")
}

pub fn load_library_from(path: &Path) -> BuildLibraryState {
    let Ok(raw) = std::fs::read_to_string(path) else {
        return BuildLibraryState::default();
    };
    if raw.trim().is_empty() {
        return BuildLibraryState::default();
    }
    serde_json::from_str(&raw).unwrap_or_default()
}

pub fn load_library() -> BuildLibraryState {
    load_library_from(&library_path())
}

pub fn save_library_to(path: &Path, state: &BuildLibraryState) -> Result<(), std::io::Error> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let json = serde_json::to_string_pretty(state)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, &json)?;
    if std::fs::rename(&tmp, path).is_err() {
        std::fs::write(path, &json)?;
        let _ = std::fs::remove_file(&tmp);
    }
    Ok(())
}

pub fn save_library(state: &BuildLibraryState) -> Result<(), std::io::Error> {
    save_library_to(&library_path(), state)
}
