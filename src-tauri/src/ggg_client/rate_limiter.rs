use std::collections::{BTreeMap, HashMap, VecDeque};
use std::time::{Duration, Instant};

use reqwest::header::HeaderMap;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EndpointKind {
    Search,
    Fetch,
    Data,
}

impl EndpointKind {
    pub fn default_policy_key(self) -> &'static str {
        match self {
            EndpointKind::Search => "trade-search-request-limit",
            EndpointKind::Fetch => "trade-fetch-request-limit",
            EndpointKind::Data => "trade-data-request-limit",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RateRule {
    pub scope: String,
    pub max_hits: u32,
    pub period_secs: u64,
    pub penalty_secs: u64,
    pub current_hits: u32,
    pub active_penalty_secs: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RateLimitSnapshot {
    pub policy: String,
    pub status: String, // "ready" | "throttled" | "circuit_open"
    pub wait_seconds: u64,
    pub consecutive_errors: u32,
    pub rules: Vec<RateRule>,
    pub last_updated: Option<String>,
}

#[derive(Debug, Default)]
struct PolicyBucket {
    rules: Vec<RateRule>,
    blocked_until: Option<Instant>,
    hit_timestamps: VecDeque<Instant>,
}

impl PolicyBucket {
    fn prune_old_hits(&mut self, now: Instant) {
        let max_keep = Duration::from_secs(900);
        while let Some(&front) = self.hit_timestamps.front() {
            if now.saturating_duration_since(front) > max_keep {
                self.hit_timestamps.pop_front();
            } else {
                break;
            }
        }
    }

    fn extend_block(&mut self, now: Instant, secs: u64) {
        if secs == 0 {
            return;
        }
        let candidate = now + Duration::from_secs(secs);
        self.blocked_until = match self.blocked_until {
            Some(existing) if existing > candidate => Some(existing),
            _ => Some(candidate),
        };
    }

    fn remaining_wait_secs(&self, now: Instant) -> u64 {
        self.blocked_until
            .and_then(|u| {
                if u > now {
                    Some((u - now).as_secs().max(1))
                } else {
                    None
                }
            })
            .unwrap_or(0)
    }

    fn highest_load_ratio(&self) -> f64 {
        self.rules
            .iter()
            .filter(|r| r.max_hits > 0)
            .map(|r| r.current_hits as f64 / r.max_hits as f64)
            .fold(0.0_f64, f64::max)
    }
}

/// Dynamic rate-limiter & circuit breaker enforcing GGG's API guidelines.
/// Tracks sliding-window quotas independently per GGG policy (`trade-search-request-limit`,
/// `trade-fetch-request-limit`, etc.) so `/fetch` responses never overwrite `/search` counters.
#[derive(Debug)]
pub struct DynamicRateLimiter {
    last_policy: String,
    buckets: BTreeMap<String, PolicyBucket>,
    endpoint_policies: [Option<String>; 3],
    in_flight: [u32; 3],
    recent_400_timestamps: VecDeque<Instant>,
    global_blocked_until: Option<Instant>,
    consecutive_client_errors: u32,
    last_updated: Option<String>,
    min_spacing: Duration,
    last_request_at: Option<Instant>,
}

impl Default for DynamicRateLimiter {
    fn default() -> Self {
        Self {
            last_policy: "default".to_string(),
            buckets: BTreeMap::new(),
            endpoint_policies: [None, None, None],
            in_flight: [0, 0, 0],
            recent_400_timestamps: VecDeque::new(),
            global_blocked_until: None,
            consecutive_client_errors: 0,
            last_updated: None,
            // Conservative baseline spacing between explicit user requests
            min_spacing: Duration::from_millis(850),
            last_request_at: None,
        }
    }
}

impl DynamicRateLimiter {
    fn endpoint_idx(kind: EndpointKind) -> usize {
        match kind {
            EndpointKind::Search => 0,
            EndpointKind::Fetch => 1,
            EndpointKind::Data => 2,
        }
    }

    fn policy_key_for(&self, kind: EndpointKind) -> String {
        self.endpoint_policies[Self::endpoint_idx(kind)]
            .clone()
            .unwrap_or_else(|| kind.default_policy_key().to_string())
    }

    fn global_wait_secs(&self, now: Instant) -> u64 {
        self.global_blocked_until
            .and_then(|u| {
                if u > now {
                    Some((u - now).as_secs().max(1))
                } else {
                    None
                }
            })
            .unwrap_or(0)
    }

    /// Returns how long to wait if any global block or policy safety margin is active.
    pub fn check_can_send(&self) -> Result<(), u64> {
        let now = Instant::now();
        let mut wait = self.global_wait_secs(now);
        for bucket in self.buckets.values() {
            wait = wait.max(bucket.remaining_wait_secs(now));
        }
        if wait > 0 {
            Err(wait)
        } else {
            Ok(())
        }
    }

    /// Checks whether a specific endpoint (`Search`, `Fetch`, or `Data`) can send right now.
    pub fn check_can_send_for(&self, kind: EndpointKind) -> Result<(), u64> {
        let now = Instant::now();
        let mut wait = self.global_wait_secs(now);
        let key = self.policy_key_for(kind);
        let in_flight = self.in_flight[Self::endpoint_idx(kind)];
        if let Some(bucket) = self.buckets.get(&key) {
            wait = wait.max(bucket.remaining_wait_secs(now));
            if wait == 0 && in_flight > 0 {
                let would_exceed = bucket
                    .rules
                    .iter()
                    .any(|r| r.max_hits > 0 && r.current_hits + in_flight >= r.max_hits);
                if would_exceed {
                    wait = 2;
                }
            }
        }
        if wait > 0 {
            Err(wait)
        } else {
            Ok(())
        }
    }

    /// Returns the remaining polite baseline spacing between consecutive HTTP requests.
    pub fn spacing_wait(&self) -> Option<Duration> {
        let now = Instant::now();
        self.last_request_at.and_then(|last| {
            let elapsed = now.saturating_duration_since(last);
            if elapsed < self.min_spacing {
                Some(self.min_spacing - elapsed)
            } else {
                None
            }
        })
    }

    pub fn mark_request_started(&mut self) {
        self.last_request_at = Some(Instant::now());
    }

    pub fn mark_request_started_for(&mut self, kind: EndpointKind) {
        let idx = Self::endpoint_idx(kind);
        self.in_flight[idx] = self.in_flight[idx].saturating_add(1);
        self.last_request_at = Some(Instant::now());
    }

    pub fn mark_request_finished_for(&mut self, kind: EndpointKind) {
        let idx = Self::endpoint_idx(kind);
        self.in_flight[idx] = self.in_flight[idx].saturating_sub(1);
    }

    pub fn snapshot(&self) -> RateLimitSnapshot {
        let now = Instant::now();
        let global_wait = self.global_wait_secs(now);

        // Surface the most constrained policy bucket (longest active wait, then highest load ratio,
        // preferring trade-search-request-limit when tied).
        let selected = self
            .buckets
            .iter()
            .max_by(|(k_a, b_a), (k_b, b_b)| {
                let w_a = b_a.remaining_wait_secs(now);
                let w_b = b_b.remaining_wait_secs(now);
                w_a.cmp(&w_b)
                    .then_with(|| {
                        b_a.highest_load_ratio()
                            .partial_cmp(&b_b.highest_load_ratio())
                            .unwrap_or(std::cmp::Ordering::Equal)
                    })
                    .then_with(|| {
                        let a_is_search = k_a.contains("search");
                        let b_is_search = k_b.contains("search");
                        a_is_search.cmp(&b_is_search)
                    })
            });

        let (policy, rules, bucket_wait) = match selected {
            Some((name, bucket)) => (
                name.clone(),
                bucket.rules.clone(),
                bucket.remaining_wait_secs(now),
            ),
            None => (self.last_policy.clone(), Vec::new(), 0),
        };

        let wait_seconds = global_wait.max(bucket_wait);

        let status = if wait_seconds > 0 && self.consecutive_client_errors >= 2 {
            "circuit_open"
        } else if wait_seconds > 0 {
            "throttled"
        } else {
            "ready"
        };

        RateLimitSnapshot {
            policy,
            status: status.to_string(),
            wait_seconds,
            consecutive_errors: self.consecutive_client_errors,
            rules,
            last_updated: self.last_updated.clone(),
        }
    }

    pub fn record_response(&mut self, status_code: u16, headers: &HeaderMap) {
        self.record_response_with_options(None, status_code, headers, true);
    }

    pub fn record_response_for(
        &mut self,
        endpoint: Option<EndpointKind>,
        status_code: u16,
        headers: &HeaderMap,
    ) {
        self.record_response_with_options(endpoint, status_code, headers, true);
    }

    pub fn record_response_with_options(
        &mut self,
        endpoint: Option<EndpointKind>,
        status_code: u16,
        headers: &HeaderMap,
        count_as_client_error: bool,
    ) {
        let now = Instant::now();
        self.last_updated = Some(chrono::Utc::now().to_rfc3339());
        if let Some(kind) = endpoint {
            let idx = Self::endpoint_idx(kind);
            self.in_flight[idx] = self.in_flight[idx].saturating_sub(1);
        }

        let header_policy = headers
            .get("x-rate-limit-policy")
            .and_then(|v| v.to_str().ok())
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(String::from);

        let policy_key = match (&header_policy, endpoint) {
            (Some(p), Some(kind)) => {
                self.endpoint_policies[Self::endpoint_idx(kind)] = Some(p.clone());
                p.clone()
            }
            (Some(p), None) => p.clone(),
            (None, Some(kind)) => self.policy_key_for(kind),
            (None, None) => self.last_policy.clone(),
        };
        self.last_policy = policy_key.clone();

        let parsed_rules = parse_rate_limit_headers(headers);
        if !parsed_rules.is_empty() {
            let bucket = self.buckets.entry(policy_key).or_default();
            bucket.prune_old_hits(now);
            bucket.hit_timestamps.push_back(now);

            let mut max_needed_wait = 0u64;
            for rule in &parsed_rules {
                if rule.active_penalty_secs > 0 {
                    max_needed_wait = max_needed_wait.max(rule.active_penalty_secs + 1);
                } else if rule.max_hits > 0 && rule.current_hits + 1 >= rule.max_hits {
                    // Leave a 1-hit safety margin before hitting GGG's ceiling across ALL windows
                    // (e.g. 5:10:60, 15:60:300, 30:300:1800).
                    let safe_ceiling = rule.max_hits.saturating_sub(1).max(1) as usize;
                    let window_dur = Duration::from_secs(rule.period_secs);
                    let in_window: Vec<Instant> = bucket
                        .hit_timestamps
                        .iter()
                        .copied()
                        .filter(|ts| now.saturating_duration_since(*ts) <= window_dur)
                        .collect();

                    let wait = if in_window.len() >= safe_ceiling {
                        // Exact remaining time until the oldest of the `safe_ceiling` hits expires,
                        // plus a 2-second cushion for network/clock skew.
                        let idx_to_expire = in_window.len() - safe_ceiling;
                        let age = now.saturating_duration_since(in_window[idx_to_expire]);
                        window_dur.saturating_sub(age).as_secs().saturating_add(2)
                    } else if rule.period_secs <= 15 {
                        rule.period_secs.saturating_add(1)
                    } else if rule.current_hits >= rule.max_hits {
                        // Already at GGG's ceiling from prior/external hits (unknown expiry):
                        // cap fallback at 60s instead of locking out half a long window (e.g. 600s).
                        rule.period_secs.div_ceil(2).clamp(20, 60)
                    } else {
                        // 1 hit of safety margin still remains from prior/external hits:
                        // cap fallback at 25s so one safe probe can refresh GGG's live state.
                        rule.period_secs.div_ceil(2).clamp(15, 25)
                    };
                    max_needed_wait = max_needed_wait.max(wait);
                }
            }
            if max_needed_wait > 0 {
                bucket.extend_block(now, max_needed_wait);
            }
            bucket.rules = parsed_rules;
        }

        if status_code == 400 {
            let window = Duration::from_secs(60);
            while let Some(&front) = self.recent_400_timestamps.front() {
                if now.saturating_duration_since(front) > window {
                    self.recent_400_timestamps.pop_front();
                } else {
                    break;
                }
            }
            self.recent_400_timestamps.push_back(now);
            if self.recent_400_timestamps.len() > 4 {
                // Preventive short cooldown even for escalated complexity 400s
                self.extend_global_block(now, 15);
            }
        }

        if status_code == 429 {
            let retry_after = headers
                .get("retry-after")
                .and_then(|v| v.to_str().ok())
                .and_then(|s| s.trim().parse::<u64>().ok())
                .unwrap_or(30);
            self.extend_global_block(now, retry_after.max(10) + 1);
        } else if count_as_client_error && (400..500).contains(&status_code) {
            self.consecutive_client_errors += 1;
            // Circuit breaker on repeated malformed 4xx to protect user IP/account standing.
            if self.consecutive_client_errors >= 2 {
                let backoff = 15u64 * 2u64.pow((self.consecutive_client_errors - 2).min(4));
                self.extend_global_block(now, backoff.min(300));
            }
        } else if (200..300).contains(&status_code) {
            self.consecutive_client_errors = 0;
        }
    }

    fn extend_global_block(&mut self, now: Instant, secs: u64) {
        let candidate = now + Duration::from_secs(secs);
        self.global_blocked_until = match self.global_blocked_until {
            Some(existing) if existing > candidate => Some(existing),
            _ => Some(candidate),
        };
    }
}

pub fn parse_rate_limit_headers(headers: &HeaderMap) -> Vec<RateRule> {
    let rules_header = headers
        .get("x-rate-limit-rules")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");

    let mut out = Vec::new();
    let header_map: HashMap<String, String> = headers
        .iter()
        .filter_map(|(k, v)| v.to_str().ok().map(|s| (k.as_str().to_ascii_lowercase(), s.to_string())))
        .collect();

    for scope in rules_header.split(',').map(str::trim).filter(|s| !s.is_empty()) {
        let scope_lc = scope.to_ascii_lowercase();
        let limit_key = format!("x-rate-limit-{scope_lc}");
        let state_key = format!("x-rate-limit-{scope_lc}-state");

        let limits: Vec<&str> = header_map
            .get(&limit_key)
            .map(|s| s.split(',').map(str::trim).collect())
            .unwrap_or_default();
        let states: Vec<&str> = header_map
            .get(&state_key)
            .map(|s| s.split(',').map(str::trim).collect())
            .unwrap_or_default();

        for (idx, lim) in limits.iter().enumerate() {
            let l_parts: Vec<u64> = lim.split(':').filter_map(|p| p.parse().ok()).collect();
            if l_parts.len() != 3 {
                continue;
            }
            let s_parts: Vec<u64> = states
                .get(idx)
                .map(|s| s.split(':').filter_map(|p| p.parse().ok()).collect())
                .unwrap_or_else(|| vec![0, l_parts[1], 0]);

            out.push(RateRule {
                scope: scope.to_string(),
                max_hits: l_parts[0] as u32,
                period_secs: l_parts[1],
                penalty_secs: l_parts[2],
                current_hits: *s_parts.first().unwrap_or(&0) as u32,
                active_penalty_secs: *s_parts.get(2).unwrap_or(&0),
            });
        }
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use reqwest::header::HeaderValue;

    #[test]
    fn parses_ggg_triplet_headers_and_triggers_safety_margin() {
        let mut headers = HeaderMap::new();
        headers.insert("x-rate-limit-policy", HeaderValue::from_static("trade-search-request-limit"));
        headers.insert("x-rate-limit-rules", HeaderValue::from_static("Ip"));
        headers.insert("x-rate-limit-ip", HeaderValue::from_static("5:10:60,15:60:300"));
        headers.insert("x-rate-limit-ip-state", HeaderValue::from_static("4:10:0,6:60:0"));

        let mut rl = DynamicRateLimiter::default();
        rl.record_response(200, &headers);

        let snap = rl.snapshot();
        assert_eq!(snap.policy, "trade-search-request-limit");
        assert_eq!(snap.rules.len(), 2);
        assert_eq!(snap.rules[0].max_hits, 5);
        assert_eq!(snap.rules[0].current_hits, 4);
        assert_eq!(snap.status, "throttled");
        assert!(snap.wait_seconds > 0);
    }

    #[test]
    fn opens_circuit_breaker_on_repeated_4xx() {
        let mut headers = HeaderMap::new();
        let mut rl = DynamicRateLimiter::default();
        rl.record_response(400, &headers);
        assert_eq!(rl.snapshot().status, "ready");
        rl.record_response(400, &headers);
        assert_eq!(rl.snapshot().status, "circuit_open");
        assert!(rl.check_can_send().is_err());

        headers.insert("retry-after", HeaderValue::from_static("45"));
        rl.record_response(429, &headers);
        assert!(rl.snapshot().wait_seconds >= 40);
    }

    #[test]
    fn fetch_headers_do_not_clobber_search_policy_throttle() {
        let mut search_headers = HeaderMap::new();
        search_headers.insert(
            "x-rate-limit-policy",
            HeaderValue::from_static("trade-search-request-limit"),
        );
        search_headers.insert("x-rate-limit-rules", HeaderValue::from_static("Ip"));
        search_headers.insert(
            "x-rate-limit-ip",
            HeaderValue::from_static("5:10:60,15:60:300"),
        );
        search_headers.insert(
            "x-rate-limit-ip-state",
            HeaderValue::from_static("2:10:0,14:60:0"),
        );

        let mut fetch_headers = HeaderMap::new();
        fetch_headers.insert(
            "x-rate-limit-policy",
            HeaderValue::from_static("trade-fetch-request-limit"),
        );
        fetch_headers.insert("x-rate-limit-rules", HeaderValue::from_static("Ip"));
        fetch_headers.insert("x-rate-limit-ip", HeaderValue::from_static("12:4:10"));
        fetch_headers.insert("x-rate-limit-ip-state", HeaderValue::from_static("1:4:0"));

        let mut rl = DynamicRateLimiter::default();
        rl.record_response_for(Some(EndpointKind::Search), 200, &search_headers);
        rl.record_response_for(Some(EndpointKind::Fetch), 200, &fetch_headers);

        // Fetch is still allowed immediately, while Search stays protected by its 60s window safety margin!
        assert!(rl.check_can_send_for(EndpointKind::Fetch).is_ok());
        let search_wait = rl.check_can_send_for(EndpointKind::Search).unwrap_err();
        assert!(search_wait >= 15);
        assert_eq!(rl.snapshot().policy, "trade-search-request-limit");
        assert_eq!(rl.snapshot().status, "throttled");
    }

    #[test]
    fn complexity_escalation_400s_do_not_open_circuit_breaker() {
        let headers = HeaderMap::new();
        let mut rl = DynamicRateLimiter::default();

        rl.record_response_with_options(Some(EndpointKind::Search), 400, &headers, false);
        rl.record_response_with_options(Some(EndpointKind::Search), 400, &headers, false);
        assert_eq!(rl.snapshot().status, "ready");
        assert_eq!(rl.snapshot().consecutive_errors, 0);
        assert!(rl.check_can_send_for(EndpointKind::Search).is_ok());

        rl.record_response_with_options(Some(EndpointKind::Search), 400, &headers, true);
        assert_eq!(rl.snapshot().status, "ready");
        assert_eq!(rl.snapshot().consecutive_errors, 1);

        rl.record_response_with_options(Some(EndpointKind::Search), 400, &headers, true);
        assert_eq!(rl.snapshot().status, "circuit_open");
        assert_eq!(rl.snapshot().consecutive_errors, 2);
        assert!(rl.check_can_send_for(EndpointKind::Search).is_err());
    }

    #[test]
    fn long_window_without_local_history_caps_preventive_fallback_but_obeys_real_penalties() {
        let mut rl = DynamicRateLimiter::default();

        // Case 1: 1 hit below ceiling on a 1200s window (external/prior hits) -> capped at <= 25s
        let mut margin_headers = HeaderMap::new();
        margin_headers.insert(
            "x-rate-limit-policy",
            HeaderValue::from_static("trade-search-request-limit"),
        );
        margin_headers.insert("x-rate-limit-rules", HeaderValue::from_static("Ip"));
        margin_headers.insert("x-rate-limit-ip", HeaderValue::from_static("30:1200:600"));
        margin_headers.insert("x-rate-limit-ip-state", HeaderValue::from_static("29:1200:0"));
        rl.record_response_for(Some(EndpointKind::Search), 200, &margin_headers);
        let wait_margin = rl.check_can_send_for(EndpointKind::Search).unwrap_err();
        assert!((15..=25).contains(&wait_margin), "got {wait_margin}s");

        // Case 2: At ceiling (30/30) without local history -> capped at <= 60s
        let mut rl_ceiling = DynamicRateLimiter::default();
        let mut ceiling_headers = margin_headers.clone();
        ceiling_headers.insert("x-rate-limit-ip-state", HeaderValue::from_static("30:1200:0"));
        rl_ceiling.record_response_for(Some(EndpointKind::Search), 200, &ceiling_headers);
        let wait_ceiling = rl_ceiling.check_can_send_for(EndpointKind::Search).unwrap_err();
        assert!((20..=60).contains(&wait_ceiling), "got {wait_ceiling}s");

        // Case 3: Real GGG active penalty (600s) -> obeyed in full without capping
        let mut rl_penalty = DynamicRateLimiter::default();
        let mut penalty_headers = margin_headers;
        penalty_headers.insert("x-rate-limit-ip-state", HeaderValue::from_static("31:1200:600"));
        rl_penalty.record_response_for(Some(EndpointKind::Search), 429, &penalty_headers);
        let wait_penalty = rl_penalty.check_can_send_for(EndpointKind::Search).unwrap_err();
        assert!(wait_penalty >= 600, "got {wait_penalty}s");
    }

    #[test]
    fn sliding_window_400_cooldown_and_in_flight_tracking() {
        let headers = HeaderMap::new();
        let mut rl = DynamicRateLimiter::default();

        for _ in 0..4 {
            rl.record_response_with_options(Some(EndpointKind::Search), 400, &headers, false);
        }
        assert!(rl.check_can_send_for(EndpointKind::Search).is_ok());

        // 5th HTTP 400 within 60s trips preventive cooldown even if escalated
        rl.record_response_with_options(Some(EndpointKind::Search), 400, &headers, false);
        assert!(rl.check_can_send_for(EndpointKind::Search).is_err());

        // In-flight tracking prevents concurrent bursts from breaching max_hits
        let mut rl2 = DynamicRateLimiter::default();
        let mut h = HeaderMap::new();
        h.insert(
            "x-rate-limit-policy",
            HeaderValue::from_static("trade-search-request-limit"),
        );
        h.insert("x-rate-limit-rules", HeaderValue::from_static("Ip"));
        h.insert("x-rate-limit-ip", HeaderValue::from_static("5:10:60"));
        h.insert("x-rate-limit-ip-state", HeaderValue::from_static("3:10:0"));
        rl2.record_response_for(Some(EndpointKind::Search), 200, &h);
        assert!(rl2.check_can_send_for(EndpointKind::Search).is_ok());
        rl2.mark_request_started_for(EndpointKind::Search);
        rl2.mark_request_started_for(EndpointKind::Search);
        assert!(rl2.check_can_send_for(EndpointKind::Search).is_err());
        rl2.mark_request_finished_for(EndpointKind::Search);
        assert!(rl2.check_can_send_for(EndpointKind::Search).is_ok());
    }
}
