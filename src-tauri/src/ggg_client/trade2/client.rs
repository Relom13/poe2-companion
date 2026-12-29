use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use reqwest::Client;
use tokio::sync::{Mutex, RwLock};

use super::listing_parser::parse_listing;
use super::models::{
    ApiDataWrapper, CachedSearch, CachedStashScan, EconomyPriceHint, FetchApiResponse,
    MetadataStatus, SearchApiResponse, TradeError, TradeLeague, TradeSearchRequest,
    TradeSearchResponse, TRADE2_BASE, TRADE2_WEB_BASE,
};
use super::query_builder::{
    build_trade_payload_at_level, is_query_too_complex, normalize_status_option,
    simplification_note_for_level,
};
use super::stash_parser::parse_raw_stash_entry;
use crate::ggg_client::rate_limiter::{DynamicRateLimiter, EndpointKind, RateLimitSnapshot};
use crate::ggg_client::stat_matcher::{StatDictionary, TradeStatCategory};
use crate::valuation::{
    estimate_market_price, evaluate_stash_entries, score_listings_locally,
    summarize_corrupted_jackpots, CorruptedJackpotInspection, CurrencyRates, EconomySnapshot,
    RawStashEntry, StashValuationResponse,
};

pub struct Trade2Client {
    http: Client,
    user_agent: Arc<RwLock<String>>,
    cache_dir: PathBuf,
    rate_limiter: Arc<RwLock<DynamicRateLimiter>>,
    stat_dict: Arc<RwLock<StatDictionary>>,
    leagues: Arc<RwLock<Vec<TradeLeague>>>,
    currency_rates: Arc<RwLock<CurrencyRates>>,
    economy_snapshot: Arc<RwLock<Option<EconomySnapshot>>>,
    economy_refresh_lock: Arc<Mutex<Option<Instant>>>,
    anon_pseudo_rejected_at: Arc<RwLock<Option<Instant>>>,
    search_cache: Arc<RwLock<HashMap<String, CachedSearch>>>,
    stash_cache: Arc<RwLock<HashMap<String, CachedStashScan>>>,
    search_cache_ttl: Duration,
}

/// Optional exact buyout price filter for `scan_public_stash` (e.g. `999` + `"divine"`
/// to query only a `~price 999 divine` dump tab via GGG's Trade2 API).
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StashPriceFilter {
    pub amount: f64,
    pub currency: String,
}

fn normalize_stash_price_filter(
    filter: Option<StashPriceFilter>,
) -> Result<Option<(f64, String)>, TradeError> {
    let Some(f) = filter else {
        return Ok(None);
    };
    if !f.amount.is_finite() || f.amount <= 0.0 {
        return Err(TradeError::ApiError {
            status: 400,
            message: "Dump tab price filter amount must be a positive number.".to_string(),
        });
    }
    let cur = f.currency.trim().to_ascii_lowercase();
    let slug = match cur.as_str() {
        "divine" | "div" | "divine orb" => "divine",
        "exalted" | "ex" | "exalt" | "exalted orb" => "exalted",
        "chaos" | "c" | "chaos orb" => "chaos",
        "mirror" | "mirror of kalandra" => "mirror",
        "annul" | "orb of annulment" => "annul",
        "alch" | "alchemy" | "orb of alchemy" => "alch",
        "regal" | "regal orb" => "regal",
        "vaal" | "vaal orb" => "vaal",
        _ => {
            return Err(TradeError::ApiError {
                status: 400,
                message: format!("Unsupported currency filter: `{}`.", f.currency),
            });
        }
    };
    Ok(Some((f.amount, slug.to_string())))
}

fn build_public_stash_search_payload(
    account_trimmed: &str,
    price_filter: Option<&(f64, String)>,
) -> serde_json::Value {
    let mut trade_filters = serde_json::Map::new();
    trade_filters.insert(
        "account".to_string(),
        serde_json::json!({ "input": account_trimmed }),
    );
    if let Some((amount, currency)) = price_filter {
        trade_filters.insert(
            "price".to_string(),
            serde_json::json!({
                "option": currency,
                "min": amount,
                "max": amount,
            }),
        );
    }

    serde_json::json!({
        "query": {
            "status": { "option": "any" },
            "filters": {
                "trade_filters": {
                    "filters": trade_filters
                }
            }
        },
        "sort": { "indexed": "desc" }
    })
}

