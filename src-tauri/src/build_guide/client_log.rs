use std::fs::{File, OpenOptions};
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};
use std::time::Duration;

use regex::Regex;
use tauri::{AppHandle, Emitter, Manager};
use tokio::sync::RwLock;

use crate::core::config::{AppConfig, DisplayMode};
use crate::core::show_overlay_non_focusing;
use crate::ggg_client::Trade2Client;
use crate::session::{save_session, SessionState, EVENT_SESSION_UPDATED};

use super::campaign::{infer_act_for_zone, match_milestones_for_zone};
use super::models::{TradeWhisperEvent, ZoneTrackerState};

pub const EVENT_ZONE_CHANGED: &str = "poe2://zone-changed";
pub const EVENT_TRADE_WHISPER: &str = "poe2://trade-whisper";

const MAX_RECENT_WHISPERS: usize = 10;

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
    PlayerSlain(String),
    IncomingTradeWhisper(TradeWhisperEvent),
}

fn trade_whisper_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r#"^@From\s+(?:<[^>]+>\s+)?([^:]+?):\s+Hi,\s+I(?:'d|\s+would)\s+like\s+to\s+buy\s+your\s+(.+?)(?:\s+listed\s+for\s+([\d.,]+)\s+(.+?))?\s+in\s+([^()]+?)\s+\(stash\s+tab\s+"([^"]+)";\s*position:\s*left\s+(\d+),\s*top\s+(\d+)\)"#,
        )
        .expect("valid trade whisper regex")
    })
}

fn extract_log_timestamp(line: &str) -> String {
    // Standard PoE 2 log prefix: `2026/02/10 20:15:11 ...`
    let mut parts = line.split_whitespace();
    if let (Some(date), Some(time)) = (parts.next(), parts.next()) {
        if date.len() == 10
            && date.as_bytes().get(4) == Some(&b'/')
            && time.len() == 8
            && time.as_bytes().get(2) == Some(&b':')
        {
            return format!("{date} {time}");
        }
    }
    chrono::Utc::now().to_rfc3339()
}

fn parse_trade_whisper(full_line: &str, msg: &str) -> Option<TradeWhisperEvent> {
    let caps = trade_whisper_regex().captures(msg)?;
    let buyer = caps.get(1)?.as_str().trim().to_string();
    let item_name = caps.get(2)?.as_str().trim().to_string();
    let price_amount = caps
        .get(3)
        .map(|m| m.as_str().trim().to_string())
        .unwrap_or_default();
    let price_currency = caps
        .get(4)
        .map(|m| m.as_str().trim().to_string())
        .unwrap_or_default();
    let league = caps.get(5)?.as_str().trim().to_string();
    let stash_tab = caps.get(6)?.as_str().to_string();
    let left = caps.get(7)?.as_str().parse::<u32>().ok()?;
    let top = caps.get(8)?.as_str().parse::<u32>().ok()?;
    let received_at = extract_log_timestamp(full_line);
    let is_quad_hint = left > 12 || top > 12;

    let id = format!(
        "{}|{}|{}|{}x{}|{}",
        received_at, buyer, item_name, left, top, stash_tab
    );

    Some(TradeWhisperEvent {
        id,
        received_at,
        buyer,
        item_name,
        price_amount,
        price_currency,
        league,
        stash_tab,
        left,
        top,
        is_quad_hint,
    })
}

