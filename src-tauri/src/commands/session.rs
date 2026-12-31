use serde::Serialize;
use tauri::{AppHandle, Emitter, State};

use super::AppState;
use crate::ggg_client::trade2::StashPriceFilter;
use crate::ggg_client::RateLimitSnapshot;
use crate::session::{save_session, SaleStatus, SessionState, EVENT_SESSION_UPDATED};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionStashScanResult {
    pub session: SessionState,
    pub total_exalted: f64,
    pub matched_items_count: usize,
    pub available_tabs: Vec<String>,
    pub tracked_tab: String,
    pub cached: bool,
    pub rate_limit: RateLimitSnapshot,
}

#[tauri::command]
pub async fn get_session_state(state: State<'_, AppState>) -> Result<SessionState, String> {
    Ok(state.session.read().await.clone())
}

#[tauri::command]
pub async fn start_new_session(
    app: AppHandle,
    state: State<'_, AppState>,
    baseline_stash_exalted: Option<f64>,
) -> Result<SessionState, String> {
    let league = state.config.read().await.league.clone();
    let now = chrono::Utc::now().to_rfc3339();
    let mut next = SessionState::new(league);
    if let Some(baseline) = baseline_stash_exalted {
        next.set_stash_baseline(baseline, now);
    }
    let snapshot = {
        let mut s = state.session.write().await;
        *s = next;
        s.clone()
    };
    let _ = save_session(&snapshot);
    let _ = app.emit(EVENT_SESSION_UPDATED, &snapshot);
    Ok(snapshot)
}

#[tauri::command]
pub async fn set_session_stash_baseline(
    app: AppHandle,
    state: State<'_, AppState>,
    exalted_total: f64,
) -> Result<SessionState, String> {
    if !exalted_total.is_finite() || exalted_total < 0.0 {
        return Err("Baseline Exalted total must be a non-negative number.".to_string());
    }
    let now = chrono::Utc::now().to_rfc3339();
    let snapshot = {
        let mut s = state.session.write().await;
        s.set_stash_baseline(exalted_total, now);
        s.clone()
    };
    let _ = save_session(&snapshot);
    let _ = app.emit(EVENT_SESSION_UPDATED, &snapshot);
    Ok(snapshot)
}

#[tauri::command]
pub async fn update_session_stash_total(
    app: AppHandle,
    state: State<'_, AppState>,
    exalted_total: f64,
) -> Result<SessionState, String> {
    if !exalted_total.is_finite() || exalted_total < 0.0 {
        return Err("Stash Exalted total must be a non-negative number.".to_string());
    }
    let now = chrono::Utc::now().to_rfc3339();
    let snapshot = {
        let mut s = state.session.write().await;
        s.update_stash_total(exalted_total, now);
        s.clone()
    };
    let _ = save_session(&snapshot);
    let _ = app.emit(EVENT_SESSION_UPDATED, &snapshot);
    Ok(snapshot)
}

#[tauri::command]
pub async fn update_sale_status(
    app: AppHandle,
    state: State<'_, AppState>,
    sale_id: String,
    status: SaleStatus,
) -> Result<SessionState, String> {
    let snapshot = {
        let mut s = state.session.write().await;
        if !s.set_sale_status(&sale_id, status) {
            return Ok(s.clone());
        }
        s.clone()
    };
    let _ = save_session(&snapshot);
    let _ = app.emit(EVENT_SESSION_UPDATED, &snapshot);
    Ok(snapshot)
}

#[tauri::command]
pub async fn clear_session_sales(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<SessionState, String> {
    let snapshot = {
        let mut s = state.session.write().await;
        s.sales.clear();
        s.clone()
    };
    let _ = save_session(&snapshot);
    let _ = app.emit(EVENT_SESSION_UPDATED, &snapshot);
    Ok(snapshot)
}

#[tauri::command]
pub async fn scan_session_tracked_tab(
    app: AppHandle,
    state: State<'_, AppState>,
    set_as_baseline: Option<bool>,
) -> Result<SessionStashScanResult, String> {
    let (league, account_name, tracked_tab, price_amount, price_currency) = {
        let cfg = state.config.read().await;
        (
            cfg.league.clone(),
            cfg.account_name.clone(),
            cfg.session_tracked_tab.trim().to_string(),
            cfg.session_price_filter_amount,
            cfg.session_price_filter_currency.trim().to_string(),
        )
    };

    if account_name.trim().is_empty() {
        return Err("Set your PoE 2 Account Name (Name#1234) in Stash Valuator or Settings first.".to_string());
    }

    let price_filter = match price_amount {
        Some(amt) if amt.is_finite() && amt > 0.0 && !price_currency.is_empty() => {
            Some(StashPriceFilter {
                amount: amt,
                currency: price_currency,
            })
        }
        _ => None,
    };

    let scan = state
        .trade_client
        .scan_public_stash(league, account_name, 120, price_filter)
        .await
        .map_err(|e| e.to_string())?;

    let mut matched_count = 0usize;
    let mut total_exalted = 0.0f64;
    for item in &scan.items {
        if !tracked_tab.is_empty() && !item.stash_name.eq_ignore_ascii_case(&tracked_tab) {
            continue;
        }
        matched_count += 1;
        if let Some(val) = item.estimated_total_exalted {
            if val.is_finite() && val > 0.0 {
                total_exalted += val;
            }
        }
    }
    total_exalted = (total_exalted * 100.0).round() / 100.0;

    let now = chrono::Utc::now().to_rfc3339();
    let session = {
        let mut s = state.session.write().await;
        if set_as_baseline.unwrap_or(false) {
            s.set_stash_baseline(total_exalted, now);
        } else {
            s.update_stash_total(total_exalted, now);
        }
        s.clone()
    };

    let _ = save_session(&session);
    let _ = app.emit(EVENT_SESSION_UPDATED, &session);

    Ok(SessionStashScanResult {
        session,
        total_exalted,
        matched_items_count: matched_count,
        available_tabs: scan.available_tabs,
        tracked_tab,
        cached: scan.cached,
        rate_limit: scan.rate_limit,
    })
}