impl Trade2Client {
    pub fn new(user_agent: &str, cache_dir: PathBuf) -> Result<Self, TradeError> {
        // Note: reqwest is built WITHOUT a session-cookie store to enforce strict public-only access.
        let http = Client::builder()
            .user_agent(user_agent)
            .timeout(Duration::from_secs(15))
            .gzip(true)
            .build()?;

        let rates = CurrencyRates::load_from_dir(&cache_dir);

        Ok(Self {
            http,
            user_agent: Arc::new(RwLock::new(user_agent.to_string())),
            cache_dir,
            rate_limiter: Arc::new(RwLock::new(DynamicRateLimiter::default())),
            stat_dict: Arc::new(RwLock::new(StatDictionary::default())),
            leagues: Arc::new(RwLock::new(Self::default_leagues())),
            currency_rates: Arc::new(RwLock::new(rates)),
            economy_snapshot: Arc::new(RwLock::new(None)),
            economy_refresh_lock: Arc::new(Mutex::new(None)),
            anon_pseudo_rejected_at: Arc::new(RwLock::new(None)),
            search_cache: Arc::new(RwLock::new(HashMap::new())),
            stash_cache: Arc::new(RwLock::new(HashMap::new())),
            search_cache_ttl: Duration::from_secs(300),
        })
    }

    pub async fn set_user_agent(&self, ua: String) {
        let trimmed = ua.trim();
        if !trimmed.is_empty() {
            *self.user_agent.write().await = trimmed.to_string();
        }
    }

    async fn current_user_agent(&self) -> String {
        self.user_agent.read().await.clone()
    }

    pub async fn get_currency_rates(&self) -> CurrencyRates {
        self.currency_rates.read().await.clone()
    }

    /// Zero-network lookup for the latest in-memory (or local disk-cached) economy context.
    pub async fn cached_economy_context(&self, league: &str) -> (CurrencyRates, Option<EconomySnapshot>) {
        let rates = self.currency_rates.read().await.clone();
        let league_trimmed = league.trim();
        if league_trimmed.is_empty() {
            return (rates, None);
        }

        {
            let guard = self.economy_snapshot.read().await;
            if let Some(ref snap) = *guard {
                if snap.league.eq_ignore_ascii_case(league_trimmed)
                    && !snap.unit_prices_exalted.is_empty()
                {
                    return (rates, Some(snap.clone()));
                }
            }
        }

        let loaded = EconomySnapshot::load_from_dir(&self.cache_dir, league_trimmed);
        if !loaded.unit_prices_exalted.is_empty() {
            *self.economy_snapshot.write().await = Some(loaded.clone());
            (rates, Some(loaded))
        } else {
            (rates, None)
        }
    }

    pub async fn set_currency_rates(
        &self,
        mut rates: CurrencyRates,
    ) -> Result<CurrencyRates, String> {
        if rates.divine_to_exalted <= 0.0 {
            return Err("Divine to Exalted rate must be greater than 0.".to_string());
        }
        rates.updated_at = Some(chrono::Utc::now().to_rfc3339());
        if rates.source.trim().is_empty() {
            rates.source = "manual".to_string();
        }
        rates
            .save_to_dir(&self.cache_dir)
            .map_err(|e| format!("Failed to save currency rates: {e}"))?;
        *self.currency_rates.write().await = rates.clone();
        // Invalidate cached price estimates so subsequent searches reflect updated rates
        self.search_cache.write().await.clear();
        Ok(rates)
    }

    pub async fn refresh_currency_rates(&self, league: &str) -> Result<CurrencyRates, String> {
        let ua = self.current_user_agent().await;
        let fetched = CurrencyRates::fetch_from_poe2scout(&self.http, league, Some(&ua)).await?;
        let _ = fetched.save_to_dir(&self.cache_dir);
        *self.currency_rates.write().await = fetched.clone();
        self.search_cache.write().await.clear();
        Ok(fetched)
    }

    fn default_leagues() -> Vec<TradeLeague> {
        vec![
            TradeLeague {
                id: "Standard".to_string(),
                text: "Standard".to_string(),
                realm: Some("poe2".to_string()),
            },
            TradeLeague {
                id: "Hardcore".to_string(),
                text: "Hardcore".to_string(),
                realm: Some("poe2".to_string()),
            },
        ]
    }

    pub async fn rate_limit_snapshot(&self) -> RateLimitSnapshot {
        self.rate_limiter.read().await.snapshot()
    }

    pub async fn stat_dictionary(&self) -> StatDictionary {
        self.stat_dict.read().await.clone()
    }

    pub async fn get_metadata_status(&self) -> MetadataStatus {
        let leagues = self.leagues.read().await.clone();
        let stats_count = self.stat_dict.read().await.total_entries;
        MetadataStatus {
            leagues_count: leagues.len(),
            stats_count,
            leagues,
            cached_at: None,
        }
    }

