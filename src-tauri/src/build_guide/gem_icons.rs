use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};
use std::time::Duration;

use regex::Regex;
use reqwest::Client;
use tokio::sync::Semaphore;
use tokio::task::JoinSet;

use crate::core::config::AppConfig;
use crate::core::icon_protocol::build_icon_url;

/// Bumped cache directory version so previously missed/renamed gem icons are fetched cleanly.
fn icons_cache_dir() -> PathBuf {
    AppConfig::cache_dir().join("gem_icons_v3")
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
                return Some(build_icon_url("gem", &filename));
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

fn to_poe2db_slug(name: &str) -> String {
    name.replace("(Weapon)", "")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join("_")
}

fn strip_roman_tier(name: &str) -> Option<String> {
    let cleaned = name.replace("(Weapon)", "").trim().to_string();
    let mut parts: Vec<&str> = cleaned.split_whitespace().collect();
    if let Some(last) = parts.last() {
        if matches!(*last, "I" | "II" | "III" | "IV" | "V") {
            parts.pop();
            if !parts.is_empty() {
                return Some(parts.join(" "));
            }
        }
    }
    None
}

fn extract_roman_tier(name: &str) -> Option<&'static str> {
    let cleaned = name.replace("(Weapon)", "");
    let last = cleaned.split_whitespace().last()?;
    match last {
        "I" => Some("I"),
        "II" => Some("II"),
        "III" => Some("III"),
        "IV" => Some("IV"),
        "V" => Some("V"),
        _ => None,
    }
}

/// Maps legacy / PoB2 gem display names to their current PoE 2 / poe2db.tw names.
fn poe2db_gem_aliases(name: &str) -> Vec<String> {
    let base = strip_roman_tier(name).unwrap_or_else(|| name.replace("(Weapon)", "").trim().to_string());
    let tier = extract_roman_tier(name);
    let lower = base.to_ascii_lowercase();

    let renamed_bases: &[&str] = match lower.as_str() {
        "magnified effect" => &["Magnified Area"],
        "concentrated effect" => &["Concentrated Area"],
        "arcane tempo" => &["Rapid Casting"],
        "martial tempo" => &["Rapid Attacks"],
        "inspiration" => &["Efficiency"],
        "summon spectre" => &["Bind Spectre"],
        "scattershot" => &["Multishot"],
        "conduction" => &["Shock Conduction"],
        "overcharge" => &["Overamplification"],
        "primal armament" => &["Elemental Armament"],
        "lightning infusion" => &["Lightning Attunement"],
        "fire infusion" => &["Fire Attunement"],
        "cold infusion" => &["Cold Attunement"],
        "chaos infusion" => &["Chaos Attunement"],
        "inevitable critical" => &["Inexorable Critical"],
        _ => &[],
    };

    let mut out = Vec::new();
    for renamed in renamed_bases {
        if let Some(t) = tier {
            out.push(format!("{renamed} {t}"));
        }
        out.push((*renamed).to_string());
    }
    out
}

fn build_poe2db_candidates(name: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut push_unique = |label: String| {
        let slug = to_poe2db_slug(&label);
        if !slug.is_empty() && !out.iter().any(|(_, s)| s == &slug) {
            out.push((label, slug));
        }
    };

    push_unique(name.to_string());
    if let Some(base) = strip_roman_tier(name) {
        push_unique(base);
    }
    for alias in poe2db_gem_aliases(name) {
        push_unique(alias);
    }
    out
}

fn gem_match_tokens(gem_names: &[&str]) -> Vec<String> {
    let mut tokens = Vec::new();
    for gem_name in gem_names {
        let base = strip_roman_tier(gem_name).unwrap_or_else(|| (*gem_name).to_string());
        for t in base
            .to_ascii_lowercase()
            .split(|c: char| !c.is_ascii_alphanumeric())
            .filter(|t| {
                t.len() >= 3
                    && !matches!(
                        *t,
                        "the" | "and" | "for" | "skill" | "gem" | "support" | "weapon"
                    )
            })
        {
            if !tokens.iter().any(|existing| existing == t) {
                tokens.push(t.to_string());
            }
        }
    }
    tokens
}

