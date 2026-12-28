use std::fs::{File, OpenOptions};
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use tauri::{AppHandle, Emitter};
use tokio::sync::RwLock;

use crate::core::config::AppConfig;

use super::campaign::{infer_act_for_zone, match_milestones_for_zone};
use super::models::ZoneTrackerState;

pub const EVENT_ZONE_CHANGED: &str = "poe2://zone-changed";

/// Opens a PoE 2 log file strictly in shared read-only mode
/// (`FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE`) so the game client
/// is never blocked from writing, rotating, or deleting `Client.txt`.
pub fn open_shared_readonly(path: &Path) -> std::io::Result<File> {
    let mut opts = OpenOptions::new();
    opts.read(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        // FILE_SHARE_READ (1) | FILE_SHARE_WRITE (2) | FILE_SHARE_DELETE (4)
        opts.share_mode(0x7);
    }
    opts.open(path)
}

/// Checks common Windows installation paths for PoE 2 `Client.txt` / `LatestClient.txt`
/// using pure filesystem existence checks (zero process or registry inspection).
pub fn detect_poe2_client_log() -> Option<String> {
    let candidates = [
        r"C:\Program Files (x86)\Steam\steamapps\common\Path of Exile 2\logs\LatestClient.txt",
        r"C:\Program Files (x86)\Steam\steamapps\common\Path of Exile 2\logs\Client.txt",
        r"D:\SteamLibrary\steamapps\common\Path of Exile 2\logs\LatestClient.txt",
        r"D:\SteamLibrary\steamapps\common\Path of Exile 2\logs\Client.txt",
        r"E:\SteamLibrary\steamapps\common\Path of Exile 2\logs\LatestClient.txt",
        r"E:\SteamLibrary\steamapps\common\Path of Exile 2\logs\Client.txt",
        r"C:\Program Files (x86)\Grinding Gear Games\Path of Exile 2\logs\LatestClient.txt",
        r"C:\Program Files (x86)\Grinding Gear Games\Path of Exile 2\logs\Client.txt",
        r"C:\Program Files\Grinding Gear Games\Path of Exile 2\logs\LatestClient.txt",
        r"C:\Program Files\Grinding Gear Games\Path of Exile 2\logs\Client.txt",
    ];
    for candidate in candidates {
        if Path::new(candidate).is_file() {
            return Some(candidate.to_string());
        }
    }
    None
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LogEvent {
    EnteredZone(String),
    LevelUp {
        character: String,
        level: u32,
    },
}

/// Parses a single English PoE 2 `Client.txt` line into a zone or level-up event.
pub fn parse_client_log_line(line: &str) -> Option<LogEvent> {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return None;
    }

    // Example:
    // 2026/01/12 18:22:04 12345678 cff94599 [INFO Client 1234] : You have entered Freythorn.
    if let Some(idx) = trimmed.find("You have entered ") {
        let rest = &trimmed[idx + "You have entered ".len()..];
        let zone = rest.trim().trim_end_matches('.').trim();
        if !zone.is_empty() {
            return Some(LogEvent::EnteredZone(zone.to_string()));
        }
    }

    // Example:
    // ... : RangerName (Deadeye) is now level 42
    if let Some(idx) = trimmed.find(" is now level ") {
        let before = &trimmed[..idx];
        let after = &trimmed[idx + " is now level ".len()..];
        let level_digits: String = after.chars().take_while(|c| c.is_ascii_digit()).collect();
        if let Ok(level) = level_digits.parse::<u32>() {
            let char_segment = before
                .rsplit("] :")
                .next()
                .or_else(|| before.rsplit(':').next())
                .unwrap_or(before)
                .trim();
            let character = char_segment
                .split('(')
                .next()
                .unwrap_or(char_segment)
                .trim()
                .to_string();
            if !character.is_empty() {
                return Some(LogEvent::LevelUp { character, level });
            }
        }
    }

    None
}