    /// Loads cached leagues & stats dictionary from disk on startup (0 network traffic).
    pub async fn load_disk_cache(&self) {
        let leagues_path = self.cache_dir.join("leagues.json");
        if let Ok(bytes) = tokio::fs::read(&leagues_path).await {
            if let Ok(parsed) = serde_json::from_slice::<Vec<TradeLeague>>(&bytes) {
                if !parsed.is_empty() {
                    *self.leagues.write().await = parsed;
                }
            }
        }

        let stats_path = self.cache_dir.join("stats.json");
        if let Ok(bytes) = tokio::fs::read(&stats_path).await {
            if let Ok(cats) = serde_json::from_slice::<Vec<TradeStatCategory>>(&bytes) {
                let dict = StatDictionary::from_categories(&cats);
                *self.stat_dict.write().await = dict;
            }
        }
    }

    /// Explicitly refreshes PoE 2 leagues & stats metadata from GGG's public API.
    pub async fn refresh_metadata(&self) -> Result<MetadataStatus, TradeError> {
        tokio::fs::create_dir_all(&self.cache_dir).await?;

        let leagues = self.fetch_leagues_online().await?;
        if !leagues.is_empty() {
            let json = serde_json::to_vec_pretty(&leagues)?;
            tokio::fs::write(self.cache_dir.join("leagues.json"), json).await?;
            *self.leagues.write().await = leagues.clone();
        }

        let stats = self.fetch_stats_online().await?;
        let json = serde_json::to_vec(&stats)?;
        tokio::fs::write(self.cache_dir.join("stats.json"), json).await?;
        let dict = StatDictionary::from_categories(&stats);
        let stats_count = dict.total_entries;
        *self.stat_dict.write().await = dict;

        Ok(MetadataStatus {
            leagues_count: leagues.len(),
            stats_count,
            leagues,
            cached_at: Some(chrono::Utc::now().to_rfc3339()),
        })
    }

    async fn fetch_leagues_online(&self) -> Result<Vec<TradeLeague>, TradeError> {
        self.acquire_slot(EndpointKind::Data).await?;
        let url = format!("{TRADE2_BASE}/data/leagues");
        let ua = self.current_user_agent().await;
        let resp = match self
            .http
            .get(url)
            .header(reqwest::header::USER_AGENT, ua)
            .send()
            .await
        {
            Ok(r) => r,
            Err(e) => {
                self.rate_limiter
                    .write()
                    .await
                    .mark_request_finished_for(EndpointKind::Data);
                return Err(e.into());
            }
        };
        let status = resp.status().as_u16();
        self.rate_limiter
            .write()
            .await
            .record_response_for(Some(EndpointKind::Data), status, resp.headers());

        if !resp.status().is_success() {
            return Err(TradeError::ApiError {
                status,
                message: resp.text().await.unwrap_or_default(),
            });
        }

        let wrapper: ApiDataWrapper<TradeLeague> = resp.json().await?;
        let filtered: Vec<TradeLeague> = wrapper
            .result
            .into_iter()
            .filter(|l| l.realm.as_deref().unwrap_or("poe2") == "poe2")
            .collect();
        Ok(filtered)
    }

    async fn fetch_stats_online(&self) -> Result<Vec<TradeStatCategory>, TradeError> {
        self.acquire_slot(EndpointKind::Data).await?;
        let url = format!("{TRADE2_BASE}/data/stats");
        let ua = self.current_user_agent().await;
        let resp = match self
            .http
            .get(url)
            .header(reqwest::header::USER_AGENT, ua)
            .send()
            .await
        {
            Ok(r) => r,
            Err(e) => {
                self.rate_limiter
                    .write()
                    .await
                    .mark_request_finished_for(EndpointKind::Data);
                return Err(e.into());
            }
        };
        let status = resp.status().as_u16();
        self.rate_limiter
            .write()
            .await
            .record_response_for(Some(EndpointKind::Data), status, resp.headers());

        if !resp.status().is_success() {
            return Err(TradeError::ApiError {
                status,
                message: resp.text().await.unwrap_or_default(),
            });
        }

        let wrapper: ApiDataWrapper<TradeStatCategory> = resp.json().await?;
        Ok(wrapper.result)
    }