fn score_icon_candidate(url: &str, match_names: &[&str], is_og_or_gem_box: bool) -> i32 {
    let lower = url.to_ascii_lowercase();
    let filename = lower.rsplit('/').next().unwrap_or(&lower);
    let compact_file: String = filename
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .collect();

    let mut score = 0i32;

    if is_og_or_gem_box {
        score += 40;
    }
    if lower.contains("/art/2ditems/gems/") {
        score += 55;
    } else if lower.contains("/art/2dart/skillicons/") {
        score += 10;
    }

    // Strongly reward exact gem name / token matches inside the image filename.
    let mut best_name_bonus = 0i32;
    for gem_name in match_names {
        let tokens = gem_match_tokens(&[gem_name]);
        let compact_name: String = tokens.join("");
        let mut name_bonus = 0i32;
        if !compact_name.is_empty() && compact_file.contains(&compact_name) {
            name_bonus += 120;
        }
        let matched_tokens = tokens.iter().filter(|t| compact_file.contains(t.as_str())).count() as i32;
        name_bonus += matched_tokens * 35;
        if name_bonus > best_name_bonus {
            best_name_bonus = name_bonus;
        }
    }
    score += best_name_bonus;

    // Penalize unrelated generic icon paths (like UI/navbar/placeholder icons).
    if lower.contains("/2dart/uiimages/") || lower.contains("favicon") || lower.contains("logo") {
        score -= 200;
    }
    // Slight preference for actual SkillGem / SupportGem art over effect icons.
    if filename.contains("skillgem") || filename.contains("supportgem") {
        score += 20;
    }

    score
}

/// Extracts the exact gem icon URL from a `poe2db.tw/us/<Gem>` HTML page.
/// Prioritizes `og:image`, the main item box (`<div class="icon">`), and filename-matched
/// `Art/2DItems/Gems/*` URLs so we never pick unrelated navbar/generic `SkillIcons/*` images.
pub fn extract_poe2db_icon_url_for_gem(html: &str, gem_name: &str) -> Option<String> {
    extract_poe2db_icon_url_for_names(html, &[gem_name])
}

pub fn extract_poe2db_icon_url_for_names(html: &str, match_names: &[&str]) -> Option<String> {
    let mut best: Option<(i32, String)> = None;

    let mut consider = |url: &str, is_og_or_gem_box: bool| {
        if !url.starts_with("https://cdn.poe2db.tw/image/") {
            return;
        }
        let s = score_icon_candidate(url, match_names, is_og_or_gem_box);
        if s <= 0 {
            return;
        }
        if best.as_ref().map(|(bs, _)| s > *bs).unwrap_or(true) {
            best = Some((s, url.to_string()));
        }
    };

    // 1. Check meta og:image / twitter:image
    if let Ok(meta_re) = Regex::new(
        r#"(?:property="og:image"|name="twitter:image")\s+content="(https://cdn\.poe2db\.tw/image/[^"]+\.(?:webp|png|jpg))"#,
    ) {
        for cap in meta_re.captures_iter(html) {
            if let Some(m) = cap.get(1) {
                consider(m.as_str(), true);
            }
        }
    }

    // 2. Check all Art/2DItems/Gems/* URLs on the page (poe2db's real gem artwork)
    if let Ok(gem_re) = Regex::new(
        r#"https://cdn\.poe2db\.tw/image/Art/2DItems/Gems/[A-Za-z0-9_/\-]+\.(?:webp|png)"#,
    ) {
        for m in gem_re.find_iter(html) {
            consider(m.as_str(), false);
        }
    }

    // 3. Check Art/2DArt/SkillIcons/* ONLY if filename actually matches the gem name
    if let Ok(skill_re) = Regex::new(
        r#"https://cdn\.poe2db\.tw/image/Art/2DArt/SkillIcons/[A-Za-z0-9_/\-]+\.(?:webp|png)"#,
    ) {
        let tokens = gem_match_tokens(match_names);
        for m in skill_re.find_iter(html) {
            let url = m.as_str();
            let filename_compact: String = url
                .rsplit('/')
                .next()
                .unwrap_or("")
                .to_ascii_lowercase()
                .chars()
                .filter(|c| c.is_ascii_alphanumeric())
                .collect();
            let matches_name = tokens.iter().any(|t| filename_compact.contains(t.as_str()));
            if matches_name {
                consider(url, false);
            }
        }
    }

    best.map(|(_, url)| url)
}