/// Applies a parsed log event to `ZoneTrackerState`, returning `true` if state changed.
pub fn apply_log_event(state: &mut ZoneTrackerState, ev: LogEvent) -> bool {
    match ev {
        LogEvent::EnteredZone(zone) => {
            let act_info = infer_act_for_zone(&zone);
            let milestones = match_milestones_for_zone(&zone);
            let changed = state.current_zone.as_deref() != Some(zone.as_str());
            state.current_zone = Some(zone);
            state.current_act = act_info.as_ref().map(|(a, _)| *a);
            state.current_act_label = act_info.map(|(_, l)| l);
            state.matching_milestones = milestones;
            state.last_event_at = Some(chrono::Utc::now().to_rfc3339());
            state.error = None;
            changed
        }
        LogEvent::LevelUp { character, level } => {
            let changed = state.character_level != Some(level)
                || state.character_name.as_deref() != Some(character.as_str());
            state.character_name = Some(character);
            state.character_level = Some(level);
            state.last_event_at = Some(chrono::Utc::now().to_rfc3339());
            state.error = None;
            changed
        }
    }
}

/// Reads the last `max_tail_bytes` of an existing log file on attach to seed the
/// current zone without scanning multi-gigabyte logs.
fn seed_from_log_tail(path: &Path, max_tail_bytes: u64) -> std::io::Result<(u64, Vec<LogEvent>)> {
    let mut file = open_shared_readonly(path)?;
    let len = file.metadata()?.len();
    let start = len.saturating_sub(max_tail_bytes);
    file.seek(SeekFrom::Start(start))?;
    let mut buf = Vec::new();
    file.read_to_end(&mut buf)?;
    let text = String::from_utf8_lossy(&buf);
    let mut events = Vec::new();
    for line in text.lines() {
        if let Some(ev) = parse_client_log_line(line) {
            events.push(ev);
        }
    }
    Ok((len, events))
}

fn read_new_bytes(path: &Path, offset: u64) -> std::io::Result<(u64, Vec<LogEvent>)> {
    let mut file = open_shared_readonly(path)?;
    let len = file.metadata()?.len();
    let start = if len < offset { 0 } else { offset };
    if len == start {
        return Ok((len, Vec::new()));
    }
    file.seek(SeekFrom::Start(start))?;
    let mut buf = Vec::new();
    file.read_to_end(&mut buf)?;
    let text = String::from_utf8_lossy(&buf);
    let mut events = Vec::new();
    for line in text.lines() {
        if let Some(ev) = parse_client_log_line(line) {
            events.push(ev);
        }
    }
    Ok((len, events))
}

