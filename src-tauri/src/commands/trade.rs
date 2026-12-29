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

pub fn validate_external_https_url(url: &str) -> Result<&str, String> {
    let trimmed = url.trim();
    let Some(after_scheme) = trimmed.strip_prefix("https://") else {
        return Err("Refusing to open non-HTTPS URL.".to_string());
    };
    if trimmed.chars().any(|c| c.is_control() || c.is_whitespace()) {
        return Err("Refusing to open malformed URL.".to_string());
    }
    let host = after_scheme.split(['/', '?', '#']).next().unwrap_or("");
    if host.is_empty() || !host.contains('.') {
        return Err("Refusing to open URL without a valid HTTPS host.".to_string());
    }
    Ok(trimmed)
}

#[tauri::command]
pub async fn open_external_url(app: AppHandle, url: String) -> Result<(), String> {
    let validated = validate_external_https_url(&url)?;
    app.opener()
        .open_url(validated, None::<&str>)
        .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::validate_external_https_url;

    #[test]
    fn allows_valid_https_planner_urls_and_rejects_unsafe_schemes() {
        assert!(validate_external_https_url("https://maxroll.gg/poe2/passive-tree/abc").is_ok());
        assert!(validate_external_https_url("https://www.poe-vault.com/poe2/tools/build-planner?hash=1").is_ok());
        assert!(validate_external_https_url("http://example.com").is_err());
        assert!(validate_external_https_url("file:///C:/Windows/System32/cmd.exe").is_err());
        assert!(validate_external_https_url("javascript:alert(1)").is_err());
        assert!(validate_external_https_url("https://").is_err());
    }
}
