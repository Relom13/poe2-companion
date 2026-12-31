use std::path::PathBuf;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum DisplayMode {
    Desktop,
    Overlay,
    Dual,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct WindowBounds {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppConfig {
    pub league: String,
    pub overlay_shortcut: String,
    pub display_mode: DisplayMode,
    pub clipboard_enabled: bool,
    pub auto_show_overlay_on_copy: bool,
    pub contact_info: String,
    #[serde(default)]
    pub account_name: String,
    #[serde(default = "default_min_stash_value")]
    pub min_stash_value_exalted: f64,
    #[serde(default = "default_stash_stale_warning_hours")]
    pub stash_stale_warning_hours: u32,
    #[serde(default)]
    pub client_log_path: String,
    #[serde(default)]
    pub client_log_enabled: bool,
    #[serde(default = "default_true")]
    pub minimize_to_tray: bool,
    #[serde(default = "default_true")]
    pub overlay_pinned: bool,
    #[serde(default)]
    pub overlay_bounds: Option<WindowBounds>,
    #[serde(default)]
    pub auto_show_overlay_on_whisper: bool,
    #[serde(default)]
    pub waystone_hazard_profile: Vec<String>,
    #[serde(default)]
    pub oauth_client_id: String,
    #[serde(default)]
    pub session_tracked_tab: String,
    #[serde(default)]
    pub session_price_filter_amount: Option<f64>,
    #[serde(default = "default_session_price_currency")]
    pub session_price_filter_currency: String,
    #[serde(default)]
    pub session_auto_sync_on_hideout: bool,
    #[serde(default)]
    pub session_core_currency_only: bool,
}

fn default_session_price_currency() -> String {
    "mirror".to_string()
}

fn default_true() -> bool {
    true
}

fn default_min_stash_value() -> f64 {
    5.0
}

fn default_stash_stale_warning_hours() -> u32 {
    6
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            league: "Standard".to_string(),
            overlay_shortcut: "Alt+Q".to_string(),
            display_mode: DisplayMode::Dual,
            clipboard_enabled: true,
            auto_show_overlay_on_copy: true,
            contact_info: "github.com/local/poe2-companion".to_string(),
            account_name: String::new(),
            min_stash_value_exalted: default_min_stash_value(),
            stash_stale_warning_hours: default_stash_stale_warning_hours(),
            client_log_path: String::new(),
            client_log_enabled: false,
            minimize_to_tray: true,
            overlay_pinned: true,
            overlay_bounds: None,
            auto_show_overlay_on_whisper: false,
            waystone_hazard_profile: Vec::new(),
            oauth_client_id: String::new(),
            session_tracked_tab: String::new(),
            session_price_filter_amount: None,
            session_price_filter_currency: default_session_price_currency(),
            session_auto_sync_on_hideout: false,
            session_core_currency_only: false,
        }
    }
}

impl AppConfig {
    pub fn config_dir() -> PathBuf {
        dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("PoE2Companion")
    }

    pub fn cache_dir() -> PathBuf {
        dirs::cache_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("PoE2Companion")
    }

    pub fn config_path() -> PathBuf {
        Self::config_dir().join("settings.json")
    }

    pub fn user_agent(&self) -> String {
        let contact = self.contact_info.trim();
        let safe_contact = if contact.is_empty() {
            "local-poe2-companion"
        } else {
            contact
        };
        format!(
            "PoE2Companion/{} (contact: {})",
            env!("CARGO_PKG_VERSION"),
            safe_contact
        )
    }

    pub fn load() -> Self {
        let path = Self::config_path();
        if let Ok(raw) = std::fs::read_to_string(path) {
            if let Ok(cfg) = serde_json::from_str::<AppConfig>(&raw) {
                return cfg;
            }
        }
        Self::default()
    }

    pub fn save(&self) -> Result<(), std::io::Error> {
        let dir = Self::config_dir();
        std::fs::create_dir_all(&dir)?;
        let json = serde_json::to_string_pretty(self)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        std::fs::write(Self::config_path(), json)
    }
}
