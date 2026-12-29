use std::sync::atomic::Ordering;
use std::sync::Arc;

use tauri::{AppHandle, Emitter, State};

use super::AppState;
use crate::core::config::{AppConfig, DisplayMode};
use crate::core::window_manager::{apply_display_mode, register_overlay_shortcut_with_fallback};

#[tauri::command]
pub async fn get_config(state: State<'_, AppState>) -> Result<AppConfig, String> {
    Ok(state.config.read().await.clone())
}

#[tauri::command]
pub async fn update_config(
    app: AppHandle,
    state: State<'_, AppState>,
    new_config: AppConfig,
) -> Result<AppConfig, String> {
    let old_cfg = state.config.read().await.clone();
    let old_shortcut = old_cfg.overlay_shortcut;
    let old_mode = old_cfg.display_mode;
    let old_league = old_cfg.league;
    let old_contact = old_cfg.contact_info;

    if new_config.overlay_shortcut != old_shortcut {
        register_overlay_shortcut_with_fallback(
            &app,
            &new_config.overlay_shortcut,
            Some(&old_shortcut),
        )?;
    }

    if new_config.contact_info != old_contact {
        state.trade_client.set_user_agent(new_config.user_agent()).await;
    }

    state
        .clipboard_enabled
        .store(new_config.clipboard_enabled, Ordering::Relaxed);
    new_config.save().map_err(|e| e.to_string())?;
    *state.config.write().await = new_config.clone();

    if new_config.display_mode != old_mode {
        apply_display_mode(&app, &new_config.display_mode).map_err(|e| e.to_string())?;
    }

    if new_config.league != old_league {
        let tc_bg = Arc::clone(&state.trade_client);
        let app_bg = app.clone();
        let league_bg = new_config.league.clone();
        tauri::async_runtime::spawn(async move {
            if let Ok(rates) = tc_bg.refresh_currency_rates(&league_bg).await {
                let _ = app_bg.emit("poe2://currency-rates-updated", &rates);
            }
        });
    }

    let _ = app.emit("poe2://config-updated", &new_config);
    Ok(new_config)
}

#[tauri::command]
pub async fn set_display_mode(
    app: AppHandle,
    state: State<'_, AppState>,
    mode: DisplayMode,
) -> Result<(), String> {
    apply_display_mode(&app, &mode).map_err(|e| e.to_string())?;
    let mut cfg = state.config.write().await;
    cfg.display_mode = mode;
    let _ = cfg.save();
    let _ = app.emit("poe2://config-updated", &*cfg);
    Ok(())
}
