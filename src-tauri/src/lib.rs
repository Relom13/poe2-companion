pub mod build_guide;
pub mod commands;
pub mod core;
pub mod crafting;
pub mod ggg_client;
pub mod parser;
pub mod valuation;

pub use core::{clipboard_watcher, config, window_manager};

use std::sync::atomic::AtomicBool;
use std::sync::Arc;

use tauri::{Emitter, Manager};
use tokio::sync::RwLock;

use commands::AppState;
use core::clipboard_watcher::spawn_clipboard_watcher;
use core::config::AppConfig;
use core::window_manager::register_overlay_shortcut;
use ggg_client::Trade2Client;

fn log_startup_error(msg: &str) {
    eprintln!("[startup] {msg}");
    let dir = AppConfig::config_dir();
    let _ = std::fs::create_dir_all(&dir);
    let _ = std::fs::write(
        dir.join("startup_error.log"),
        format!("[{}] {msg}\n", chrono::Utc::now().to_rfc3339()),
    );
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let initial_cfg = AppConfig::load();
    let trade_client = match Trade2Client::new(&initial_cfg.user_agent(), AppConfig::cache_dir()) {
        Ok(client) => Arc::new(client),
        Err(err) => {
            log_startup_error(&format!("failed to initialize Trade2 HTTP client: {err}"));
            return;
        }
    };
    let clipboard_enabled = Arc::new(AtomicBool::new(initial_cfg.clipboard_enabled));
    let config = Arc::new(RwLock::new(initial_cfg.clone()));
    let history = Arc::new(RwLock::new(core::history::load_history()));
    let build_library = Arc::new(RwLock::new(build_guide::load_library()));
    let zone_tracker = Arc::new(RwLock::new(build_guide::ZoneTrackerState::default()));

    let state = AppState {
        config: Arc::clone(&config),
        clipboard_enabled: Arc::clone(&clipboard_enabled),
        history: Arc::clone(&history),
        trade_client: Arc::clone(&trade_client),
        build_library: Arc::clone(&build_library),
        zone_tracker: Arc::clone(&zone_tracker),
    };

    tauri::Builder::default()
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_opener::init())
        .manage(state)
        .on_window_event(|window, event| {
            if window.label() == "main" {
                if let tauri::WindowEvent::CloseRequested { .. } = event {
                    window.app_handle().exit(0);
                }
            }
        })
        .setup(move |app| {
            let handle = app.handle().clone();

            // Load disk-cached Trade2 metadata without hitting the network.
            let tc_boot = Arc::clone(&trade_client);
            tauri::async_runtime::spawn(async move {
                tc_boot.load_disk_cache().await;
            });

            // Auto-sync public currency exchange rates (poe2scout, NEVER touches GGG Trade API)
            // on startup if stale/default and every 60 minutes thereafter.
            let tc_rates = Arc::clone(&trade_client);
            let cfg_rates = Arc::clone(&config);
            let app_rates = handle.clone();
            tauri::async_runtime::spawn(async move {
                let mut interval =
                    tokio::time::interval(std::time::Duration::from_secs(3600));
                loop {
                    interval.tick().await;
                    let league = cfg_rates.read().await.league.clone();
                    if league.trim().is_empty() {
                        continue;
                    }
                    let current = tc_rates.get_currency_rates().await;
                    if current.should_auto_refresh(&league, 3600) {
                        if let Ok(updated) = tc_rates.refresh_currency_rates(&league).await {
                            let _ = app_rates.emit("poe2://currency-rates-updated", &updated);
                        }
                    }
                }
            });

            // Register OS-standard global hotkey for toggling our own overlay UI.
            if let Err(err) = register_overlay_shortcut(&handle, &initial_cfg.overlay_shortcut) {
                eprintln!("[startup] shortcut registration warning: {err}");
            }

            // Start passive read-only clipboard watcher.
            spawn_clipboard_watcher(handle.clone(), clipboard_enabled, Arc::clone(&config), history, trade_client);

            // Start optional passive shared read-only Client.txt zone tracker.
            build_guide::spawn_client_log_watcher(handle, config, zone_tracker);

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::config::get_config,
            commands::config::update_config,
            commands::items::parse_item_text,
            commands::items::get_history,
            commands::items::clear_history,
            commands::trade::get_metadata_status,
            commands::trade::refresh_trade_metadata,
            commands::trade::get_rate_limit_status,
            commands::trade::search_trade_price,
            commands::trade::inspect_corrupted_jackpots,
            commands::trade::get_currency_rates,
            commands::trade::set_currency_rates,
            commands::trade::refresh_currency_rates,
            commands::trade::lookup_economy_price,
            commands::stash::scan_public_stash,
            commands::stash::load_stash_valuation_state,
            commands::stash::save_stash_valuation_state,
            commands::stash::clear_stash_valuation_state,
            commands::window::toggle_overlay_window,
            commands::window::show_main_window,
            commands::config::set_display_mode,
            commands::trade::open_official_trade_url,
            commands::crafting::analyze_item_crafting,
            commands::crafting::plan_crafting_routes,
            commands::crafting::simulate_craft_step,
            commands::crafting::run_monte_carlo_craft,
            commands::crafting::check_finished_craft_market,
            commands::crafting::refresh_crafting_economy,
            commands::build_guide::import_pob2_code,
            commands::build_guide::get_build_library,
            commands::build_guide::set_active_build,
            commands::build_guide::delete_saved_build,
            commands::build_guide::toggle_build_milestone,
            commands::build_guide::get_campaign_milestones,
            commands::build_guide::detect_client_log_path,
            commands::build_guide::get_zone_tracker_state,
            commands::build_guide::resolve_gem_icons,
        ])
        .run(tauri::generate_context!())
        .unwrap_or_else(|err| {
            log_startup_error(&format!("error while running PoE 2 Companion: {err}"));
        });
}
