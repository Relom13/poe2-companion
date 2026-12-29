use tauri::{AppHandle, Manager};

use crate::core::window_manager::{show_overlay_non_focusing, toggle_overlay};

#[tauri::command]
pub async fn toggle_overlay_window(app: AppHandle) -> Result<bool, String> {
    toggle_overlay(&app).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn show_overlay_window(app: AppHandle) -> Result<(), String> {
    if let Some(overlay) = app.get_webview_window("overlay") {
        show_overlay_non_focusing(&overlay).map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
pub async fn show_main_window(app: AppHandle) -> Result<(), String> {
    if let Some(main) = app.get_webview_window("main") {
        main.show().map_err(|e| e.to_string())?;
        let _ = main.set_focus();
    }
    Ok(())
}
