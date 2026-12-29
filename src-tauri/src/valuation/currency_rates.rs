use std::path::Path;

use reqwest::Client;
use serde::{Deserialize, Serialize};

fn default_mirror_rate() -> f64 {
    80000.0
}

fn default_annul_rate() -> f64 {
    8.0
}

fn default_artificer_rate() -> f64 {
    0.40
}

fn default_gcp_rate() -> f64 {
    2.0
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CurrencyRates {
    pub divine_to_exalted: f64,
    pub chaos_to_exalted: f64,
    pub regal_to_exalted: f64,
    pub alchemy_to_exalted: f64,
    pub vaal_to_exalted: f64,
    pub chance_to_exalted: f64,
    pub aug_to_exalted: f64,
    pub transmute_to_exalted: f64,
    #[serde(default = "default_mirror_rate")]
    pub mirror_to_exalted: f64,
    #[serde(default = "default_annul_rate")]
    pub annul_to_exalted: f64,
    #[serde(default = "default_artificer_rate")]
    pub artificer_to_exalted: f64,
    #[serde(default = "default_gcp_rate")]
    pub gcp_to_exalted: f64,
    pub updated_at: Option<String>,
    pub source: String,
}

impl Default for CurrencyRates {
    fn default() -> Self {
        Self {
            divine_to_exalted: 100.0,
            chaos_to_exalted: 2.0,
            regal_to_exalted: 0.25,
            alchemy_to_exalted: 0.30,
            vaal_to_exalted: 0.70,
            chance_to_exalted: 1.50,
            aug_to_exalted: 0.05,
            transmute_to_exalted: 0.03,
            mirror_to_exalted: default_mirror_rate(),
            annul_to_exalted: default_annul_rate(),
            artificer_to_exalted: default_artificer_rate(),
            gcp_to_exalted: default_gcp_rate(),
            updated_at: None,
            source: "default".to_string(),
        }
    }
}

impl CurrencyRates {
    pub fn load_from_dir(cache_dir: &Path) -> Self {
        let path = cache_dir.join("currency_rates.json");
        if let Ok(raw) = std::fs::read_to_string(path) {
            if let Ok(parsed) = serde_json::from_str::<CurrencyRates>(&raw) {
                if parsed.divine_to_exalted > 0.0 {
                    return parsed;
                }
            }
        }
        Self::default()
    }

    pub fn save_to_dir(&self, cache_dir: &Path) -> Result<(), std::io::Error> {
        std::fs::create_dir_all(cache_dir)?;
        let json = serde_json::to_string_pretty(self)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        std::fs::write(cache_dir.join("currency_rates.json"), json)
    }

    /// Returns true if rates should be auto-refreshed for the active league.
    /// Respects explicit `"manual"` overrides unless the league changed or max_age_secs passed.
    pub fn should_auto_refresh(&self, league: &str, max_age_secs: i64) -> bool {
        if self.source == "default" {
            return true;
        }
        if self.source.starts_with("poe2scout (") {
            let expected = format!("poe2scout ({})", league.trim());
            if !self.source.eq_ignore_ascii_case(&expected) {
                return true;
            }
        }
        if self.source == "manual" {
            return false;
        }
        let Some(ref ts) = self.updated_at else {
            return true;
        };
        let Ok(dt) = chrono::DateTime::parse_from_rfc3339(ts) else {
            return true;
        };
        let age = chrono::Utc::now().signed_duration_since(dt).num_seconds();
        age < 0 || age >= max_age_secs
    }

    /// Converts a listing price in any PoE 2 currency into Exalted Orb equivalents.
    pub fn to_exalted(&self, amount: f64, currency: &str) -> Option<f64> {
        if !amount.is_finite() || amount < 0.0 {
            return None;
        }
        let mult = match currency.trim().to_ascii_lowercase().as_str() {
            "exalted" | "exalt" | "ex" => 1.0,
            "divine" | "div" => self.divine_to_exalted,
            "chaos" => self.chaos_to_exalted,
            "regal" => self.regal_to_exalted,
            "alchemy" | "alch" => self.alchemy_to_exalted,
            "vaal" => self.vaal_to_exalted,
            "chance" => self.chance_to_exalted,
            "aug" | "augmentation" => self.aug_to_exalted,
            "transmute" | "transmutation" => self.transmute_to_exalted,
            "annul" | "annulment" => self.annul_to_exalted,
            "artificer" => self.artificer_to_exalted,
            "gcp" => self.gcp_to_exalted,
            "mirror" => {
                if self.mirror_to_exalted > 0.0 {
                    self.mirror_to_exalted
                } else {
                    self.divine_to_exalted * 800.0
                }
            }
            _ => return None,
        };
        Some(((amount * mult) * 100.0).round() / 100.0)
    }

    /// Exact lowercase lookup for the 13 base PoE 2 currencies (NEVER substring `.contains()`).
    pub fn price_by_exact_name(&self, name: &str) -> Option<f64> {
        match name.trim().to_ascii_lowercase().as_str() {
            "exalted orb" => Some(1.0),
            "divine orb" => Some(self.divine_to_exalted),
            "chaos orb" => Some(self.chaos_to_exalted),
            "regal orb" => Some(self.regal_to_exalted),
            "orb of alchemy" => Some(self.alchemy_to_exalted),
            "vaal orb" => Some(self.vaal_to_exalted),
            "orb of chance" => Some(self.chance_to_exalted),
            "orb of augmentation" => Some(self.aug_to_exalted),
            "orb of transmutation" => Some(self.transmute_to_exalted),
            "orb of annulment" => Some(self.annul_to_exalted),
            "artificer's orb" => Some(self.artificer_to_exalted),
            "gemcutter's prism" => Some(self.gcp_to_exalted),
            "mirror of kalandra" => Some(self.mirror_to_exalted),
            _ => None,
        }
    }

    /// Formats an Exalted-equivalent value cleanly into Exalted or Divine display text.
    pub fn format_exalted(&self, exalted: f64) -> String {
        if self.divine_to_exalted > 0.0 && exalted >= self.divine_to_exalted {
            let divs = exalted / self.divine_to_exalted;
            if divs >= 10.0 {
                format!("{:.0} Divine", divs)
            } else {
                format!("{:.1} Divine", divs)
            }
        } else if exalted >= 10.0 {
            format!("{:.0} Exalted", exalted)
        } else if exalted >= 1.0 {
            format!("{:.1} Exalted", exalted)
        } else {
            format!("{:.2} Exalted", exalted)
        }
    }

    /// Optional public economy sync via POE2 Scout (public JSON endpoint, honest User-Agent, zero cookies).
    pub async fn fetch_from_poe2scout(
        http: &Client,
        league: &str,
        user_agent: Option<&str>,
    ) -> Result<Self, String> {
        let league_enc = urlencoding::encode(league.trim());
        let candidate_urls = [
            format!("https://api.poe2scout.com/poe2/Leagues/{league_enc}/Currencies/ByCategory?category=Currency"),
            format!("https://poe2scout.com/api/items/currency/currency?league={league_enc}"),
        ];

        let mut last_err = String::from("Unable to reach poe2scout API.");
        let mut parsed_body: Option<(serde_json::Value, String)> = None;

        for url in &candidate_urls {
            let mut req = http.get(url).header("Accept", "application/json");
            if let Some(ua) = user_agent {
                req = req.header(reqwest::header::USER_AGENT, ua);
            }
            let resp = match req.send().await {
                Ok(r) => r,
                Err(e) => {
                    last_err = format!("Failed to reach {url}: {e}");
                    continue;
                }
            };

            let status = resp.status();
            let content_type = resp
                .headers()
                .get(reqwest::header::CONTENT_TYPE)
                .and_then(|v| v.to_str().ok())
                .unwrap_or("unknown")
                .to_string();

            let raw_text = match resp.text().await {
                Ok(t) => t,
                Err(e) => {
                    last_err = format!("Failed to read response from {url}: {e}");
                    continue;
                }
            };

            if !status.is_success() {
                last_err = format!("poe2scout returned HTTP {} ({url})", status.as_u16());
                continue;
            }

            match serde_json::from_str::<serde_json::Value>(&raw_text) {
                Ok(json) => {
                    parsed_body = Some((json, url.clone()));
                    break;
                }
                Err(e) => {
                    let snippet: String = raw_text.trim().chars().take(120).collect();
                    last_err = format!(
                        "Non-JSON response from {url} (Content-Type: {content_type}): {e}. Body starts with: {snippet}"
                    );
                }
            }
        }

        let Some((body, used_url)) = parsed_body else {
            return Err(last_err);
        };

        let mut entries: Vec<&serde_json::Value> = Vec::new();
        collect_item_objects(&body, &mut entries);

        if entries.is_empty() {
            let preview: String = body.to_string().chars().take(220).collect();
            return Err(format!(
                "No item arrays found in poe2scout response from {used_url}. Preview: {preview}"
            ));
        }

        let mut next = Self::default();
        let mut matched_any = false;

        for entry in entries {
            let api_id = get_str_ci(entry, &["apiId", "id"])
                .unwrap_or("")
                .to_ascii_lowercase();
            let text = get_str_ci(entry, &["text", "name"])
                .unwrap_or("")
                .to_ascii_lowercase();
            let Some(p) = extract_exalted_price(entry) else {
                continue;
            };

            // STRICT exact matching only! In PoE 2, "Greater Regal Orb" / "Perfect Chaos Orb" / etc.
            // contain "regal orb" / "chaos orb" and would overwrite the base currency rate if we used .contains()!
            if api_id == "divine" || text == "divine orb" {
                next.divine_to_exalted = p;
                matched_any = true;
            } else if api_id == "chaos" || text == "chaos orb" {
                next.chaos_to_exalted = p;
                matched_any = true;
            } else if api_id == "regal" || text == "regal orb" {
                next.regal_to_exalted = p;
                matched_any = true;
            } else if api_id == "alch" || api_id == "alchemy" || text == "orb of alchemy" {
                next.alchemy_to_exalted = p;
                matched_any = true;
            } else if api_id == "vaal" || text == "vaal orb" {
                next.vaal_to_exalted = p;
                matched_any = true;
            } else if api_id == "chance" || text == "orb of chance" {
                next.chance_to_exalted = p;
                matched_any = true;
            } else if api_id == "aug" || text == "orb of augmentation" {
                next.aug_to_exalted = p;
                matched_any = true;
            } else if api_id == "transmute" || text == "orb of transmutation" {
                next.transmute_to_exalted = p;
                matched_any = true;
            } else if api_id == "mirror" || text == "mirror of kalandra" {
                next.mirror_to_exalted = p;
                matched_any = true;
            } else if api_id == "annul" || text == "orb of annulment" {
                next.annul_to_exalted = p;
                matched_any = true;
            } else if api_id == "artificer" || text == "artificer's orb" {
                next.artificer_to_exalted = p;
                matched_any = true;
            } else if api_id == "gcp" || text == "gemcutter's prism" {
                next.gcp_to_exalted = p;
                matched_any = true;
            }
        }

        if !matched_any {
            let preview: String = body.to_string().chars().take(220).collect();
            return Err(format!(
                "No matching PoE 2 currency ratios found in {used_url}. Preview: {preview}"
            ));
        }

        next.updated_at = Some(chrono::Utc::now().to_rfc3339());
        next.source = format!("poe2scout ({})", league.trim());
        Ok(next)
    }
}

/// Case-insensitive lookup for a string field in a JSON object (handles PascalCase .NET APIs).
pub fn get_str_ci<'a>(val: &'a serde_json::Value, keys: &[&str]) -> Option<&'a str> {
    let map = val.as_object()?;
    for want in keys {
        for (k, v) in map {
            if k.eq_ignore_ascii_case(want) {
                if let Some(s) = v.as_str() {
                    return Some(s);
                }
            }
        }
    }
    None
}