    async fn acquire_slot(&self, kind: EndpointKind) -> Result<(), TradeError> {
        loop {
            let sleep_dur = {
                let mut rl = self.rate_limiter.write().await;
                if let Err(wait) = rl.check_can_send_for(kind) {
                    return Err(TradeError::RateLimited(wait));
                }
                if let Some(spacing) = rl.spacing_wait() {
                    spacing
                } else {
                    rl.mark_request_started_for(kind);
                    return Ok(());
                }
            };
            tokio::time::sleep(sleep_dur).await;
        }
    }

    /// Executes an explicit, user-triggered Trade2 search + fetch (max 10 listings) with caching.
    pub async fn search_and_fetch(
        &self,
        req: TradeSearchRequest,
    ) -> Result<TradeSearchResponse, TradeError> {
        if req.league.trim().is_empty() {
            return Err(TradeError::MissingLeague);
        }

        let cache_key = serde_json::to_string(&req)?;
        if let Some(entry) = self.search_cache.read().await.get(&cache_key) {
            if entry.created_at.elapsed() < self.search_cache_ttl {
                let mut res = entry.response.clone();
                res.cached = true;
                res.rate_limit = self.rate_limit_snapshot().await;
                return Ok(res);
            }
        }

        let league_enc = urlencoding::encode(req.league.trim());

        // Adaptive per-query complexity handling: always start at Level 0 (clean `and`,
        // max 3 stats) unless GGG recently rejected `pseudo.*` on anonymous searches (10 min TTL).
        // Escalate 0 -> 1 -> 2 -> 3 only if GGG answers HTTP 400 "Query is too complex".
        let has_pseudo_in_req = req
            .filters
            .iter()
            .any(|f| super::query_builder::is_pseudo_stat(&f.stat_id))
            || req.extra_stat_groups.iter().any(|g| {
                g.filters
                    .iter()
                    .any(|f| super::query_builder::is_pseudo_stat(&f.stat_id))
            });
        let pseudo_cooldown_active = if has_pseudo_in_req {
            self.anon_pseudo_rejected_at
                .read()
                .await
                .map(|ts| ts.elapsed() < Duration::from_secs(600))
                .unwrap_or(false)
        } else {
            false
        };
        let mut level: u8 = if pseudo_cooldown_active { 1 } else { 0 };
        let (search_resp, dropped_filters) = loop {
            let (payload, dropped_filters) = build_trade_payload_at_level(&req, level);
            let payload_has_pseudo = payload.to_string().contains("\"pseudo.");
            self.acquire_slot(EndpointKind::Search).await?;
            let search_url = format!("{TRADE2_BASE}/search/poe2/{league_enc}");
            let ua = self.current_user_agent().await;
            let resp = match self
                .http
                .post(search_url)
                .header(reqwest::header::USER_AGENT, ua)
                .json(&payload)
                .send()
                .await
            {
                Ok(r) => r,
                Err(e) => {
                    self.rate_limiter
                        .write()
                        .await
                        .mark_request_finished_for(EndpointKind::Search);
                    return Err(e.into());
                }
            };
            let status = resp.status().as_u16();
            let headers = resp.headers().clone();

            if resp.status().is_success() {
                self.rate_limiter
                    .write()
                    .await
                    .record_response_with_options(Some(EndpointKind::Search), status, &headers, true);
                break (resp, dropped_filters);
            }

            let body = resp.text().await.unwrap_or_default();
            let too_complex = is_query_too_complex(status, &body);
            if too_complex && level == 0 && payload_has_pseudo {
                *self.anon_pseudo_rejected_at.write().await = Some(Instant::now());
            }
            let will_escalate = too_complex && level < 3;
            self.rate_limiter
                .write()
                .await
                .record_response_with_options(
                    Some(EndpointKind::Search),
                    status,
                    &headers,
                    !will_escalate,
                );

            if will_escalate {
                level += 1;
                continue;
            }
            return Err(TradeError::ApiError {
                status,
                message: body,
            });
        };

        let search_data: SearchApiResponse = search_resp.json().await?;
        let trade_url = format!("{TRADE2_WEB_BASE}/{league_enc}/{}", search_data.id);
        let fetch_limit = req.fetch_limit.unwrap_or(10).clamp(10, 20);
        let ids: Vec<String> = search_data.result.into_iter().take(fetch_limit).collect();

        let mut listings = Vec::new();
        for chunk in ids.chunks(10) {
            if chunk.is_empty() {
                continue;
            }
            // Respect polite spacing & GGG fetch rate limits automatically inside acquire_slot()
            self.acquire_slot(EndpointKind::Fetch).await?;
            let fetch_url = format!(
                "{TRADE2_BASE}/fetch/{}?query={}",
                chunk.join(","),
                urlencoding::encode(&search_data.id)
            );
            let ua = self.current_user_agent().await;
            let fetch_resp = match self
                .http
                .get(fetch_url)
                .header(reqwest::header::USER_AGENT, ua)
                .send()
                .await
            {
                Ok(r) => r,
                Err(e) => {
                    self.rate_limiter
                        .write()
                        .await
                        .mark_request_finished_for(EndpointKind::Fetch);
                    if !listings.is_empty() {
                        break;
                    }
                    return Err(e.into());
                }
            };
            let fetch_status = fetch_resp.status().as_u16();
            self.rate_limiter
                .write()
                .await
                .record_response_for(Some(EndpointKind::Fetch), fetch_status, fetch_resp.headers());

            if !fetch_resp.status().is_success() {
                // If batch 2 hits rate limit or transient error after batch 1 succeeded, keep batch 1!
                if !listings.is_empty() {
                    break;
                }
                return Err(TradeError::ApiError {
                    status: fetch_status,
                    message: fetch_resp.text().await.unwrap_or_default(),
                });
            }

            let fetch_data: FetchApiResponse = fetch_resp.json().await?;
            listings.extend(fetch_data.result.into_iter().filter_map(parse_listing));
        }

        if let Some(ref acct) = req.exclude_seller_account {
            let trimmed = acct.trim();
            if !trimmed.is_empty() {
                listings.retain(|l| !l.seller_account.eq_ignore_ascii_case(trimmed));
            }
        }

        if let Some(ref profile) = req.local_scoring {
            score_listings_locally(&mut listings, profile);
        }

        let rates = self.currency_rates.read().await.clone();
        let price_estimate = estimate_market_price(&mut listings, search_data.total, &rates);
        if !req.sort_price_desc {
            listings.sort_by(|a, b| {
                a.exalted_equiv
                    .unwrap_or(f64::INFINITY)
                    .total_cmp(&b.exalted_equiv.unwrap_or(f64::INFINITY))
            });
        }

        let status_option = normalize_status_option(&req.status_option).to_string();
        let simplification_note =
            simplification_note_for_level(level, dropped_filters, req.local_scoring.is_some());
        let response = TradeSearchResponse {
            query_id: search_data.id,
            trade_url,
            status_option,
            total: search_data.total,
            cached: false,
            listings,
            price_estimate,
            rate_limit: self.rate_limit_snapshot().await,
            query_complexity_level: level,
            simplification_note,
        };

        self.search_cache.write().await.insert(
            cache_key,
            CachedSearch {
                created_at: Instant::now(),
                response: response.clone(),
            },
        );

        Ok(response)
    }

