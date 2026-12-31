pub mod build_guide;
pub mod config;
pub mod crafting;
pub mod items;
pub mod session;
pub mod stash;
pub mod trade;
pub mod window;

use std::sync::atomic::AtomicBool;
use std::sync::Arc;

use tokio::sync::RwLock;

use crate::build_guide::{BuildLibraryState, ZoneTrackerState};
use crate::core::config::AppConfig;
use crate::ggg_client::Trade2Client;
use crate::parser::ParsedItem;
use crate::session::SessionState;

pub struct AppState {
    pub config: Arc<RwLock<AppConfig>>,
    pub clipboard_enabled: Arc<AtomicBool>,
    pub history: Arc<RwLock<Vec<ParsedItem>>>,
    pub trade_client: Arc<Trade2Client>,
    pub build_library: Arc<RwLock<BuildLibraryState>>,
    pub zone_tracker: Arc<RwLock<ZoneTrackerState>>,
    pub session: Arc<RwLock<SessionState>>,
}