/// Case-insensitive lookup for a numeric f64 field in a JSON object.
fn get_f64_ci(val: &serde_json::Value, keys: &[&str]) -> Option<f64> {
    let map = val.as_object()?;
    for want in keys {
        for (k, v) in map {
            if k.eq_ignore_ascii_case(want) {
                if let Some(n) = v.as_f64() {
                    return Some(n);
                }
            }
        }
    }
    None
}

/// Recursively extracts item objects from any poe2scout JSON wrapper shape, case-insensitively
/// (`Items[]`, `items[]`, `Categories[].Items[]`, `currencies[]`, `result[]`, `data[]`, or bare array).
pub fn collect_item_objects<'a>(val: &'a serde_json::Value, out: &mut Vec<&'a serde_json::Value>) {
    match val {
        serde_json::Value::Array(arr) => {
            for elem in arr {
                if let Some(obj) = elem.as_object() {
                    let has_identity = obj.keys().any(|k| {
                        k.eq_ignore_ascii_case("name")
                            || k.eq_ignore_ascii_case("text")
                            || k.eq_ignore_ascii_case("apiId")
                    });
                    if has_identity {
                        out.push(elem);
                    }
                    for (k, v) in obj {
                        if k.eq_ignore_ascii_case("items") {
                            collect_item_objects(v, out);
                        }
                    }
                }
            }
        }
        serde_json::Value::Object(map) => {
            for (k, child) in map {
                if k.eq_ignore_ascii_case("categories")
                    || k.eq_ignore_ascii_case("items")
                    || k.eq_ignore_ascii_case("currencies")
                    || k.eq_ignore_ascii_case("result")
                    || k.eq_ignore_ascii_case("data")
                {
                    collect_item_objects(child, out);
                }
            }
        }
        _ => {}
    }
}

