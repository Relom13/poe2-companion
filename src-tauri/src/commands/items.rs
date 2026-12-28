use tauri::{AppHandle, Emitter, State};

use super::AppState;
use crate::core::clipboard_watcher::EVENT_ITEM_PARSED;
use crate::core::history::{clear_history_file, push_history_item, save_history};
use crate::parser::{parse_poe2_item, ParsedItem};
use crate::valuation;

#[tauri::command]
pub async fn parse_item_text(
    app: AppHandle,
    state: State<'_, AppState>,
    raw_text: String,
    emit_event: bool,
) -> Result<ParsedItem, String> {
    let mut item = parse_poe2_item(&raw_text)
        .ok_or_else(|| "Text is not a valid PoE 2 item copy.".to_string())?;
    let dict = state.trade_client.stat_dictionary().await;
    dict.enrich_item(&mut item);
    let league = state.config.read().await.league.clone();
    let (rates, snap) = state.trade_client.cached_economy_context(&league).await;
    valuation::analyze_item_with_economy(&mut item, &dict, Some(&rates), snap.as_ref());

    let snapshot = {
        let mut hist = state.history.write().await;
        push_history_item(&mut hist, item.clone());
        hist.clone()
    };
    if let Err(err) = save_history(&snapshot) {
        eprintln!("[history] failed to persist item history: {err}");
    }

    if emit_event {
        let _ = app.emit(EVENT_ITEM_PARSED, &item);
    }
    Ok(item)
}

#[tauri::command]
pub async fn get_history(state: State<'_, AppState>) -> Result<Vec<ParsedItem>, String> {
    Ok(state.history.read().await.clone())
}

#[tauri::command]
pub async fn clear_history(state: State<'_, AppState>) -> Result<(), String> {
    state.history.write().await.clear();
    if let Err(err) = clear_history_file() {
        eprintln!("[history] failed to remove item history file: {err}");
    }
    Ok(())
}
