use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use arboard::Clipboard;
use tauri::{AppHandle, Emitter, Manager};
use tokio::sync::RwLock;

use super::config::{AppConfig, DisplayMode};
use super::history::{push_history_item, save_history};
use super::window_manager::show_overlay_non_focusing;
use crate::ggg_client::Trade2Client;
use crate::parser::{is_poe2_item_text, parse_poe2_item, ParsedItem};

pub const EVENT_ITEM_PARSED: &str = "poe2://item-parsed";

#[cfg(windows)]
#[link(name = "user32")]
extern "system" {
    fn GetClipboardSequenceNumber() -> u32;
}

#[cfg(windows)]
fn current_clipboard_seq() -> Option<u32> {
    // SAFETY: GetClipboardSequenceNumber takes no arguments and only reads the OS
    // clipboard change counter. It does not open processes, read memory, or touch input.
    Some(unsafe { GetClipboardSequenceNumber() })
}

#[cfg(not(windows))]
fn current_clipboard_seq() -> Option<u32> {
    None
}

fn hash_str(s: &str) -> u64 {
    let mut hasher = DefaultHasher::new();
    s.hash(&mut hasher);
    hasher.finish()
}

/// Passive, read-only system clipboard watcher.
/// Only reacts when the user manually copies a PoE 2 item with native Ctrl+C / Ctrl+Alt+C.
/// Never writes to the clipboard, never simulates input, and ignores all non-PoE 2 text.
pub fn spawn_clipboard_watcher(
    app: AppHandle,
    enabled: Arc<AtomicBool>,
    config: Arc<RwLock<AppConfig>>,
    history: Arc<RwLock<Vec<ParsedItem>>>,
    trade_client: Arc<Trade2Client>,
) {
    const MAX_CLIPBOARD_BYTES: usize = 16_000;

    std::thread::spawn(move || {
        let mut last_seq: Option<u32> = current_clipboard_seq();
        let mut last_hash: u64 = 0;
        let mut clipboard: Option<Clipboard> = Clipboard::new().ok();

        // Seed last_seq and last_hash with current clipboard text so startup does not trigger on stale text.
        if let Some(ref mut cb) = clipboard {
            if let Ok(text) = cb.get_text() {
                if text.len() <= MAX_CLIPBOARD_BYTES {
                    last_hash = hash_str(&text);
                }
            }
        }

        loop {
            std::thread::sleep(Duration::from_millis(250));
            if !enabled.load(Ordering::Relaxed) {
                continue;
            }

            let current_seq = current_clipboard_seq();
            if current_seq.is_some() && current_seq == last_seq {
                continue;
            }

            if clipboard.is_none() {
                clipboard = Clipboard::new().ok();
            }
            let Some(ref mut cb) = clipboard else {
                continue;
            };

            let text = match cb.get_text() {
                Ok(t) => t,
                Err(_) => {
                    // Clipboard can temporarily be locked by another app; retry next tick without advancing last_seq.
                    clipboard = None;
                    continue;
                }
            };

            let has_os_seq = current_seq.is_some();
            if has_os_seq {
                last_seq = current_seq;
            }

            if text.len() > MAX_CLIPBOARD_BYTES {
                continue;
            }

            let current_hash = hash_str(&text);
            // On Windows, `GetClipboardSequenceNumber()` already guarantees a fresh OS copy
            // occurred (`current_seq != last_seq`), so re-copying the exact same item after
            // hiding the overlay MUST re-trigger the overlay instead of being skipped.
            if !has_os_seq && current_hash == last_hash {
                continue;
            }
            last_hash = current_hash;

            // Immediately ignore any non-PoE 2 clipboard content (passwords, prose, URLs).
            if !is_poe2_item_text(&text) {
                continue;
            }

            let Some(mut item) = parse_poe2_item(&text) else {
                continue;
            };

            let app_clone = app.clone();
            let config_clone = Arc::clone(&config);
            let history_clone = Arc::clone(&history);
            let trade_client_clone = Arc::clone(&trade_client);

            tauri::async_runtime::spawn(async move {
                // Offline stat matching + smart valuation against cached Trade2 dictionary & economy (0 network traffic).
                let dict = trade_client_clone.stat_dictionary().await;
                dict.enrich_item(&mut item);
                let cfg = config_clone.read().await.clone();
                let (rates, snap) = trade_client_clone.cached_economy_context(&cfg.league).await;
                crate::valuation::analyze_item_with_economy(
                    &mut item,
                    &dict,
                    Some(&rates),
                    snap.as_ref(),
                );

                let snapshot = {
                    let mut hist = history_clone.write().await;
                    push_history_item(&mut hist, item.clone());
                    hist.clone()
                };
                if let Err(err) = save_history(&snapshot) {
                    eprintln!("[history] failed to persist item history: {err}");
                }

                let _ = app_clone.emit(EVENT_ITEM_PARSED, &item);

                if cfg.auto_show_overlay_on_copy
                    && matches!(cfg.display_mode, DisplayMode::Overlay | DisplayMode::Dual)
                {
                    if let Some(overlay) = app_clone.get_webview_window("overlay") {
                        let _ = show_overlay_non_focusing(&overlay);
                    }
                }
            });
        }
    });
}