static SHARED_ICON_CLIENT: OnceLock<Client> = OnceLock::new();

fn get_http_client(user_agent: &str) -> Result<Client, reqwest::Error> {
    if let Some(client) = SHARED_ICON_CLIENT.get() {
        return Ok(client.clone());
    }
    let client = Client::builder()
        .user_agent(user_agent)
        .timeout(Duration::from_secs(5))
        .gzip(true)
        .pool_max_idle_per_host(8)
        .build()?;
    let _ = SHARED_ICON_CLIENT.set(client.clone());
    Ok(client)
}

/// Resolves a batch of PoE 2 gem names to `poe2icon://` local icon URLs, reading from disk cache
/// first and lazily fetching missing icons concurrently from `poe2db.tw` / `cdn.poe2db.tw`.
pub async fn resolve_gem_icons_batch(
    gem_names: Vec<String>,
    user_agent: &str,
) -> HashMap<String, String> {
    let cache_dir = icons_cache_dir();
    let _ = std::fs::create_dir_all(&cache_dir);

    let mut result = HashMap::new();
    let mut missing: Vec<(String, String)> = Vec::new();

    for raw_name in gem_names {
        let trimmed = raw_name.trim();
        if trimmed.is_empty() {
            continue;
        }
        let key = sanitize_cache_key(trimmed);
        if key.is_empty() {
            continue;
        }
        if let Some(icon_url) = cached_icon_url(&cache_dir, &key) {
            result.insert(trimmed.to_string(), icon_url);
        } else if !is_negative_cache_fresh(&cache_dir, &key)
            && !missing.iter().any(|(_, k)| k == &key)
        {
            missing.push((trimmed.to_string(), key));
        }
    }

    if missing.is_empty() {
        return result;
    }

    let Ok(client) = get_http_client(user_agent) else {
        return result;
    };

    let semaphore = Arc::new(Semaphore::new(6));
    let mut join_set = JoinSet::new();

    let ua_owned = user_agent.to_string();
    for (name, key) in missing.into_iter().take(24) {
        let sem = Arc::clone(&semaphore);
        let client = client.clone();
        let cache_dir = cache_dir.clone();
        let ua = ua_owned.clone();

        join_set.spawn(async move {
            let Ok(_permit) = sem.acquire_owned().await else {
                return None;
            };

            let slug_candidates = build_poe2db_candidates(&name);
            let mut found_url: Option<String> = None;

            for (candidate_label, slug) in slug_candidates {
                let page_url = format!("https://poe2db.tw/us/{}", urlencoding::encode(&slug));
                let Ok(resp) = client
                    .get(&page_url)
                    .header(reqwest::header::USER_AGENT, &ua)
                    .send()
                    .await
                else {
                    continue;
                };
                if !resp.status().is_success() {
                    continue;
                }
                let Ok(html) = resp.text().await else {
                    continue;
                };
                let match_names = [name.as_str(), candidate_label.as_str()];
                if let Some(url) = extract_poe2db_icon_url_for_names(&html, &match_names) {
                    found_url = Some(url);
                    break;
                }
            }

            let Some(icon_url) = found_url else {
                mark_negative_cache(&cache_dir, &key);
                return None;
            };

            let Ok(img_resp) = client
                .get(&icon_url)
                .header(reqwest::header::USER_AGENT, &ua)
                .send()
                .await
            else {
                return None;
            };
            if !img_resp.status().is_success() {
                mark_negative_cache(&cache_dir, &key);
                return None;
            }
            let Ok(bytes) = img_resp.bytes().await else {
                return None;
            };
            if bytes.is_empty() || bytes.len() >= 512_000 {
                mark_negative_cache(&cache_dir, &key);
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

            let filename = format!("{key}.{ext}");
            let target = cache_dir.join(&filename);
            if std::fs::write(&target, &bytes).is_ok() {
                Some((name, build_icon_url("gem", &filename)))
            } else {
                None
            }
        });
    }

    while let Some(joined) = join_set.join_next().await {
        if let Ok(Some((name, icon_url))) = joined {
            result.insert(name, icon_url);
        }
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_exact_gem_item_art_over_unrelated_skill_icon() {
        let html = r#"
            <img src="https://cdn.poe2db.tw/image/Art/2DArt/SkillIcons/GenericHammer.webp">
            <img src="https://cdn.poe2db.tw/image/Art/2DItems/Gems/New/NewSupport/BrutalitySupportGem.webp">
            <img src="https://cdn.poe2db.tw/image/Art/2DItems/Gems/New/NewSupport/AddedHeftSupportGem.webp">
        "#;
        assert_eq!(
            extract_poe2db_icon_url_for_gem(html, "Brutality II").as_deref(),
            Some("https://cdn.poe2db.tw/image/Art/2DItems/Gems/New/NewSupport/BrutalitySupportGem.webp")
        );
        assert_eq!(
            extract_poe2db_icon_url_for_gem(html, "Heft").as_deref(),
            Some("https://cdn.poe2db.tw/image/Art/2DItems/Gems/New/NewSupport/AddedHeftSupportGem.webp")
        );
    }

    #[test]
    fn picks_witch_gem_art_from_og_image_and_ignores_unrelated_icons() {
        let html = r#"
            <meta property="og:image" content="https://cdn.poe2db.tw/image/Art/2DItems/Gems/New/WitchUnearthSkillGem.webp">
            <img src="https://cdn.poe2db.tw/image/Art/2DArt/SkillIcons/RandomNavbarIcon.webp">
        "#;
        assert_eq!(
            extract_poe2db_icon_url_for_gem(html, "Unearth").as_deref(),
            Some("https://cdn.poe2db.tw/image/Art/2DItems/Gems/New/WitchUnearthSkillGem.webp")
        );
    }

    #[test]
    fn resolves_renamed_poe2_gem_aliases() {
        let cases = [
            ("Magnified Effect II", "Magnified_Area_II"),
            ("Concentrated Effect", "Concentrated_Area"),
            ("Arcane Tempo II", "Rapid_Casting_II"),
            ("Martial Tempo", "Rapid_Attacks"),
            ("Inspiration II", "Efficiency_II"),
            ("Summon Spectre", "Bind_Spectre"),
            ("Scattershot II", "Multishot_II"),
            ("Conduction", "Shock_Conduction"),
            ("Overcharge", "Overamplification"),
            ("Primal Armament", "Elemental_Armament"),
            ("Lightning Infusion", "Lightning_Attunement"),
            ("Fire Infusion", "Fire_Attunement"),
            ("Cold Infusion", "Cold_Attunement"),
            ("Chaos Infusion", "Chaos_Attunement"),
            ("Inevitable Critical I", "Inexorable_Critical_I"),
        ];
        for (legacy_name, expected_slug) in cases {
            let candidates = build_poe2db_candidates(legacy_name);
            assert!(
                candidates.iter().any(|(_, s)| s == expected_slug),
                "expected {legacy_name} to include {expected_slug}, got {candidates:?}"
            );
        }
    }
}
