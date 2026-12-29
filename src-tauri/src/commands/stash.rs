use std::path::PathBuf;

use tauri::State;

use super::AppState;
use crate::core::config::AppConfig;
use crate::ggg_client::oauth::{
    disconnect_oauth, fetch_private_stash_tabs, load_oauth_status, start_oauth_pkce_flow,
    OAuthStashTabSummary, OAuthStatus,
};
use crate::ggg_client::trade2::StashPriceFilter;
use crate::valuation::StashValuationResponse;

fn saved_stash_path() -> PathBuf {
    AppConfig::config_dir().join("stash_valuation_state.json")
}

#[tauri::command]
pub async fn scan_public_stash(
    state: State<'_, AppState>,
    league: String,
    account_name: String,
    max_items: Option<usize>,
    price_filter: Option<StashPriceFilter>,
) -> Result<StashValuationResponse, String> {
    state
        .trade_client
        .scan_public_stash(
            league,
            account_name,
            max_items.unwrap_or(40),
            price_filter,
        )
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn load_stash_valuation_state() -> Result<Option<serde_json::Value>, String> {
    let path = saved_stash_path();
    if !path.exists() {
        return Ok(None);
    }
    let raw = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
    if raw.trim().is_empty() {
        return Ok(None);
    }
    let value: serde_json::Value = serde_json::from_str(&raw).map_err(|e| e.to_string())?;
    Ok(Some(value))
}

#[tauri::command]
pub fn save_stash_valuation_state(snapshot: serde_json::Value) -> Result<(), String> {
    let dir = AppConfig::config_dir();
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let path = saved_stash_path();
    let json = serde_json::to_string(&snapshot).map_err(|e| e.to_string())?;
    std::fs::write(path, json).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn clear_stash_valuation_state() -> Result<(), String> {
    let path = saved_stash_path();
    if path.exists() {
        std::fs::remove_file(path).map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
pub async fn get_oauth_status(state: State<'_, AppState>) -> Result<OAuthStatus, String> {
    let client_id = state.config.read().await.oauth_client_id.clone();
    Ok(load_oauth_status(&client_id))
}

#[tauri::command]
pub async fn connect_ggg_oauth(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
) -> Result<OAuthStatus, String> {
    let (client_id, contact_info) = {
        let cfg = state.config.read().await;
        (cfg.oauth_client_id.clone(), cfg.contact_info.clone())
    };
    start_oauth_pkce_flow(&client_id, &contact_info, move |url| {
        use tauri_plugin_opener::OpenerExt;
        app.opener()
            .open_url(url, None::<&str>)
            .map_err(|e| format!("Failed to open browser for GGG OAuth: {e}"))
    })
    .await
}

#[tauri::command]
pub async fn disconnect_ggg_oauth(state: State<'_, AppState>) -> Result<OAuthStatus, String> {
    disconnect_oauth()?;
    let client_id = state.config.read().await.oauth_client_id.clone();
    Ok(load_oauth_status(&client_id))
}

#[tauri::command]
pub async fn fetch_oauth_private_stash_tabs(
    league: String,
    state: State<'_, AppState>,
) -> Result<Vec<OAuthStashTabSummary>, String> {
    let (client_id, contact_info) = {
        let cfg = state.config.read().await;
        (cfg.oauth_client_id.clone(), cfg.contact_info.clone())
    };
    fetch_private_stash_tabs(&league, &client_id, &contact_info).await
}
