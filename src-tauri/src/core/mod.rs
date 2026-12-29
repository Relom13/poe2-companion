pub mod clipboard_watcher;
pub mod config;
pub mod history;
pub mod icon_protocol;
pub mod tray;
pub mod window_manager;

pub use clipboard_watcher::{spawn_clipboard_watcher, EVENT_ITEM_PARSED};
pub use config::{AppConfig, DisplayMode, WindowBounds};
pub use history::{
    clear_history_file, load_history, push_history_item, save_history, MAX_HISTORY_ITEMS,
};
pub use tray::setup_system_tray;
pub use window_manager::{
    apply_display_mode, capture_overlay_bounds, register_overlay_shortcut, restore_overlay_bounds,
    show_overlay_non_focusing, toggle_overlay,
};
