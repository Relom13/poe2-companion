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
    tauri::async_runtime::spawn(async move {
        let mut last_hash: u64 = 0;

        // Seed last_hash with current clipboard text so startup does not trigger on stale text.
        if let Ok(mut cb) = Clipboard::new() {
            if let Ok(text) = cb.get_text() {
                last_hash = hash_str(&text);
            }
        }

        let mut ticker = tokio::time::interval(Duration::from_millis(280));
        loop {
            ticker.tick().await;
            if !enabled.load(Ordering::Relaxed) {
                continue;
            }

            let text = match tokio::task::spawn_blocking(|| {
                Clipboard::new().ok().and_then(|mut cb| cb.get_text().ok())
            })
            .await
            {
                Ok(Some(t)) => t,
                _ => continue,
            };

            let current_hash = hash_str(&text);
            if current_hash == last_hash {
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

            // Offline stat matching + smart valuation against cached Trade2 dictionary & economy (0 network traffic).
            let dict = trade_client.stat_dictionary().await;
            dict.enrich_item(&mut item);
            let cfg = config.read().await.clone();
            let (rates, snap) = trade_client.cached_economy_context(&cfg.league).await;
            crate::valuation::analyze_item_with_economy(
                &mut item,
                &dict,
                Some(&rates),
                snap.as_ref(),
            );

            let snapshot = {
                let mut hist = history.write().await;
                push_history_item(&mut hist, item.clone());
                hist.clone()
            };
            if let Err(err) = save_history(&snapshot) {
                eprintln!("[history] failed to persist item history: {err}");
            }

            let _ = app.emit(EVENT_ITEM_PARSED, &item);

            if cfg.auto_show_overlay_on_copy
                && matches!(cfg.display_mode, DisplayMode::Overlay | DisplayMode::Dual)
            {
                if let Some(overlay) = app.get_webview_window("overlay") {
                    let _ = show_overlay_non_focusing(&overlay);
                }
            }
        }
    });
}