    /// 1-click user-initiated inspection of top high-value corrupted copies of a Unique item.
    pub async fn inspect_corrupted_jackpots(
        &self,
        league: String,
        item_name: String,
        item_class: String,
        base_type: String,
        status_option: String,
    ) -> Result<CorruptedJackpotInspection, TradeError> {
        let req = TradeSearchRequest {
            league,
            item_name: Some(item_name.clone()),
            base_type: None,
            category_filter: None,
            use_exact_unique: true,
            rarity_filter: None,
            min_item_level: None,
            min_quality: None,
            min_rune_sockets: None,
            min_spirit: None,
            min_total_dps: None,
            min_physical_dps: None,
            min_elemental_dps: None,
            min_armour: None,
            min_evasion: None,
            min_energy_shield: None,
            corrupted: Some(true),
            identified: None,
            exclude_seller_account: None,
            status_option,
            min_price_divine: Some(1.0),
            sort_price_desc: true,
            filters: vec![],
            extra_stat_groups: vec![],
            fetch_limit: None,
            local_scoring: None,
        };

        let resp = self.search_and_fetch(req).await?;
        let rates = self.currency_rates.read().await.clone();
        Ok(summarize_corrupted_jackpots(
            &item_name,
            &item_class,
            &base_type,
            resp.total,
            resp.trade_url,
            resp.cached,
            &resp.listings,
            &rates,
        ))
    }

