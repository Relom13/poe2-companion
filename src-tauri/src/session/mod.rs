use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::build_guide::models::TradeWhisperEvent;
use crate::core::config::AppConfig;
use crate::valuation::CurrencyRates;

pub const EVENT_SESSION_UPDATED: &str = "poe2://session-updated";
const MAX_COMPLETED_RUNS: usize = 200;
const MAX_SALES_LOG: usize = 200;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum SaleStatus {
    Pending,
    Sold,
    Dismissed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TradeSaleEntry {
    pub id: String,
    pub received_at: String,
    pub buyer: String,
    pub item_name: String,
    pub price_amount: String,
    pub price_currency: String,
    pub exalted_value: Option<f64>,
    pub stash_tab: String,
    pub left: u32,
    pub top: u32,
    pub league: String,
    pub status: SaleStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActiveZoneRun {
    pub zone: String,
    pub entered_at: String,
    pub is_hideout_or_town: bool,
    pub deaths: u32,
    pub level_ups: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MapRunEntry {
    pub id: String,
    pub zone: String,
    pub entered_at: String,
    pub ended_at: String,
    pub duration_secs: u64,
    pub is_hideout_or_town: bool,
    pub deaths: u32,
    pub level_ups: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionState {
    pub id: String,
    pub started_at: String,
    pub league: String,
    pub current_run: Option<ActiveZoneRun>,
    pub completed_runs: Vec<MapRunEntry>,
    pub total_deaths: u32,
    pub total_level_ups: u32,
    pub baseline_stash_exalted: Option<f64>,
    pub baseline_captured_at: Option<String>,
    pub latest_stash_exalted: Option<f64>,
    pub latest_stash_captured_at: Option<String>,
    pub sales: Vec<TradeSaleEntry>,
}

impl SessionState {
    pub fn new(league: String) -> Self {
        let now = chrono::Utc::now();
        Self {
            id: format!("session-{}", now.timestamp()),
            started_at: now.to_rfc3339(),
            league,
            current_run: None,
            completed_runs: Vec::new(),
            total_deaths: 0,
            total_level_ups: 0,
            baseline_stash_exalted: None,
            baseline_captured_at: None,
            latest_stash_exalted: None,
            latest_stash_captured_at: None,
            sales: Vec::new(),
        }
    }

    /// Transitions into a new zone, closing the previous active run if present.
    pub fn record_zone_entry(&mut self, zone: String, now_rfc3339: String) -> bool {
        let trimmed = zone.trim().to_string();
        if trimmed.is_empty() {
            return false;
        }
        if let Some(prev) = self.current_run.as_ref() {
            let duration_secs = compute_duration_secs(&prev.entered_at, &now_rfc3339);
            // Deduplicate back-to-back events for the same zone (e.g., `[LOADING SCREEN]`
            // followed immediately by `You have entered ...`).
            if prev.zone.eq_ignore_ascii_case(&trimmed) && duration_secs < 10 {
                return false;
            }
        }
        if let Some(prev) = self.current_run.take() {
            let duration_secs = compute_duration_secs(&prev.entered_at, &now_rfc3339);
            let run_id = format!("run-{}-{}", self.completed_runs.len() + 1, now_rfc3339);
            self.completed_runs.insert(
                0,
                MapRunEntry {
                    id: run_id,
                    zone: prev.zone,
                    entered_at: prev.entered_at,
                    ended_at: now_rfc3339.clone(),
                    duration_secs,
                    is_hideout_or_town: prev.is_hideout_or_town,
                    deaths: prev.deaths,
                    level_ups: prev.level_ups,
                },
            );
            self.completed_runs.truncate(MAX_COMPLETED_RUNS);
        }

        self.current_run = Some(ActiveZoneRun {
            is_hideout_or_town: is_hideout_or_town_zone(&trimmed),
            zone: trimmed,
            entered_at: now_rfc3339,
            deaths: 0,
            level_ups: 0,
        });
        true
    }

    pub fn record_death(&mut self) -> bool {
        self.total_deaths = self.total_deaths.saturating_add(1);
        if let Some(ref mut run) = self.current_run {
            run.deaths = run.deaths.saturating_add(1);
        }
        true
    }

    pub fn record_level_up(&mut self) -> bool {
        self.total_level_ups = self.total_level_ups.saturating_add(1);
        if let Some(ref mut run) = self.current_run {
            run.level_ups = run.level_ups.saturating_add(1);
        }
        true
    }

    pub fn record_whisper(&mut self, whisper: &TradeWhisperEvent, rates: &CurrencyRates) -> bool {
        if self.sales.iter().any(|s| s.id == whisper.id) {
            return false;
        }
        let exalted_value = parse_whisper_exalted_value(
            &whisper.price_amount,
            &whisper.price_currency,
            rates,
        );
        self.sales.insert(
            0,
            TradeSaleEntry {
                id: whisper.id.clone(),
                received_at: whisper.received_at.clone(),
                buyer: whisper.buyer.clone(),
                item_name: whisper.item_name.clone(),
                price_amount: whisper.price_amount.clone(),
                price_currency: whisper.price_currency.clone(),
                exalted_value,
                stash_tab: whisper.stash_tab.clone(),
                left: whisper.left,
                top: whisper.top,
                league: whisper.league.clone(),
                status: SaleStatus::Pending,
            },
        );
        self.sales.truncate(MAX_SALES_LOG);
        true
    }

    pub fn set_sale_status(&mut self, sale_id: &str, status: SaleStatus) -> bool {
        if let Some(entry) = self.sales.iter_mut().find(|s| s.id == sale_id) {
            if entry.status != status {
                entry.status = status;
                return true;
            }
        }
        false
    }

    pub fn set_stash_baseline(&mut self, exalted_total: f64, now_rfc3339: String) {
        let clamped = exalted_total.max(0.0);
        self.baseline_stash_exalted = Some(clamped);
        self.baseline_captured_at = Some(now_rfc3339.clone());
        if self.latest_stash_exalted.is_none() {
            self.latest_stash_exalted = Some(clamped);
            self.latest_stash_captured_at = Some(now_rfc3339);
        }
    }

    pub fn update_stash_total(&mut self, exalted_total: f64, now_rfc3339: String) {
        let clamped = exalted_total.max(0.0);
        if self.baseline_stash_exalted.is_none() {
            self.baseline_stash_exalted = Some(clamped);
            self.baseline_captured_at = Some(now_rfc3339.clone());
        }
        self.latest_stash_exalted = Some(clamped);
        self.latest_stash_captured_at = Some(now_rfc3339);
    }
}

pub fn is_hideout_or_town_zone(zone: &str) -> bool {
    let lower = zone.trim().to_ascii_lowercase();
    if lower.is_empty() {
        return true;
    }
    lower.contains("hideout")
        || lower.contains("encampment")
        || lower.contains("refuge")
        || lower.contains("caravan")
        || lower == "kingsmarch"
        || lower == "the ziggurat refuge"
        || lower == "the ardura caravan"
        || lower == "clearfell encampment"
        || lower == "the riverbank"
}

pub fn parse_whisper_exalted_value(
    amount_str: &str,
    currency_str: &str,
    rates: &CurrencyRates,
) -> Option<f64> {
    let cleaned = amount_str.trim().replace(',', "");
    let amount = cleaned.parse::<f64>().ok()?;
    if !amount.is_finite() || amount <= 0.0 {
        return None;
    }
    let normalized = normalize_whisper_currency(currency_str);
    rates.to_exalted(amount, normalized)
}

fn normalize_whisper_currency(raw: &str) -> &str {
    let lower = raw.trim().to_ascii_lowercase();
    if lower.contains("divine") {
        "divine"
    } else if lower.contains("exalt") {
        "exalted"
    } else if lower.contains("chaos") {
        "chaos"
    } else if lower.contains("mirror") {
        "mirror"
    } else if lower.contains("annul") {
        "annul"
    } else if lower.contains("vaal") {
        "vaal"
    } else if lower.contains("regal") {
        "regal"
    } else if lower.contains("alch") {
        "alchemy"
    } else if lower.contains("chance") {
        "chance"
    } else if lower.contains("artificer") {
        "artificer"
    } else if lower.contains("gemcutter") || lower == "gcp" {
        "gcp"
    } else {
        raw.trim()
    }
}

fn compute_duration_secs(start_rfc3339: &str, end_rfc3339: &str) -> u64 {
    let Ok(start) = chrono::DateTime::parse_from_rfc3339(start_rfc3339) else {
        return 0;
    };
    let Ok(end) = chrono::DateTime::parse_from_rfc3339(end_rfc3339) else {
        return 0;
    };
    end.signed_duration_since(start).num_seconds().max(0) as u64
}

fn session_path() -> PathBuf {
    AppConfig::config_dir().join("session_tracker.json")
}

pub fn load_session(default_league: &str) -> SessionState {
    if let Ok(raw) = std::fs::read_to_string(session_path()) {
        if let Ok(parsed) = serde_json::from_str::<SessionState>(&raw) {
            return parsed;
        }
    }
    SessionState::new(default_league.to_string())
}

pub fn save_session(state: &SessionState) -> Result<(), String> {
    let dir = AppConfig::config_dir();
    std::fs::create_dir_all(&dir).map_err(|e| format!("Failed to create config dir: {e}"))?;
    let json = serde_json::to_string_pretty(state)
        .map_err(|e| format!("Failed to serialize session state: {e}"))?;
    std::fs::write(session_path(), json).map_err(|e| format!("Failed to save session state: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_hideout_and_town_zones() {
        assert!(is_hideout_or_town_zone("Felled Hideout"));
        assert!(is_hideout_or_town_zone("The Ziggurat Refuge"));
        assert!(is_hideout_or_town_zone("Clearfell Encampment"));
        assert!(!is_hideout_or_town_zone("Steaming Springs"));
        assert!(!is_hideout_or_town_zone("Freythorn"));
    }

    #[test]
    fn tracks_map_runs_deaths_and_duration() {
        let mut session = SessionState::new("Standard".to_string());
        session.record_zone_entry(
            "Felled Hideout".to_string(),
            "2026-03-01T10:00:00Z".to_string(),
        );
        session.record_zone_entry(
            "Steaming Springs".to_string(),
            "2026-03-01T10:01:00Z".to_string(),
        );
        session.record_death();
        session.record_level_up();
        session.record_zone_entry(
            "Felled Hideout".to_string(),
            "2026-03-01T10:06:30Z".to_string(),
        );

        assert_eq!(session.completed_runs.len(), 2);
        let map_run = &session.completed_runs[0];
        assert_eq!(map_run.zone, "Steaming Springs");
        assert!(!map_run.is_hideout_or_town);
        assert_eq!(map_run.duration_secs, 330);
        assert_eq!(map_run.deaths, 1);
        assert_eq!(map_run.level_ups, 1);
        assert_eq!(session.total_deaths, 1);
        assert_eq!(session.total_level_ups, 1);
    }

    #[test]
    fn records_whisper_sales_converts_currency_and_deduplicates() {
        let mut session = SessionState::new("Standard".to_string());
        let mut rates = CurrencyRates::default();
        rates.divine_to_exalted = 150.0;

        let whisper = TradeWhisperEvent {
            id: "w-1".to_string(),
            received_at: "2026/03/01 10:15:00".to_string(),
            buyer: "ExileBuyer".to_string(),
            item_name: "Headhunter Heavy Belt".to_string(),
            price_amount: "2.5".to_string(),
            price_currency: "divine".to_string(),
            league: "Standard".to_string(),
            stash_tab: "Sell".to_string(),
            left: 3,
            top: 4,
            is_quad_hint: false,
        };

        assert!(session.record_whisper(&whisper, &rates));
        assert!(!session.record_whisper(&whisper, &rates));
        assert_eq!(session.sales.len(), 1);
        assert_eq!(session.sales[0].exalted_value, Some(375.0));
        assert_eq!(session.sales[0].status, SaleStatus::Pending);

        assert!(session.set_sale_status("w-1", SaleStatus::Sold));
        assert_eq!(session.sales[0].status, SaleStatus::Sold);
    }
}
