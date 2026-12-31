pub mod build_guide;
pub mod commands;
pub mod core;
pub mod crafting;
pub mod ggg_client;
pub mod parser;
pub mod session;
pub mod valuation;

pub use core::{clipboard_watcher, config, window_manager};

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;

use tauri::{Emitter, Manager};
use tokio::sync::RwLock;

use commands::AppState;
use core::clipboard_watcher::spawn_clipboard_watcher;
use core::config::{AppConfig, DisplayMode};
use core::tray::setup_system_tray;
use core::window_manager::{
    capture_overlay_bounds, register_overlay_shortcut, restore_overlay_bounds,
};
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
    let session = Arc::new(RwLock::new(session::load_session(&initial_cfg.league)));

    let state = AppState {
        config: Arc::clone(&config),
        clipboard_enabled: Arc::clone(&clipboard_enabled),
        history: Arc::clone(&history),
        trade_client: Arc::clone(&trade_client),
        build_library: Arc::clone(&build_library),
        zone_tracker: Arc::clone(&zone_tracker),
        session: Arc::clone(&session),
    };

    let config_for_events = Arc::clone(&config);
    let bounds_save_gen = Arc::new(AtomicU64::new(0));
    let clipboard_for_tray = Arc::clone(&clipboard_enabled);
    let config_for_tray = Arc::clone(&config);

    tauri::Builder::default()
        .register_uri_scheme_protocol("poe2icon", |_ctx, request| {
            core::icon_protocol::handle_icon_request(request)
        })
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_opener::init())
        .manage(state)
        .on_window_event(move |window, event| match window.label() {
            "main" => {
                if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                    let cfg = tauri::async_runtime::block_on(config_for_events.read()).clone();
                    if cfg.minimize_to_tray && cfg.display_mode != DisplayMode::Desktop {
                        api.prevent_close();
                        let _ = window.hide();
                    } else {
                        window.app_handle().exit(0);
                    }
                }
            }
            "overlay" => match event {
                tauri::WindowEvent::Focused(false) => {
                    let overlay_pinned =
                        tauri::async_runtime::block_on(config_for_events.read()).overlay_pinned;
                    if !overlay_pinned {
                        let _ = window.hide();
                    }
                }
                tauri::WindowEvent::Moved(_) | tauri::WindowEvent::Resized(_) => {
                    if window.is_visible().unwrap_or(false) {
                        if let Some(overlay) = window.app_handle().get_webview_window("overlay") {
                            if let Some(bounds) = capture_overlay_bounds(&overlay) {
                                let gen = bounds_save_gen.fetch_add(1, Ordering::Relaxed) + 1;
                                let gen_clone = Arc::clone(&bounds_save_gen);
                                let cfg_clone = Arc::clone(&config_for_events);
                                tauri::async_runtime::spawn(async move {
                                    tokio::time::sleep(std::time::Duration::from_millis(400)).await;
                                    if gen_clone.load(Ordering::Relaxed) != gen {
                                        return;
                                    }
                                    let mut cfg = cfg_clone.write().await;
                                    if cfg.overlay_bounds != Some(bounds) {
                                        cfg.overlay_bounds = Some(bounds);
                                        let _ = cfg.save();
                                    }
                                });
                            }
                        }
                    }
                }
                _ => {}
            },
            _ => {}
        })
        .setup(move |app| {
            let handle = app.handle().clone();

            if let Err(err) = setup_system_tray(&handle, clipboard_for_tray, config_for_tray) {
                eprintln!("[startup] system tray warning: {err}");
            }

            if let Some(ref bounds) = initial_cfg.overlay_bounds {
                if let Some(overlay) = handle.get_webview_window("overlay") {
                    restore_overlay_bounds(&overlay, bounds);
                }
            }

            // Load disk-cached Trade2 metadata first (0 network), then run public currency
            // exchange rate auto-sync (poe2scout, NEVER touches GGG Trade API) every 60 minutes.
            let tc_rates = Arc::clone(&trade_client);
            let cfg_rates = Arc::clone(&config);
            let app_rates = handle.clone();
            tauri::async_runtime::spawn(async move {
                tc_rates.load_disk_cache().await;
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
                    let econ = tc_rates.get_economy_snapshot(&league).await;
                    if !econ.is_fresh(3600) {
                        let _ = tc_rates.refresh_economy_snapshot(&league).await;
                    }
                }
            });

            // Register OS-standard global hotkey for toggling our own overlay UI.
            if let Err(err) = register_overlay_shortcut(&handle, &initial_cfg.overlay_shortcut) {
                eprintln!("[startup] shortcut registration warning: {err}");
            }

            // Start passive read-only clipboard watcher.
            spawn_clipboard_watcher(handle.clone(), clipboard_enabled, Arc::clone(&config), history, Arc::clone(&trade_client));

            // Start optional passive shared read-only Client.txt zone & session tracker.
            build_guide::spawn_client_log_watcher(handle, config, zone_tracker, session, trade_client);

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
            commands::trade::get_economy_snapshot,
            commands::stash::scan_public_stash,
            commands::stash::load_stash_valuation_state,
            commands::stash::save_stash_valuation_state,
            commands::stash::clear_stash_valuation_state,
            commands::stash::get_oauth_status,
            commands::stash::connect_ggg_oauth,
            commands::stash::disconnect_ggg_oauth,
            commands::stash::fetch_oauth_private_stash_tabs,
            commands::window::toggle_overlay_window,
            commands::window::show_overlay_window,
            commands::window::show_main_window,
            commands::config::set_display_mode,
            commands::trade::open_official_trade_url,
            commands::trade::open_external_url,
            commands::crafting::analyze_item_crafting,
            commands::crafting::plan_crafting_routes,
            commands::crafting::simulate_craft_step,
            commands::crafting::run_monte_carlo_craft,
            commands::crafting::check_finished_craft_market,
            commands::crafting::refresh_crafting_economy,
            commands::crafting::get_mod_pool_status,
            commands::crafting::reload_mod_pool_override,
            commands::build_guide::import_pob2_code,
            commands::build_guide::get_build_library,
            commands::build_guide::set_active_build,
            commands::build_guide::delete_saved_build,
            commands::build_guide::toggle_build_milestone,
            commands::build_guide::get_campaign_milestones,
            commands::build_guide::detect_client_log_path,
            commands::build_guide::get_zone_tracker_state,
            commands::build_guide::resolve_gem_icons,
            commands::build_guide::resolve_item_icons,
            commands::build_guide::load_passive_tree_data,
            commands::build_guide::compare_item_with_active_build,
            commands::build_guide::evaluate_waystone_safety,
            commands::build_guide::fetch_oauth_characters,
            commands::build_guide::sync_oauth_character_to_build,
            commands::session::get_session_state,
            commands::session::start_new_session,
            commands::session::set_session_stash_baseline,
            commands::session::update_session_stash_total,
            commands::session::update_sale_status,
            commands::session::clear_session_sales,
            commands::session::scan_session_tracked_tab,
        ])
        .run(tauri::generate_context!())
        .unwrap_or_else(|err| {
            log_startup_error(&format!("error while running PoE 2 Companion: {err}"));
        });
}