    /// Scans the user's Public Stash Tabs via GGG's official Trade2 account filter
    /// (public-only, zero session cookies, strictly rate-limited in 10-item batches).
    /// When `price_filter` is set (e.g. `999` + `"divine"`), GGG returns only items
    /// priced at that exact buyout (such as a `~price 999 divine` dump tab).
    pub async fn scan_public_stash(
        &self,
        league: String,
        account_name: String,
        max_items: usize,
        price_filter: Option<StashPriceFilter>,
    ) -> Result<StashValuationResponse, TradeError> {
        let league_trimmed = league.trim().to_string();
        let account_trimmed = account_name.trim().to_string();
        if league_trimmed.is_empty() {
            return Err(TradeError::MissingLeague);
        }
        if account_trimmed.is_empty() {
            return Err(TradeError::ApiError {
                status: 400,
                message: "Please enter your PoE 2 Account Name (e.g. Name#1234).".to_string(),
            });
        }

        let normalized_price_filter = normalize_stash_price_filter(price_filter)?;
        let limit = max_items.clamp(10, 120);
        let filter_key = match &normalized_price_filter {
            Some((amt, cur)) => format!("{amt}:{cur}"),
            None => "all".to_string(),
        };
        let cache_key = format!(
            "{}|{}|{}|{}",
            league_trimmed,
            account_trimmed.to_ascii_lowercase(),
            limit,
            filter_key
        );
        if let Some(entry) = self.stash_cache.read().await.get(&cache_key) {
            if entry.created_at.elapsed() < Duration::from_secs(180) {
                let mut res = entry.response.clone();
                res.cached = true;
                res.rate_limit = self.rate_limit_snapshot().await;
                return Ok(res);
            }
        }

        let payload =
            build_public_stash_search_payload(&account_trimmed, normalized_price_filter.as_ref());

        let league_enc = urlencoding::encode(&league_trimmed);
        self.acquire_slot(EndpointKind::Search).await?;
        let search_url = format!("{TRADE2_BASE}/search/poe2/{league_enc}");
        let ua = self.current_user_agent().await;
        let search_resp = match self
            .http
            .post(search_url)
            .header(reqwest::header::USER_AGENT, ua)
            .json(&payload)
            .send()
            .await
        {
            Ok(r) => r,
            Err(e) => {
                self.rate_limiter
                    .write()
                    .await
                    .mark_request_finished_for(EndpointKind::Search);
                return Err(e.into());
            }
        };
        let search_status = search_resp.status().as_u16();
        self.rate_limiter
            .write()
            .await
            .record_response_for(Some(EndpointKind::Search), search_status, search_resp.headers());

        if !search_resp.status().is_success() {
            return Err(TradeError::ApiError {
                status: search_status,
                message: search_resp.text().await.unwrap_or_default(),
            });
        }

        let search_data: SearchApiResponse = search_resp.json().await?;
        let ids: Vec<String> = search_data.result.into_iter().take(limit).collect();

        let dict = self.stat_dict.read().await.clone();
        let mut raw_entries: Vec<RawStashEntry> = Vec::new();

        'chunks: for chunk in ids.chunks(10) {
            if chunk.is_empty() {
                continue;
            }
            let fetch_url = format!(
                "{TRADE2_BASE}/fetch/{}?query={}",
                chunk.join(","),
                urlencoding::encode(&search_data.id)
            );
            let mut retried_429 = false;
            loop {
                if let Err(TradeError::RateLimited(wait)) =
                    self.acquire_slot(EndpointKind::Fetch).await
                {
                    let snap = self.rate_limit_snapshot().await;
                    if snap.status != "circuit_open" && wait <= 25 {
                        tokio::time::sleep(Duration::from_secs(wait + 1)).await;
                        self.acquire_slot(EndpointKind::Fetch).await?;
                    } else if !raw_entries.is_empty() {
                        break 'chunks;
                    } else {
                        return Err(TradeError::RateLimited(wait));
                    }
                }
                let ua = self.current_user_agent().await;
                let fetch_resp = match self
                    .http
                    .get(&fetch_url)
                    .header(reqwest::header::USER_AGENT, ua)
                    .send()
                    .await
                {
                    Ok(r) => r,
                    Err(e) => {
                        self.rate_limiter
                            .write()
                            .await
                            .mark_request_finished_for(EndpointKind::Fetch);
                        if !raw_entries.is_empty() {
                            break 'chunks;
                        }
                        return Err(e.into());
                    }
                };
                let fetch_status = fetch_resp.status().as_u16();
                self.rate_limiter.write().await.record_response_for(
                    Some(EndpointKind::Fetch),
                    fetch_status,
                    fetch_resp.headers(),
                );

                if fetch_status == 429 && !retried_429 {
                    retried_429 = true;
                    let snap = self.rate_limit_snapshot().await;
                    let wait = if snap.wait_seconds > 0 {
                        snap.wait_seconds.clamp(2, 25)
                    } else {
                        5
                    };
                    if snap.status != "circuit_open" {
                        tokio::time::sleep(Duration::from_secs(wait + 1)).await;
                        continue;
                    }
                }

                if !fetch_resp.status().is_success() {
                    if !raw_entries.is_empty() {
                        break 'chunks;
                    }
                    return Err(TradeError::ApiError {
                        status: fetch_status,
                        message: fetch_resp.text().await.unwrap_or_default(),
                    });
                }

                let fetch_data: FetchApiResponse = fetch_resp.json().await?;
                for raw in fetch_data.result {
                    if let Some(entry) = parse_raw_stash_entry(raw, &dict) {
                        raw_entries.push(entry);
                    }
                }
                break;
            }
        }