/// Spawns a passive background watcher for PoE 2 `Client.txt` / `LatestClient.txt`.
/// Completely idle when disabled or when no path is configured.
pub fn spawn_client_log_watcher(
    app: AppHandle,
    config: Arc<RwLock<AppConfig>>,
    zone_state: Arc<RwLock<ZoneTrackerState>>,
) {
    tauri::async_runtime::spawn(async move {
        let mut active_path: Option<PathBuf> = None;
        let mut file_offset: u64 = 0;
        let mut ticker = tokio::time::interval(Duration::from_millis(1000));

        loop {
            ticker.tick().await;
            let (enabled, cfg_path) = {
                let cfg = config.read().await;
                (cfg.client_log_enabled, cfg.client_log_path.trim().to_string())
            };

            if !enabled || cfg_path.is_empty() {
                if active_path.is_some() {
                    active_path = None;
                    file_offset = 0;
                    let snapshot = {
                        let mut zs = zone_state.write().await;
                        zs.watching = false;
                        zs.error = None;
                        zs.clone()
                    };
                    let _ = app.emit(EVENT_ZONE_CHANGED, &snapshot);
                }
                continue;
            }

            let target = PathBuf::from(&cfg_path);
            let path_changed = active_path.as_ref() != Some(&target);

            if path_changed {
                let target_clone = target.clone();
                let seed_res = tokio::task::spawn_blocking(move || {
                    seed_from_log_tail(&target_clone, 64 * 1024)
                })
                .await;

                match seed_res {
                    Ok(Ok((len, events))) => {
                        active_path = Some(target);
                        file_offset = len;
                        let snapshot = {
                            let mut zs = zone_state.write().await;
                            zs.watching = true;
                            zs.log_path = Some(cfg_path);
                            zs.error = None;
                            for ev in events {
                                apply_log_event(&mut zs, ev);
                            }
                            zs.clone()
                        };
                        let _ = app.emit(EVENT_ZONE_CHANGED, &snapshot);
                    }
                    Ok(Err(err)) => {
                        let snapshot = {
                            let mut zs = zone_state.write().await;
                            zs.watching = false;
                            zs.log_path = Some(cfg_path);
                            zs.error = Some(format!("Cannot read log file: {err}"));
                            zs.clone()
                        };
                        let _ = app.emit(EVENT_ZONE_CHANGED, &snapshot);
                    }
                    Err(_) => {}
                }
                continue;
            }

            let target_clone = target.clone();
            let offset_copy = file_offset;
            let poll_res = tokio::task::spawn_blocking(move || {
                read_new_bytes(&target_clone, offset_copy)
            })
            .await;

            if let Ok(Ok((new_len, events))) = poll_res {
                file_offset = new_len;
                if !events.is_empty() {
                    let mut changed = false;
                    let snapshot = {
                        let mut zs = zone_state.write().await;
                        zs.watching = true;
                        zs.error = None;
                        for ev in events {
                            if apply_log_event(&mut zs, ev) {
                                changed = true;
                            }
                        }
                        zs.clone()
                    };
                    if changed {
                        let _ = app.emit(EVENT_ZONE_CHANGED, &snapshot);
                    }
                }
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_zone_and_level_lines() {
        let zone_line = "2026/02/10 20:15:11 9823412 cff94599 [INFO Client 9412] : You have entered Freythorn.";
        assert_eq!(
            parse_client_log_line(zone_line),
            Some(LogEvent::EnteredZone("Freythorn".to_string()))
        );

        let level_line = "2026/02/10 20:18:02 9829999 cff94599 [INFO Client 9412] : WindRunner (Deadeye) is now level 34";
        assert_eq!(
            parse_client_log_line(level_line),
            Some(LogEvent::LevelUp {
                character: "WindRunner".to_string(),
                level: 34,
            })
        );

        assert_eq!(parse_client_log_line("[INFO Client 1] Random noise"), None);
    }

    #[test]
    fn tails_appended_log_lines_shared_readonly() {
        let dir = std::env::temp_dir().join(format!(
            "poe2_companion_client_log_test_{}",
            std::process::id()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("LatestClient.txt");

        std::fs::write(
            &path,
            "2026/02/10 20:00:00 1 2 [INFO Client 1] : You have entered Clearfell.\n",
        )
        .unwrap();

        let (offset, initial) = seed_from_log_tail(&path, 4096).unwrap();
        assert_eq!(initial.len(), 1);
        assert_eq!(initial[0], LogEvent::EnteredZone("Clearfell".to_string()));

        // Append a new zone while simulating PoE 2 writing
        use std::io::Write;
        let mut writer = OpenOptions::new().append(true).open(&path).unwrap();
        writeln!(
            writer,
            "2026/02/10 20:05:00 1 2 [INFO Client 1] : You have entered The Azak Bog."
        )
        .unwrap();
        writer.flush().unwrap();

        let (_new_offset, delta) = read_new_bytes(&path, offset).unwrap();
        assert_eq!(delta.len(), 1);
        assert_eq!(delta[0], LogEvent::EnteredZone("The Azak Bog".to_string()));

        let _ = std::fs::remove_dir_all(&dir);
    }
}
