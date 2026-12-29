use tauri::{AppHandle, Manager, PhysicalPosition, PhysicalSize, WebviewWindow};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};

use super::config::{DisplayMode, WindowBounds};

const MIN_OVERLAY_WIDTH: u32 = 360;
const MIN_OVERLAY_HEIGHT: u32 = 420;

/// Captures the current overlay position and size in physical pixels.
/// Returns `None` if the window is smaller than the minimum overlay dimensions.
pub fn capture_overlay_bounds(window: &WebviewWindow) -> Option<WindowBounds> {
    let pos = window.outer_position().ok()?;
    let size = window.inner_size().ok()?;
    if size.width < MIN_OVERLAY_WIDTH || size.height < MIN_OVERLAY_HEIGHT {
        return None;
    }
    Some(WindowBounds {
        x: pos.x,
        y: pos.y,
        width: size.width,
        height: size.height,
    })
}

/// Restores saved overlay bounds only if the top-left origin falls inside an
/// currently connected monitor, enforcing minimum overlay dimensions.
pub fn restore_overlay_bounds(window: &WebviewWindow, bounds: &WindowBounds) {
    let Ok(monitors) = window.available_monitors() else {
        return;
    };

    let within_monitor = monitors.iter().any(|monitor| {
        let pos = monitor.position();
        let size = monitor.size();
        let left = pos.x;
        let top = pos.y;
        let right = left.saturating_add(size.width as i32);
        let bottom = top.saturating_add(size.height as i32);
        bounds.x >= left && bounds.x < right && bounds.y >= top && bounds.y < bottom
    });

    if !within_monitor {
        return;
    }

    let width = bounds.width.max(MIN_OVERLAY_WIDTH);
    let height = bounds.height.max(MIN_OVERLAY_HEIGHT);
    let _ = window.set_size(PhysicalSize::new(width, height));
    let _ = window.set_position(PhysicalPosition::new(bounds.x, bounds.y));
}

/// Shows the overlay window without stealing focus from PoE 2.
/// Keeps the window focusable so interactive overlay buttons remain clickable on WebView2,
/// and never calls `set_focus()`.
pub fn show_overlay_non_focusing(window: &WebviewWindow) -> tauri::Result<()> {
    if !window.is_always_on_top().unwrap_or(false) {
        window.set_always_on_top(true)?;
    }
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
    register_overlay_shortcut_with_fallback(app, shortcut_str, None)
}

/// Validates and registers a global overlay shortcut, restoring `fallback_str`
/// if registration fails after clearing the previous hotkey.
pub fn register_overlay_shortcut_with_fallback(
    app: &AppHandle,
    shortcut_str: &str,
    fallback_str: Option<&str>,
) -> Result<(), String> {
    let shortcut: Shortcut = shortcut_str
        .parse()
        .map_err(|e| format!("Invalid shortcut '{shortcut_str}': {e}"))?;

    let gs = app.global_shortcut();
    let _ = gs.unregister_all();

    match gs.on_shortcut(shortcut, |app_handle, _shortcut, event| {
        if event.state == ShortcutState::Pressed {
            let _ = toggle_overlay(app_handle);
        }
    }) {
        Ok(()) => Ok(()),
        Err(e) => {
            if let Some(old) = fallback_str {
                if let Ok(old_shortcut) = old.parse::<Shortcut>() {
                    let _ = gs.on_shortcut(old_shortcut, |app_handle, _shortcut, event| {
                        if event.state == ShortcutState::Pressed {
                            let _ = toggle_overlay(app_handle);
                        }
                    });
                }
            }
            Err(format!("Could not register shortcut '{shortcut_str}': {e}"))
        }
    }
}
