use tauri::{AppHandle, Emitter, State};

use super::AppState;
use crate::session::{save_session, SaleStatus, SessionState, EVENT_SESSION_UPDATED};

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