/// Extracts an Exalted-equivalent unit price from a poe2scout item entry (case-insensitive).
pub fn extract_exalted_price(entry: &serde_json::Value) -> Option<f64> {
    let direct = get_f64_ci(entry, &["currentPrice", "exaltedValue", "price", "value"])
        .or_else(|| {
            entry.as_object().and_then(|map| {
                map.iter()
                    .find(|(k, _)| k.eq_ignore_ascii_case("details"))
                    .and_then(|(_, d)| get_f64_ci(d, &["primaryValue", "currentPrice"]))
            })
        })
        .or_else(|| {
            entry.as_object().and_then(|map| {
                map.iter()
                    .find(|(k, _)| k.eq_ignore_ascii_case("pairs"))
                    .and_then(|(_, p)| p.as_array())
                    .and_then(|arr| {
                        arr.iter().find(|pair| {
                            get_str_ci(pair, &["currencyTwo"])
                                .map(|s| {
                                    s.eq_ignore_ascii_case("exalted orb")
                                        || s.eq_ignore_ascii_case("exalted")
                                })
                                .unwrap_or(false)
                        })
                    })
                    .and_then(|pair| get_f64_ci(pair, &["exchangeRate", "ratio", "price"]))
            })
        });

    direct.filter(|v| v.is_finite() && *v > 0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ignores_greater_and_perfect_orbs_when_matching_base_currency() {
        let json = serde_json::json!({
            "CurrentPage": 1,
            "Items": [
                { "ApiId": "regal", "CurrentPrice": 0.65, "Text": "Regal Orb" },
                { "ApiId": "greater-regal-orb", "CurrentPrice": 2.8, "Text": "Greater Regal Orb" },
                { "ApiId": "perfect-regal-orb", "CurrentPrice": 18.0, "Text": "Perfect Regal Orb" },
                { "ApiId": "chaos", "CurrentPrice": 12.0, "Text": "Chaos Orb" },
                { "ApiId": "greater-chaos-orb", "CurrentPrice": 45.0, "Text": "Greater Chaos Orb" }
            ]
        });

        let mut entries = Vec::new();
        collect_item_objects(&json, &mut entries);
        let mut rates = CurrencyRates::default();
        for entry in entries {
            let api_id = get_str_ci(entry, &["apiId", "id"]).unwrap_or("").to_ascii_lowercase();
            let text = get_str_ci(entry, &["text", "name"]).unwrap_or("").to_ascii_lowercase();
            let Some(p) = extract_exalted_price(entry) else { continue; };
            if api_id == "regal" || text == "regal orb" {
                rates.regal_to_exalted = p;
            } else if api_id == "chaos" || text == "chaos orb" {
                rates.chaos_to_exalted = p;
            }
        }
        assert_eq!(rates.regal_to_exalted, 0.65);
        assert_eq!(rates.chaos_to_exalted, 12.0);
    }

    #[test]
    fn parses_pascal_case_poe2scout_payload() {
        let json = serde_json::json!({
            "CurrentPage": 1,
            "Items": [
                {
                    "ApiId": "mirror",
                    "CurrentPrice": 868041.8,
                    "Text": "Mirror of Kalandra"
                },
                {
                    "ApiId": "divine",
                    "CurrentPrice": 185.5,
                    "Text": "Divine Orb"
                },
                {
                    "ApiId": "chaos",
                    "CurrentPrice": 12.2,
                    "Text": "Chaos Orb"
                }
            ]
        });

        let mut entries = Vec::new();
        collect_item_objects(&json, &mut entries);
        assert_eq!(entries.len(), 3);
        assert_eq!(get_str_ci(entries[1], &["apiId"]), Some("divine"));
        assert_eq!(extract_exalted_price(entries[1]), Some(185.5));
        assert_eq!(extract_exalted_price(entries[2]), Some(12.2));
    }

    #[test]
    fn parses_mirror_annul_and_converts_via_to_exalted() {
        let json = serde_json::json!({
            "Items": [
                { "ApiId": "mirror", "CurrentPrice": 125000.0, "Text": "Mirror of Kalandra" },
                { "ApiId": "annul", "CurrentPrice": 14.5, "Text": "Orb of Annulment" },
                { "ApiId": "artificer", "CurrentPrice": 0.75, "Text": "Artificer's Orb" },
                { "ApiId": "gcp", "CurrentPrice": 3.5, "Text": "Gemcutter's Prism" }
            ]
        });

        let mut entries = Vec::new();
        collect_item_objects(&json, &mut entries);
        let mut rates = CurrencyRates::default();
        for entry in entries {
            let api_id = get_str_ci(entry, &["apiId", "id"]).unwrap_or("").to_ascii_lowercase();
            let text = get_str_ci(entry, &["text", "name"]).unwrap_or("").to_ascii_lowercase();
            let Some(p) = extract_exalted_price(entry) else { continue; };
            if api_id == "mirror" || text == "mirror of kalandra" {
                rates.mirror_to_exalted = p;
            } else if api_id == "annul" || text == "orb of annulment" {
                rates.annul_to_exalted = p;
            } else if api_id == "artificer" || text == "artificer's orb" {
                rates.artificer_to_exalted = p;
            } else if api_id == "gcp" || text == "gemcutter's prism" {
                rates.gcp_to_exalted = p;
            }
        }

        assert_eq!(rates.to_exalted(1.0, "mirror"), Some(125000.0));
        assert_eq!(rates.to_exalted(2.0, "annul"), Some(29.0));
        assert_eq!(rates.to_exalted(2.0, "artificer"), Some(1.5));
        assert_eq!(rates.to_exalted(2.0, "gcp"), Some(7.0));
    }

    #[test]
    fn price_by_exact_name_rejects_tiered_currency_substrings() {
        let rates = CurrencyRates::default();
        assert_eq!(rates.price_by_exact_name("Exalted Orb"), Some(1.0));
        assert_eq!(rates.price_by_exact_name("exalted orb"), Some(1.0));
        assert_eq!(rates.price_by_exact_name("Mirror of Kalandra"), Some(rates.mirror_to_exalted));
        assert_eq!(rates.price_by_exact_name("Perfect Exalted Orb"), None);
        assert_eq!(rates.price_by_exact_name("Greater Exalted Orb"), None);
        assert_eq!(rates.price_by_exact_name("Greater Regal Orb"), None);
        assert_eq!(rates.price_by_exact_name("Perfect Chaos Orb"), None);
    }
}