        // Load or refresh cached public EconomySnapshot (60 min TTL, coalesced).
        let snapshot = self.load_or_refresh_economy_snapshot(&league_trimmed, 3600).await;

        let rates = self.currency_rates.read().await.clone();
        let rl_snap = self.rate_limit_snapshot().await;
        let response = evaluate_stash_entries(
            account_trimmed,
            league_trimmed,
            search_data.total,
            false,
            raw_entries,
            &rates,
            &snapshot,
            rl_snap,
        );

        self.stash_cache.write().await.insert(
            cache_key,
            CachedStashScan {
                created_at: Instant::now(),
                response: response.clone(),
            },
        );

        Ok(response)
    }

    /// Coalesced economy snapshot loader with a 5-minute negative-cache cooldown on failed fetches.
    async fn load_or_refresh_economy_snapshot(
        &self,
        league_trimmed: &str,
        max_age_secs: i64,
    ) -> EconomySnapshot {
        {
            let guard = self.economy_snapshot.read().await;
            if let Some(ref snap) = *guard {
                if snap.league.eq_ignore_ascii_case(league_trimmed) && snap.is_fresh(max_age_secs) {
                    return snap.clone();
                }
            }
        }

        let disk = EconomySnapshot::load_from_dir(&self.cache_dir, league_trimmed);
        if disk.is_fresh(max_age_secs) {
            *self.economy_snapshot.write().await = Some(disk.clone());
            return disk;
        }

        let mut last_fail = self.economy_refresh_lock.lock().await;
        // Re-check memory after acquiring lock in case another caller just refreshed it.
        {
            let guard = self.economy_snapshot.read().await;
            if let Some(ref snap) = *guard {
                if snap.league.eq_ignore_ascii_case(league_trimmed) && snap.is_fresh(max_age_secs) {
                    return snap.clone();
                }
            }
        }
        // Negative-cache cooldown (5 min) on failed/empty poe2scout fetches
        if let Some(ts) = *last_fail {
            if ts.elapsed() < Duration::from_secs(300) {
                return disk;
            }
        }

        let ua = self.current_user_agent().await;
        let fetched =
            EconomySnapshot::fetch_from_poe2scout(&self.http, league_trimmed, Some(&ua)).await;
        if !fetched.unit_prices_exalted.is_empty() {
            *last_fail = None;
            let _ = fetched.save_to_dir(&self.cache_dir);
            *self.economy_snapshot.write().await = Some(fetched.clone());
            self.sync_currency_rates_from_snapshot(&fetched).await;
            fetched
        } else {
            *last_fail = Some(Instant::now());
            disk
        }
    }

    async fn sync_currency_rates_from_snapshot(&self, fetched: &EconomySnapshot) {
        let mut rates = self.currency_rates.write().await;
        if rates.source == "manual" {
            return;
        }
        let mut updated = false;
        type RateSetter = fn(&mut CurrencyRates, f64);
        let mappings: &[(&str, RateSetter)] = &[
            ("divine orb", |r, v| r.divine_to_exalted = v),
            ("chaos orb", |r, v| r.chaos_to_exalted = v),
            ("regal orb", |r, v| r.regal_to_exalted = v),
            ("orb of alchemy", |r, v| r.alchemy_to_exalted = v),
            ("vaal orb", |r, v| r.vaal_to_exalted = v),
            ("orb of chance", |r, v| r.chance_to_exalted = v),
            ("orb of augmentation", |r, v| r.aug_to_exalted = v),
            ("orb of transmutation", |r, v| r.transmute_to_exalted = v),
            ("mirror of kalandra", |r, v| r.mirror_to_exalted = v),
            ("orb of annulment", |r, v| r.annul_to_exalted = v),
            ("artificer's orb", |r, v| r.artificer_to_exalted = v),
            ("gemcutter's prism", |r, v| r.gcp_to_exalted = v),
        ];
        for (name, setter) in mappings {
            if let Some(p) = fetched.lookup_price(name) {
                if p.is_finite() && p > 0.0 {
                    setter(&mut rates, p);
                    updated = true;
                }
            }
        }
        if updated {
            rates.updated_at = fetched.updated_at.clone().or_else(|| Some(chrono::Utc::now().to_rfc3339()));
            rates.source = format!("poe2scout ({})", fetched.league.trim());
            let _ = rates.save_to_dir(&self.cache_dir);
        }
    }

    /// Instant 0-GGG-query economy lookup using cached poe2scout snapshot and CurrencyRates.
    pub async fn lookup_economy_price(
        &self,
        league: &str,
        item_name: &str,
        base_type: &str,
    ) -> Option<EconomyPriceHint> {
        let league_trimmed = league.trim();
        if league_trimmed.is_empty() {
            return None;
        }

        let snapshot = self.load_or_refresh_economy_snapshot(league_trimmed, 3600).await;
        let rates = self.currency_rates.read().await.clone();

        let unit_exalted = snapshot
            .lookup_price(base_type)
            .or_else(|| snapshot.lookup_price(item_name))
            .or_else(|| rates.price_by_exact_name(base_type))
            .or_else(|| rates.price_by_exact_name(item_name))?;

        if !unit_exalted.is_finite() || unit_exalted <= 0.0 {
            return None;
        }

        let unit_label = rates.format_exalted(unit_exalted);
        Some(EconomyPriceHint {
            unit_exalted,
            unit_label,
            source: format!("poe2scout ({})", league_trimmed),
            updated_at: snapshot.updated_at.or(rates.updated_at),
        })
    }

    /// Returns the cached poe2scout EconomySnapshot for `league` (memory -> disk, 0 network calls).
    pub async fn get_economy_snapshot(&self, league: &str) -> EconomySnapshot {
        let league_trimmed = league.trim();
        if let Some(ref snap) = *self.economy_snapshot.read().await {
            if snap.league.eq_ignore_ascii_case(league_trimmed) && !snap.unit_prices_exalted.is_empty() {
                return snap.clone();
            }
        }
        let disk = EconomySnapshot::load_from_dir(&self.cache_dir, league_trimmed);
        if !disk.unit_prices_exalted.is_empty() {
            *self.economy_snapshot.write().await = Some(disk.clone());
        }
        disk
    }

    /// Explicitly refreshes poe2scout EconomySnapshot (Currency, Ritual Omens, Essences, Runes).
    pub async fn refresh_economy_snapshot(&self, league: &str) -> Result<EconomySnapshot, String> {
        let league_trimmed = league.trim();
        if league_trimmed.is_empty() {
            return Err("League name is empty.".to_string());
        }
        let mut last_fail = self.economy_refresh_lock.lock().await;
        let ua = self.current_user_agent().await;
        let fetched =
            EconomySnapshot::fetch_from_poe2scout(&self.http, league_trimmed, Some(&ua)).await;
        if fetched.unit_prices_exalted.is_empty() {
            *last_fail = Some(Instant::now());
            return Err(format!(
                "Could not fetch crafting economy prices for league `{league_trimmed}` from poe2scout."
            ));
        }
        *last_fail = None;
        let _ = fetched.save_to_dir(&self.cache_dir);
        *self.economy_snapshot.write().await = Some(fetched.clone());
        self.sync_currency_rates_from_snapshot(&fetched).await;
        self.search_cache.write().await.clear();
        Ok(fetched)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn public_stash_payload_omits_price_when_filter_is_none() {
        let payload = build_public_stash_search_payload("Exile#1234", None);
        let trade = &payload["query"]["filters"]["trade_filters"]["filters"];
        assert_eq!(trade["account"]["input"], "Exile#1234");
        assert!(trade.get("price").is_none());
    }

    #[test]
    fn public_stash_payload_sets_exact_price_when_filter_is_present() {
        let norm = normalize_stash_price_filter(Some(StashPriceFilter {
            amount: 999.0,
            currency: "Divine".to_string(),
        }))
        .unwrap();
        let payload = build_public_stash_search_payload("Exile#1234", norm.as_ref());
        let price = &payload["query"]["filters"]["trade_filters"]["filters"]["price"];
        assert_eq!(price["option"], "divine");
        assert_eq!(price["min"], 999.0);
        assert_eq!(price["max"], 999.0);
    }

    #[test]
    fn normalize_rejects_invalid_amount_or_currency() {
        assert!(normalize_stash_price_filter(Some(StashPriceFilter {
            amount: 0.0,
            currency: "divine".to_string(),
        }))
        .is_err());
        assert!(normalize_stash_price_filter(Some(StashPriceFilter {
            amount: 10.0,
            currency: "invalid_orb".to_string(),
        }))
        .is_err());
    }
}
