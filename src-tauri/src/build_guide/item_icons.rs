use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};
use std::time::Duration;

use regex::Regex;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use tokio::sync::Semaphore;
use tokio::task::JoinSet;

use crate::core::config::AppConfig;
use crate::core::icon_protocol::build_icon_url;

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ItemIconQuery {
    pub key: String,
    pub name: String,
    #[serde(default)]
    pub base_type: String,
    #[serde(default)]
    pub rarity: String,
}

fn item_icons_cache_dir() -> PathBuf {
    AppConfig::cache_dir().join("item_icons_v1")
}

fn sanitize_cache_key(name: &str) -> String {
    name.trim()
        .to_ascii_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect::<String>()
        .trim_matches('_')
        .to_string()
}

fn cached_icon_url(dir: &Path, key: &str) -> Option<String> {
    for ext in ["webp", "png", "jpg"] {
        let filename = format!("{key}.{ext}");
        let p = dir.join(&filename);
        if let Ok(meta) = std::fs::metadata(&p) {
            if meta.is_file() && meta.len() > 0 && meta.len() < 512_000 {
                return Some(build_icon_url("item", &filename));
            }
        }
    }
    None
}

fn is_negative_cache_fresh(dir: &Path, key: &str) -> bool {
    let p = dir.join(format!("{key}.miss"));
    if let Ok(meta) = std::fs::metadata(&p) {
        if let Ok(modified) = meta.modified() {
            if let Ok(age) = modified.elapsed() {
                return age < Duration::from_secs(7 * 24 * 3600);
            }
        }
    }
    false
}

fn mark_negative_cache(dir: &Path, key: &str) {
    let _ = std::fs::create_dir_all(dir);
    let _ = std::fs::write(dir.join(format!("{key}.miss")), b"");
}

fn to_poe2db_slug(raw: &str) -> String {
    raw.trim()
        .replace('’', "'")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join("_")
}

fn build_item_candidates(query: &ItemIconQuery) -> Vec<(String, String)> {
    let is_unique = query.rarity.trim().eq_ignore_ascii_case("unique");
    let mut raw_names: Vec<&str> = Vec::new();

    if is_unique {
        if !query.name.trim().is_empty() {
            raw_names.push(query.name.trim());
        }
        if !query.base_type.trim().is_empty() && query.base_type.trim() != query.name.trim() {
            raw_names.push(query.base_type.trim());
        }
    } else {
        if !query.base_type.trim().is_empty() {
            raw_names.push(query.base_type.trim());
        }
        if !query.name.trim().is_empty() && query.name.trim() != query.base_type.trim() {
            raw_names.push(query.name.trim());
        }
    }

    let mut out = Vec::new();
    for raw in raw_names {
        let slug = to_poe2db_slug(raw);
        if slug.is_empty() {
            continue;
        }
        // Cache key uses normalized slug so identical base types share one cached image.
        let cache_key = sanitize_cache_key(raw);
        if !cache_key.is_empty() {
            out.push((cache_key, slug));
        }
    }
    out
}

fn normalize_cdn_url(url: &str) -> String {
    let trimmed = url.trim();
    if trimmed.starts_with("//") {
        format!("https:{trimmed}")
    } else {
        trimmed.to_string()
    }
}

fn is_valid_item_art_url(url: &str) -> bool {
    let lower = url.to_ascii_lowercase();
    lower.contains("cdn.poe2db.tw/image/art/2ditems/")
        && (lower.ends_with(".webp") || lower.ends_with(".png") || lower.ends_with(".jpg") || lower.ends_with(".jpeg"))
        && !lower.contains("/gems/")
        && !lower.contains("/currency/")
}

