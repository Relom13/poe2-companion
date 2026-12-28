use tauri::{AppHandle, State};
use tauri_plugin_opener::OpenerExt;

use super::AppState;
use crate::ggg_client::{
    EconomyPriceHint, MetadataStatus, RateLimitSnapshot, TradeSearchRequest, TradeSearchResponse,
};
use crate::valuation::{CorruptedJackpotInspection, CurrencyRates};

#[tauri::command]
pub async fn get_metadata_status(state: State<'_, AppState>) -> Result<MetadataStatus, String> {
    Ok(state.trade_client.get_metadata_status().await)
}

#[tauri::command]
pub async fn refresh_trade_metadata(state: State<'_, AppState>) -> Result<MetadataStatus, String> {
    state
        .trade_client
        .refresh_metadata()
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn get_rate_limit_status(state: State<'_, AppState>) -> Result<RateLimitSnapshot, String> {
    Ok(state.trade_client.rate_limit_snapshot().await)
}

#[tauri::command]
pub async fn search_trade_price(
    state: State<'_, AppState>,
    request: TradeSearchRequest,
) -> Result<TradeSearchResponse, String> {
    state
        .trade_client
        .search_and_fetch(request)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn inspect_corrupted_jackpots(
    state: State<'_, AppState>,
    league: String,
    item_name: String,
    item_class: String,
    base_type: String,
    status_option: String,
) -> Result<CorruptedJackpotInspection, String> {
    state
        .trade_client
        .inspect_corrupted_jackpots(league, item_name, item_class, base_type, status_option)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn get_currency_rates(state: State<'_, AppState>) -> Result<CurrencyRates, String> {
    Ok(state.trade_client.get_currency_rates().await)
}

#[tauri::command]
pub async fn set_currency_rates(
    state: State<'_, AppState>,
    rates: CurrencyRates,
) -> Result<CurrencyRates, String> {
    state.trade_client.set_currency_rates(rates).await
}

#[tauri::command]
pub async fn refresh_currency_rates(
    state: State<'_, AppState>,
    league: String,
) -> Result<CurrencyRates, String> {
    state.trade_client.refresh_currency_rates(&league).await
}

#[tauri::command]
pub async fn lookup_economy_price(
    state: State<'_, AppState>,
    league: String,
    item_name: String,
    base_type: String,
) -> Result<Option<EconomyPriceHint>, String> {
    Ok(state
        .trade_client
        .lookup_economy_price(&league, &item_name, &base_type)
        .await)
}

#[tauri::command]
pub async fn open_official_trade_url(app: AppHandle, url: String) -> Result<(), String> {
    if !url.starts_with("https://www.pathofexile.com/trade2/") {
        return Err("Refusing to open non-official URL.".to_string());
    }
    app.opener()
        .open_url(url, None::<&str>)
        .map_err(|e| e.to_string())
}