/// Parses a single English PoE 2 `Client.txt` line into a zone, level-up, or incoming trade whisper event.
pub fn parse_client_log_line(line: &str) -> Option<LogEvent> {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return None;
    }

    // Parse incoming `@From` trade whispers BEFORE rejecting chat messages,
    // and continue rejecting all other `#`, `@`, `%`, `$`, `&` chat lines.
    // PoE 2 uses `[INFO Client <pid>] @From ...` (and legacy `[INFO Client <pid>] : @From ...`).
    if let Some(after_bracket) = trimmed.split_once("] ").map(|(_, rest)| rest) {
        let msg = after_bracket
            .strip_prefix(": ")
            .unwrap_or(after_bracket)
            .trim_start();
        if msg.starts_with("@From ") {
            return parse_trade_whisper(trimmed, msg).map(LogEvent::IncomingTradeWhisper);
        }
        if matches!(msg.chars().next(), Some('#' | '@' | '%' | '$' | '&')) {
            return None;
        }
    }

    // PoE 2 primary zone-entry event (endgame maps, hideouts, and campaign):
    // 2026/12/31 04:16:52 6086968 4cba6a99 [INFO Client 19984] [LOADING SCREEN] (Sulphuric Caverns) Duration = 2.12315 seconds
    if let Some(idx) = trimmed.find("[LOADING SCREEN] (") {
        let rest = &trimmed[idx + "[LOADING SCREEN] (".len()..];
        if let Some(end_idx) = rest.find(") Duration") {
            let zone = rest[..end_idx].trim();
            if !zone.is_empty() && !zone.eq_ignore_ascii_case("null") {
                return Some(LogEvent::EnteredZone(zone.to_string()));
            }
        }
    }

    // Legacy / campaign chat-style zone entry:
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

    // Example:
    // ... : WindRunner has been slain.
    if let Some(idx) = trimmed.find(" has been slain.") {
        let before = &trimmed[..idx];
        let char_segment = before
            .rsplit("] :")
            .next()
            .or_else(|| before.rsplit(':').next())
            .unwrap_or(before)
            .trim();
        if !char_segment.is_empty() && !char_segment.contains(' ') {
            return Some(LogEvent::PlayerSlain(char_segment.to_string()));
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
        LogEvent::PlayerSlain(_) => false,
        LogEvent::IncomingTradeWhisper(whisper) => {
            let is_dup = state.recent_whispers.first().is_some_and(|first| {
                first.id == whisper.id
                    || (first.buyer == whisper.buyer
                        && first.item_name == whisper.item_name
                        && first.stash_tab == whisper.stash_tab
                        && first.left == whisper.left
                        && first.top == whisper.top
                        && first.received_at == whisper.received_at)
            });
            if is_dup {
                return false;
            }
            state.recent_whispers.insert(0, whisper);
            state.recent_whispers.truncate(MAX_RECENT_WHISPERS);
            state.last_event_at = Some(chrono::Utc::now().to_rfc3339());
            state.error = None;
            true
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
    // When seeking into the middle of a log file, discard the potentially truncated first line.
    let lines_iter: Box<dyn Iterator<Item = &str>> = if start > 0 {
        Box::new(text.lines().skip(1))
    } else {
        Box::new(text.lines())
    };
    let mut events = Vec::new();
    for line in lines_iter {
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
    // Only advance `file_offset` through the last newline byte so a partially written line
    // is retried cleanly on the next poll.
    let Some(last_nl) = buf.iter().rposition(|&b| b == b'\n') else {
        return Ok((start, Vec::new()));
    };
    let complete_slice = &buf[..=last_nl];
    let text = String::from_utf8_lossy(complete_slice);
    let mut events = Vec::new();
    for line in text.lines() {
        if let Some(ev) = parse_client_log_line(line) {
            events.push(ev);
        }
    }
    Ok((start + (last_nl as u64) + 1, events))
}

/// Spawns a passive background watcher for PoE 2 `Client.txt` / `LatestClient.txt`.
/// Completely idle when disabled or when no path is configured.
pub fn spawn_client_log_watcher(
    app: AppHandle,
    config: Arc<RwLock<AppConfig>>,
    zone_state: Arc<RwLock<ZoneTrackerState>>,
    session_state: Arc<RwLock<SessionState>>,
    trade_client: Arc<Trade2Client>,
) {
    tauri::async_runtime::spawn(async move {
        let mut active_path: Option<PathBuf> = None;
        let mut file_offset: u64 = 0;
        let mut ticker = tokio::time::interval(Duration::from_millis(1000));

        loop {
            ticker.tick().await;
            let (enabled, cfg_path, auto_show_whisper, display_mode) = {
                let cfg = config.read().await;
                (
                    cfg.client_log_enabled,
                    cfg.client_log_path.trim().to_string(),
                    cfg.auto_show_overlay_on_whisper,
                    cfg.display_mode.clone(),
                )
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
                        let mut last_zone: Option<String> = None;
                        let snapshot = {
                            let mut zs = zone_state.write().await;
                            zs.watching = true;
                            zs.log_path = Some(cfg_path);
                            zs.error = None;
                            for ev in events {
                                if let LogEvent::EnteredZone(ref z) = ev {
                                    last_zone = Some(z.clone());
                                }
                                apply_log_event(&mut zs, ev);
                            }
                            zs.clone()
                        };
                        let _ = app.emit(EVENT_ZONE_CHANGED, &snapshot);

                        if let Some(zone) = last_zone {
                            let mut sess = session_state.write().await;
                            if sess.current_run.is_none() {
                                sess.record_zone_entry(zone, chrono::Utc::now().to_rfc3339());
                                let s_snap = sess.clone();
                                drop(sess);
                                let _ = save_session(&s_snap);
                                let _ = app.emit(EVENT_SESSION_UPDATED, &s_snap);
                            }
                        }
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
                    let mut new_whispers: Vec<TradeWhisperEvent> = Vec::new();
                    let snapshot = {
                        let mut zs = zone_state.write().await;
                        zs.watching = true;
                        zs.error = None;
                        for ev in &events {
                            let whisper_copy = match ev {
                                LogEvent::IncomingTradeWhisper(w) => Some(w.clone()),
                                _ => None,
                            };
                            if apply_log_event(&mut zs, ev.clone()) {
                                changed = true;
                                if let Some(w) = whisper_copy {
                                    new_whispers.push(w);
                                }
                            }
                        }
                        zs.clone()
                    };
                    if changed {
                        let _ = app.emit(EVENT_ZONE_CHANGED, &snapshot);
                    }
                    for whisper in &new_whispers {
                        let _ = app.emit(EVENT_TRADE_WHISPER, whisper);
                    }
                    if !new_whispers.is_empty()
                        && auto_show_whisper
                        && matches!(display_mode, DisplayMode::Overlay | DisplayMode::Dual)
                    {
                        if let Some(overlay) = app.get_webview_window("overlay") {
                            let _ = show_overlay_non_focusing(&overlay);
                        }
                    }

                    // Update passive Session & Sales tracker from live log events.
                    let rates = trade_client.get_currency_rates().await;
                    let now_rfc3339 = chrono::Utc::now().to_rfc3339();
                    let mut session_changed = false;
                    let session_snapshot = {
                        let mut sess = session_state.write().await;
                        for ev in events {
                            match ev {
                                LogEvent::EnteredZone(zone) => {
                                    if sess.record_zone_entry(zone, now_rfc3339.clone()) {
                                        session_changed = true;
                                    }
                                }
                                LogEvent::LevelUp { .. } => {
                                    if sess.record_level_up() {
                                        session_changed = true;
                                    }
                                }
                                LogEvent::PlayerSlain(_) => {
                                    if sess.record_death() {
                                        session_changed = true;
                                    }
                                }
                                LogEvent::IncomingTradeWhisper(w) => {
                                    if sess.record_whisper(&w, &rates) {
                                        session_changed = true;
                                    }
                                }
                            }
                        }
                        sess.clone()
                    };
                    if session_changed {
                        let _ = save_session(&session_snapshot);
                        let _ = app.emit(EVENT_SESSION_UPDATED, &session_snapshot);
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

        let poe2_map_line = "2026/12/31 04:16:52 6086968 4cba6a99 [INFO Client 19984] [LOADING SCREEN] (Sulphuric Caverns) Duration = 2.12315 seconds";
        assert_eq!(
            parse_client_log_line(poe2_map_line),
            Some(LogEvent::EnteredZone("Sulphuric Caverns".to_string()))
        );

        let poe2_ho_line = "2026/12/31 04:44:08 7723203 4cba6a99 [INFO Client 19984] [LOADING SCREEN] (The Dreadnought Hideout) Duration = 1.84193 seconds";
        assert_eq!(
            parse_client_log_line(poe2_ho_line),
            Some(LogEvent::EnteredZone("The Dreadnought Hideout".to_string()))
        );

        let poe2_whisper_line = r#"2026/12/31 04:45:10 7785000 3ef23181 [INFO Client 19984] @From BuyerName: Hi, I would like to buy your Headhunter Heavy Belt listed for 2 divine in Conquerors of Wraeclast (stash tab "Sell"; position: left 3, top 4)"#;
        assert!(matches!(
            parse_client_log_line(poe2_whisper_line),
            Some(LogEvent::IncomingTradeWhisper(_))
        ));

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

    #[test]
    fn parses_standard_12x12_trade_whisper_with_guild_tag() {
        let line = r#"2026/02/10 21:04:12 123456 cff94599 [INFO Client 9412] : @From <GUILD> ExileBuyer: Hi, I would like to buy your Headhunter Heavy Belt listed for 120 Divine Orb in Standard (stash tab "Dump 1"; position: left 4, top 7)"#;
        let ev = parse_client_log_line(line).expect("expected trade whisper event");
        match ev {
            LogEvent::IncomingTradeWhisper(w) => {
                assert_eq!(w.received_at, "2026/02/10 21:04:12");
                assert_eq!(w.buyer, "ExileBuyer");
                assert_eq!(w.item_name, "Headhunter Heavy Belt");
                assert_eq!(w.price_amount, "120");
                assert_eq!(w.price_currency, "Divine Orb");
                assert_eq!(w.league, "Standard");
                assert_eq!(w.stash_tab, "Dump 1");
                assert_eq!(w.left, 4);
                assert_eq!(w.top, 7);
                assert!(!w.is_quad_hint);
            }
            other => panic!("unexpected event: {other:?}"),
        }
    }

    #[test]
    fn parses_quad_stash_trade_whisper_and_sets_quad_hint() {
        let line = r#"2026/02/10 21:10:00 123999 cff94599 [INFO Client 9412] : @From QuadBuyer: Hi, I'd like to buy your Sapphire Ring listed for 15 Exalted Orb in Dawn of the Hunt (stash tab "Quad Sales"; position: left 18, top 22)"#;
        let ev = parse_client_log_line(line).expect("expected quad trade whisper");
        match ev {
            LogEvent::IncomingTradeWhisper(w) => {
                assert_eq!(w.buyer, "QuadBuyer");
                assert_eq!(w.item_name, "Sapphire Ring");
                assert_eq!(w.price_amount, "15");
                assert_eq!(w.price_currency, "Exalted Orb");
                assert_eq!(w.league, "Dawn of the Hunt");
                assert_eq!(w.stash_tab, "Quad Sales");
                assert_eq!(w.left, 18);
                assert_eq!(w.top, 22);
                assert!(w.is_quad_hint);
            }
            other => panic!("unexpected event: {other:?}"),
        }
    }

    #[test]
    fn rejects_non_trade_from_whisper_and_outgoing_to_whisper() {
        let normal_from = "2026/02/10 21:12:00 124000 cff94599 [INFO Client 9412] : @From SomeFriend: hey want to run a map?";
        assert_eq!(parse_client_log_line(normal_from), None);

        let outgoing_to = r#"2026/02/10 21:13:00 124001 cff94599 [INFO Client 9412] : @To SellerName: Hi, I would like to buy your Ingenuity Utility Belt listed for 40 Divine Orb in Standard (stash tab "Uniques"; position: left 3, top 5)"#;
        assert_eq!(parse_client_log_line(outgoing_to), None);
    }
}
