pub mod clipboard_watcher;
pub mod config;
pub mod history;
pub mod window_manager;

pub use clipboard_watcher::{spawn_clipboard_watcher, EVENT_ITEM_PARSED};
pub use config::{AppConfig, DisplayMode};
pub use history::{
    clear_history_file, load_history, push_history_item, save_history, MAX_HISTORY_ITEMS,
};
pub use window_manager::{
    apply_display_mode, register_overlay_shortcut, show_overlay_non_focusing, toggle_overlay,
};
