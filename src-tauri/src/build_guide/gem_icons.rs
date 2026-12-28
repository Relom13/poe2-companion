use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

use base64::engine::general_purpose::STANDARD as BASE64_STANDARD;
use base64::Engine;
use regex::Regex;
use reqwest::Client;

use crate::core::config::AppConfig;

/// Bumped cache directory version so previously mismatched icons are ignored cleanly.
fn icons_cache_dir() -> PathBuf {
    AppConfig::cache_dir().join("gem_icons_v2")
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

fn read_cached_icon_data_url(dir: &Path, key: &str) -> Option<String> {
    for (ext, mime) in [("webp", "image/webp"), ("png", "image/png"), ("jpg", "image/jpeg")] {
        let p = dir.join(format!("{key}.{ext}"));
        if let Ok(bytes) = std::fs::read(&p) {
            if !bytes.is_empty() && bytes.len() < 512_000 {
                return Some(format!("data:{mime};base64,{}", BASE64_STANDARD.encode(&bytes)));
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
        .trim()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join("_")
}

fn strip_roman_tier(name: &str) -> Option<String> {
    let cleaned = name.replace("(Weapon)", "").trim().to_string();
    let mut parts: Vec<&str> = cleaned.split_whitespace().collect();
    if let Some(last) = parts.last() {
        if matches!(*last, "II" | "III" | "IV" | "V") {
            parts.pop();
            if !parts.is_empty() {
                return Some(parts.join(" "));
            }
        }
    }
    None
}

fn gem_match_tokens(gem_name: &str) -> Vec<String> {
    let base = strip_roman_tier(gem_name).unwrap_or_else(|| gem_name.to_string());
    base.to_ascii_lowercase()
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|t| t.len() >= 3 && !matches!(*t, "the" | "and" | "for" | "skill" | "gem" | "support" | "weapon"))
        .map(ToString::to_string)
        .collect()
}

fn score_icon_candidate(url: &str, gem_name: &str, is_og_or_gem_box: bool) -> i32 {
    let lower = url.to_ascii_lowercase();
    let filename = lower.rsplit('/').next().unwrap_or(&lower);
    let tokens = gem_match_tokens(gem_name);
    let compact_name: String = tokens.join("");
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
    if !compact_name.is_empty() && compact_file.contains(&compact_name) {
        score += 120;
    }
    let matched_tokens = tokens.iter().filter(|t| compact_file.contains(t.as_str())).count() as i32;
    score += matched_tokens * 35;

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
    let mut best: Option<(i32, String)> = None;

    let mut consider = |url: &str, is_og_or_gem_box: bool| {
        if !url.starts_with("https://cdn.poe2db.tw/image/") {
            return;
        }
        let s = score_icon_candidate(url, gem_name, is_og_or_gem_box);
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
        let tokens = gem_match_tokens(gem_name);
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

fn build_http_client(user_agent: &str) -> Result<Client, reqwest::Error> {
    Client::builder()
        .user_agent(user_agent)
        .timeout(Duration::from_secs(8))
        .gzip(true)
        .build()
}

/// Resolves a batch of PoE 2 gem names to `data:` image URLs, reading from disk cache first
/// and lazily fetching missing icons from `poe2db.tw` / `cdn.poe2db.tw` (Zero-Ban, public CDN).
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
        if let Some(data_url) = read_cached_icon_data_url(&cache_dir, &key) {
            result.insert(trimmed.to_string(), data_url);
        } else if !is_negative_cache_fresh(&cache_dir, &key) {
            if !missing.iter().any(|(_, k)| k == &key) {
                missing.push((trimmed.to_string(), key));
            }
        }
    }

    if missing.is_empty() {
        return result;
    }

    let Ok(client) = build_http_client(user_agent) else {
        return result;
    };

    for (name, key) in missing.into_iter().take(24) {
        let mut slug_candidates = vec![to_poe2db_slug(&name)];
        if let Some(base) = strip_roman_tier(&name) {
            let base_slug = to_poe2db_slug(&base);
            if !slug_candidates.contains(&base_slug) {
                slug_candidates.push(base_slug);
            }
        }

        let mut found_url: Option<String> = None;
        for slug in slug_candidates {
            if slug.is_empty() {
                continue;
            }
            let page_url = format!("https://poe2db.tw/us/{}", urlencoding::encode(&slug));
            let Ok(resp) = client.get(&page_url).send().await else {
                continue;
            };
            if !resp.status().is_success() {
                continue;
            }
            let Ok(html) = resp.text().await else {
                continue;
            };
            if let Some(url) = extract_poe2db_icon_url_for_gem(&html, &name) {
                found_url = Some(url);
                break;
            }
        }

        let Some(icon_url) = found_url else {
            mark_negative_cache(&cache_dir, &key);
            continue;
        };

        let Ok(img_resp) = client.get(&icon_url).send().await else {
            continue;
        };
        if !img_resp.status().is_success() {
            mark_negative_cache(&cache_dir, &key);
            continue;
        }
        let Ok(bytes) = img_resp.bytes().await else {
            continue;
        };
        if bytes.is_empty() || bytes.len() >= 512_000 {
            mark_negative_cache(&cache_dir, &key);
            continue;
        }

        let (ext, mime) = if icon_url.ends_with(".png") {
            ("png", "image/png")
        } else if icon_url.ends_with(".jpg") || icon_url.ends_with(".jpeg") {
            ("jpg", "image/jpeg")
        } else {
            ("webp", "image/webp")
        };

        let target = cache_dir.join(format!("{key}.{ext}"));
        let _ = std::fs::write(&target, &bytes);
        result.insert(
            name,
            format!("data:{mime};base64,{}", BASE64_STANDARD.encode(&bytes)),
        );
        tokio::time::sleep(Duration::from_millis(80)).await;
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
}
