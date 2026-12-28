use std::path::{Path, PathBuf};

use super::config::AppConfig;
use crate::parser::ParsedItem;

pub const MAX_HISTORY_ITEMS: usize = 25;

pub fn history_path() -> PathBuf {
    AppConfig::config_dir().join("item_history.json")
}

/// Inserts an item at the front of the history list, deduplicating by `id`
/// and enforcing `MAX_HISTORY_ITEMS`.
pub fn push_history_item(history: &mut Vec<ParsedItem>, item: ParsedItem) {
    history.retain(|existing| existing.id != item.id);
    history.insert(0, item);
    history.truncate(MAX_HISTORY_ITEMS);
}

pub fn load_history_from(path: &Path) -> Vec<ParsedItem> {
    let Ok(raw) = std::fs::read_to_string(path) else {
        return Vec::new();
    };
    if raw.trim().is_empty() {
        return Vec::new();
    }
    match serde_json::from_str::<Vec<ParsedItem>>(&raw) {
        Ok(mut items) => {
            items.truncate(MAX_HISTORY_ITEMS);
            items
        }
        Err(_) => Vec::new(),
    }
}

pub fn load_history() -> Vec<ParsedItem> {
    load_history_from(&history_path())
}

pub fn save_history_to(path: &Path, items: &[ParsedItem]) -> Result<(), std::io::Error> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let slice = if items.len() > MAX_HISTORY_ITEMS {
        &items[..MAX_HISTORY_ITEMS]
    } else {
        items
    };
    let json = serde_json::to_string(slice)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
    let tmp_path = path.with_extension("json.tmp");
    std::fs::write(&tmp_path, &json)?;
    if std::fs::rename(&tmp_path, path).is_err() {
        // Fallback for Windows when target file is temporarily locked or rename fails.
        std::fs::write(path, &json)?;
        let _ = std::fs::remove_file(&tmp_path);
    }
    Ok(())
}

pub fn save_history(items: &[ParsedItem]) -> Result<(), std::io::Error> {
    save_history_to(&history_path(), items)
}

pub fn clear_history_file_at(path: &Path) -> Result<(), std::io::Error> {
    if path.exists() {
        std::fs::remove_file(path)?;
    }
    Ok(())
}

pub fn clear_history_file() -> Result<(), std::io::Error> {
    clear_history_file_at(&history_path())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::parse_poe2_item;

    fn sample_item(name: &str, ilvl: u32) -> ParsedItem {
        let raw = format!(
            "Item Class: Rings\nRarity: Rare\n{name}\nBreach Ring\n--------\nItem Level: {ilvl}\n--------\n+40 to maximum Life\n"
        );
        parse_poe2_item(&raw).expect("sample ring should parse")
    }

    #[test]
    fn push_deduplicates_and_caps_at_max() {
        let mut hist = Vec::new();
        for i in 0..30 {
            push_history_item(&mut hist, sample_item(&format!("Ring {i}"), 80));
        }
        assert_eq!(hist.len(), MAX_HISTORY_ITEMS);
        assert_eq!(hist[0].name, "Ring 29");

        // Re-inserting an existing item moves it to front without duplicating.
        let dup = hist[10].clone();
        let dup_name = dup.name.clone();
        push_history_item(&mut hist, dup);
        assert_eq!(hist.len(), MAX_HISTORY_ITEMS);
        assert_eq!(hist[0].name, dup_name);
        assert_eq!(hist.iter().filter(|i| i.name == dup_name).count(), 1);
    }

    #[test]
    fn save_load_and_clear_roundtrip() {
        let dir = std::env::temp_dir().join(format!(
            "poe2_companion_history_test_{}",
            std::process::id()
        ));
        let path = dir.join("item_history.json");
        let _ = std::fs::remove_dir_all(&dir);

        assert!(load_history_from(&path).is_empty());

        let mut hist = Vec::new();
        push_history_item(&mut hist, sample_item("Alpha Band", 82));
        push_history_item(&mut hist, sample_item("Beta Loop", 84));
        save_history_to(&path, &hist).expect("save should succeed");

        let loaded = load_history_from(&path);
        assert_eq!(loaded.len(), 2);
        assert_eq!(loaded[0].name, "Beta Loop");
        assert_eq!(loaded[1].name, "Alpha Band");

        clear_history_file_at(&path).expect("clear should succeed");
        assert!(!path.exists());
        assert!(load_history_from(&path).is_empty());

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn corrupt_history_file_returns_empty() {
        let dir = std::env::temp_dir().join(format!(
            "poe2_companion_history_corrupt_{}",
            std::process::id()
        ));
        let path = dir.join("item_history.json");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(&path, "{not valid json").unwrap();

        assert!(load_history_from(&path).is_empty());

        let _ = std::fs::remove_dir_all(&dir);
    }
}
