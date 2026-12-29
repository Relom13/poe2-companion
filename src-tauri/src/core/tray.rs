use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use tauri::menu::{MenuBuilder, MenuItem, MenuItemBuilder};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager};
use tokio::sync::RwLock;

use super::config::AppConfig;
use super::window_manager;

const TRAY_ID: &str = "poe2-companion-tray";
const ITEM_OPEN_DASHBOARD: &str = "tray_open_dashboard";
const ITEM_TOGGLE_OVERLAY: &str = "tray_toggle_overlay";
const ITEM_TOGGLE_CLIPBOARD: &str = "tray_toggle_clipboard";
const ITEM_QUIT: &str = "tray_quit";

fn clipboard_label(enabled: bool) -> &'static str {
    if enabled {
        "Pause Clipboard Listener"
    } else {
        "Resume Clipboard Listener"
    }
}

fn show_main_window(app: &AppHandle) {
    if let Some(main) = app.get_webview_window("main") {
        let _ = main.unminimize();
        let _ = main.show();
        let _ = main.set_focus();
    }
}

pub fn setup_system_tray(
    app: &AppHandle,
    clipboard_enabled: Arc<AtomicBool>,
    config: Arc<RwLock<AppConfig>>,
) -> tauri::Result<()> {
    let initial_enabled = clipboard_enabled.load(Ordering::Relaxed);

    let open_dashboard = MenuItemBuilder::with_id(ITEM_OPEN_DASHBOARD, "Open Dashboard")
        .build(app)?;
    let toggle_overlay = MenuItemBuilder::with_id(ITEM_TOGGLE_OVERLAY, "Toggle Overlay")
        .build(app)?;
    let toggle_clipboard = MenuItemBuilder::with_id(
        ITEM_TOGGLE_CLIPBOARD,
        clipboard_label(initial_enabled),
    )
    .build(app)?;
    let quit = MenuItemBuilder::with_id(ITEM_QUIT, "Quit PoE 2 Companion").build(app)?;

    let menu = MenuBuilder::new(app)
        .item(&open_dashboard)
        .item(&toggle_overlay)
        .item(&toggle_clipboard)
        .separator()
        .item(&quit)
        .build()?;

    let clipboard_item = toggle_clipboard.clone();
    let cb_enabled_menu = Arc::clone(&clipboard_enabled);
    let config_menu = Arc::clone(&config);

    let mut builder = TrayIconBuilder::with_id(TRAY_ID)
        .tooltip("PoE 2 Companion")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(move |app_handle, event| match event.id().as_ref() {
            ITEM_OPEN_DASHBOARD => {
                show_main_window(app_handle);
            }
            ITEM_TOGGLE_OVERLAY => {
                let _ = window_manager::toggle_overlay(app_handle);
            }
            ITEM_TOGGLE_CLIPBOARD => {
                let prev = cb_enabled_menu.load(Ordering::Relaxed);
                let next = !prev;
                cb_enabled_menu.store(next, Ordering::Relaxed);
                let _ = MenuItem::set_text(&clipboard_item, clipboard_label(next));

                let app_clone = app_handle.clone();
                let cfg_clone = Arc::clone(&config_menu);
                tauri::async_runtime::spawn(async move {
                    let snapshot = {
                        let mut cfg = cfg_clone.write().await;
                        cfg.clipboard_enabled = next;
                        let _ = cfg.save();
                        cfg.clone()
                    };
                    let _ = app_clone.emit("poe2://config-updated", &snapshot);
                });
            }
            ITEM_QUIT => {
                app_handle.exit(0);
            }
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_main_window(tray.app_handle());
            }
        });

    if let Some(icon) = app.default_window_icon().cloned() {
        builder = builder.icon(icon);
    }

    let _tray = builder.build(app)?;
    Ok(())
}
