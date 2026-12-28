use tauri::{AppHandle, Manager, WebviewWindow};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};

use super::config::DisplayMode;

/// Shows the overlay window without stealing focus from PoE 2.
pub fn show_overlay_non_focusing(window: &WebviewWindow) -> tauri::Result<()> {
    window.set_always_on_top(true)?;
    window.show()?;
    Ok(())
}

pub fn toggle_overlay(app: &AppHandle) -> tauri::Result<bool> {
    if let Some(overlay) = app.get_webview_window("overlay") {
        let visible = overlay.is_visible().unwrap_or(false);
        if visible {
            overlay.hide()?;
            Ok(false)
        } else {
            show_overlay_non_focusing(&overlay)?;
            Ok(true)
        }
    } else {
        Ok(false)
    }
}

pub fn apply_display_mode(app: &AppHandle, mode: &DisplayMode) -> tauri::Result<()> {
    match mode {
        DisplayMode::Desktop => {
            if let Some(main) = app.get_webview_window("main") {
                main.show()?;
                let _ = main.set_focus();
            }
            if let Some(overlay) = app.get_webview_window("overlay") {
                overlay.hide()?;
            }
        }
        DisplayMode::Overlay => {
            if let Some(overlay) = app.get_webview_window("overlay") {
                show_overlay_non_focusing(&overlay)?;
            }
            if let Some(main) = app.get_webview_window("main") {
                main.hide()?;
            }
        }
        DisplayMode::Dual => {
            if let Some(main) = app.get_webview_window("main") {
                main.show()?;
            }
        }
    }
    Ok(())
}

/// Registers the OS-standard global hotkey (`RegisterHotKey` on Windows)
/// solely to toggle our own overlay UI. Never intercepts game keys.
pub fn register_overlay_shortcut(app: &AppHandle, shortcut_str: &str) -> Result<(), String> {
    let gs = app.global_shortcut();
    let _ = gs.unregister_all();

    let shortcut: Shortcut = shortcut_str
        .parse()
        .map_err(|e| format!("Invalid shortcut '{shortcut_str}': {e}"))?;

    gs.on_shortcut(shortcut, |app_handle, _shortcut, event| {
        if event.state == ShortcutState::Pressed {
            let _ = toggle_overlay(app_handle);
        }
    })
    .map_err(|e| format!("Could not register shortcut '{shortcut_str}': {e}"))
}