fn extract_poe2db_item_icon_url(html: &str, hint_name: &str) -> Option<String> {
    // 1. Prefer explicit OpenGraph image on item pages if it points to 2DItems art.
    if let Ok(og_re) = Regex::new(
        r#"(?i)<meta[^>]+property=["']og:image["'][^>]+content=["']((?:https?:)?//cdn\.poe2db\.tw/image/Art/2DItems/[^"']+)["']"#,
    ) {
        if let Some(cap) = og_re.captures(html) {
            if let Some(m) = cap.get(1) {
                let candidate = normalize_cdn_url(m.as_str());
                if is_valid_item_art_url(&candidate) {
                    return Some(candidate);
                }
            }
        }
    }

    // Also handle reversed attribute order (content before property).
    if let Ok(og_rev_re) = Regex::new(
        r#"(?i)<meta[^>]+content=["']((?:https?:)?//cdn\.poe2db\.tw/image/Art/2DItems/[^"']+)["'][^>]+property=["']og:image["']"#,
    ) {
        if let Some(cap) = og_rev_re.captures(html) {
            if let Some(m) = cap.get(1) {
                let candidate = normalize_cdn_url(m.as_str());
                if is_valid_item_art_url(&candidate) {
                    return Some(candidate);
                }
            }
        }
    }

    // 2. Fallback to best-matching <img src=".../Art/2DItems/..."> tag.
    let img_re = Regex::new(
        r#"(?i)(?:https?:)?//cdn\.poe2db\.tw/image/Art/2DItems/[^"'<>\s]+\.(?:webp|png|jpe?g)"#,
    )
    .ok()?;

    let hint_tokens: Vec<String> = hint_name
        .to_ascii_lowercase()
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|t| t.len() >= 3)
        .map(|t| t.to_string())
        .collect();

    let mut best_url: Option<String> = None;
    let mut best_score: i32 = -1;

    for mat in img_re.find_iter(html) {
        let candidate = normalize_cdn_url(mat.as_str());
        if !is_valid_item_art_url(&candidate) {
            continue;
        }
        let lower = candidate.to_ascii_lowercase();
        let mut score = 0;
        for tok in &hint_tokens {
            if lower.contains(tok) {
                score += 10;
            }
        }
        if lower.contains("/uniques/") && hint_tokens.iter().any(|t| lower.contains(t)) {
            score += 5;
        }
        if score > best_score {
            best_score = score;
            best_url = Some(candidate);
        }
    }

    best_url
}

static SHARED_ITEM_ICON_CLIENT: OnceLock<Client> = OnceLock::new();

fn get_http_client(user_agent: &str) -> Result<Client, reqwest::Error> {
    if let Some(client) = SHARED_ITEM_ICON_CLIENT.get() {
        return Ok(client.clone());
    }
    let client = Client::builder()
        .user_agent(user_agent)
        .timeout(Duration::from_secs(5))
        .gzip(true)
        .pool_max_idle_per_host(8)
        .build()?;
    let _ = SHARED_ITEM_ICON_CLIENT.set(client.clone());
    Ok(client)
}

/// Resolves real PoE 2 item artwork concurrently from poe2db.tw for a batch of equipped items.
/// Uses an offline-first disk cache in `AppConfig::cache_dir()/item_icons_v1`.
pub async fn resolve_item_icons_batch(
    queries: Vec<ItemIconQuery>,
    user_agent: &str,
) -> HashMap<String, String> {
    let cache_dir = item_icons_cache_dir();
    let _ = std::fs::create_dir_all(&cache_dir);

    let mut result = HashMap::new();
    let mut missing: Vec<(ItemIconQuery, Vec<(String, String)>)> = Vec::new();

    for query in queries {
        let candidates = build_item_candidates(&query);
        if candidates.is_empty() {
            continue;
        }

        // Check disk cache first (zero network calls when cached).
        let mut hit = None;
        for (cache_key, _) in &candidates {
            if let Some(icon_url) = cached_icon_url(&cache_dir, cache_key) {
                hit = Some(icon_url);
                break;
            }
        }
        if let Some(icon_url) = hit {
            result.insert(query.key, icon_url);
            continue;
        }

        let all_neg_cached = candidates
            .iter()
            .all(|(cache_key, _)| is_negative_cache_fresh(&cache_dir, cache_key));
        if all_neg_cached {
            continue;
        }

        missing.push((query, candidates));
    }

    if missing.is_empty() {
        return result;
    }

    let Ok(client) = get_http_client(user_agent) else {
        return result;
    };

    let semaphore = Arc::new(Semaphore::new(6));
    let mut join_set = JoinSet::new();

    // Fetch missing item artwork concurrently with bounded concurrency.
    let ua_owned = user_agent.to_string();
    for (query, candidates) in missing.into_iter().take(24) {
        let sem = Arc::clone(&semaphore);
        let client = client.clone();
        let cache_dir = cache_dir.clone();
        let ua = ua_owned.clone();

        join_set.spawn(async move {
            let Ok(_permit) = sem.acquire_owned().await else {
                return None;
            };

            let mut found: Option<(String, String)> = None;
            for (cache_key, slug) in &candidates {
                if let Some(icon_url) = cached_icon_url(&cache_dir, cache_key) {
                    return Some((query.key, icon_url));
                }
                if is_negative_cache_fresh(&cache_dir, cache_key) {
                    continue;
                }

                let page_url = format!("https://poe2db.tw/us/{}", urlencoding::encode(slug));
                let Ok(resp) = client
                    .get(&page_url)
                    .header(reqwest::header::USER_AGENT, &ua)
                    .send()
                    .await
                else {
                    continue;
                };
                if !resp.status().is_success() {
                    mark_negative_cache(&cache_dir, cache_key);
                    continue;
                }
                let Ok(html) = resp.text().await else {
                    continue;
                };

                let hint = if cache_key == &sanitize_cache_key(&query.name) {
                    query.name.as_str()
                } else {
                    query.base_type.as_str()
                };

                if let Some(icon_url) = extract_poe2db_item_icon_url(&html, hint) {
                    found = Some((cache_key.clone(), icon_url));
                    break;
                } else {
                    mark_negative_cache(&cache_dir, cache_key);
                }
            }

            let (cache_key, icon_url) = found?;

            let Ok(img_resp) = client
                .get(&icon_url)
                .header(reqwest::header::USER_AGENT, &ua)
                .send()
                .await
            else {
                return None;
            };
            if !img_resp.status().is_success() {
                mark_negative_cache(&cache_dir, &cache_key);
                return None;
            }
            let Ok(bytes) = img_resp.bytes().await else {
                return None;
            };
            if bytes.is_empty() || bytes.len() >= 512_000 {
                mark_negative_cache(&cache_dir, &cache_key);
                return None;
            }

            let lower_url = icon_url.to_ascii_lowercase();
            let ext = if lower_url.ends_with(".png") {
                "png"
            } else if lower_url.ends_with(".jpg") || lower_url.ends_with(".jpeg") {
                "jpg"
            } else {
                "webp"
            };

            let filename = format!("{cache_key}.{ext}");
            let target = cache_dir.join(&filename);
            if std::fs::write(&target, &bytes).is_ok() {
                Some((query.key, build_icon_url("item", &filename)))
            } else {
                None
            }
        });
    }

    while let Some(joined) = join_set.join_next().await {
        if let Ok(Some((key, icon_url))) = joined {
            result.insert(key, icon_url);
        }
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unique_prefers_name_before_base_type() {
        let q = ItemIconQuery {
            key: "1".into(),
            name: "Queen of the Forest".into(),
            base_type: "Smuggler Coat".into(),
            rarity: "UNIQUE".into(),
        };
        let candidates = build_item_candidates(&q);
        assert_eq!(candidates[0].1, "Queen_of_the_Forest");
        assert_eq!(candidates[1].1, "Smuggler_Coat");
    }

    #[test]
    fn rare_prefers_base_type_before_name() {
        let q = ItemIconQuery {
            key: "2".into(),
            name: "Storm Song".into(),
            base_type: "Dualstring Bow".into(),
            rarity: "RARE".into(),
        };
        let candidates = build_item_candidates(&q);
        assert_eq!(candidates[0].1, "Dualstring_Bow");
        assert_eq!(candidates[1].1, "Storm_Song");
    }

    #[test]
    fn extracts_og_item_art_and_ignores_gems() {
        let html = r#"
            <meta property="og:image" content="https://cdn.poe2db.tw/image/Art/2DItems/Weapons/TwoHandWeapons/Bows/DualstringBow.webp">
            <img src="https://cdn.poe2db.tw/image/Art/2DItems/Gems/SomeGem.webp">
        "#;
        assert_eq!(
            extract_poe2db_item_icon_url(html, "Dualstring Bow").as_deref(),
            Some("https://cdn.poe2db.tw/image/Art/2DItems/Weapons/TwoHandWeapons/Bows/DualstringBow.webp")
        );
    }

    #[test]
    fn falls_back_to_best_matching_img_tag() {
        let html = r#"
            <img src="https://cdn.poe2db.tw/image/Art/2DItems/Currency/ExaltedOrb.webp">
            <img src="https://cdn.poe2db.tw/image/Art/2DItems/Quivers/PrimedQuiver.webp">
        "#;
        assert_eq!(
            extract_poe2db_item_icon_url(html, "Primed Quiver").as_deref(),
            Some("https://cdn.poe2db.tw/image/Art/2DItems/Quivers/PrimedQuiver.webp")
        );
    }
}
