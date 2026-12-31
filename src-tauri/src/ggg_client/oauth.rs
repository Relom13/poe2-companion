//! Official Grinding Gear Games OAuth 2.1 Public Client flow using PKCE (S256).
//!
//! Strictly read-only, zero session cookies, loopback redirect (`127.0.0.1`).
//! Tokens are stored locally in `AppConfig::config_dir()/oauth_token.json`.

use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::core::config::AppConfig;

const AUTHORIZE_URL: &str = "https://www.pathofexile.com/oauth/authorize";
const TOKEN_URL: &str = "https://www.pathofexile.com/oauth/token";
const PROFILE_URL: &str = "https://api.pathofexile.com/profile";
const STASH_URL_BASE: &str = "https://api.pathofexile.com/stash/poe2";
const CHARACTER_URL_BASE: &str = "https://api.pathofexile.com/character/poe2";
const DEFAULT_SCOPES: &str = "account:profile account:stashes account:characters";
const CALLBACK_TIMEOUT_SECS: u64 = 120;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OAuthStatus {
    pub connected: bool,
    pub account_name: Option<String>,
    pub scopes: Vec<String>,
    pub expires_at: Option<String>,
    pub has_client_id: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OAuthStashTabSummary {
    pub id: String,
    pub name: String,
    pub tab_type: String,
    pub index: u32,
    pub items_count: Option<usize>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OAuthCharacterSummary {
    pub id: String,
    pub name: String,
    pub class_name: String,
    pub league: String,
    pub level: u32,
    pub current: bool,
}

#[derive(Debug, Clone)]
pub struct OAuthCharacterGear {
    pub summary: OAuthCharacterSummary,
    pub item_set: crate::build_guide::models::BuildItemSet,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct StoredOAuthToken {
    access_token: String,
    #[serde(default)]
    refresh_token: Option<String>,
    #[serde(default)]
    account_name: Option<String>,
    #[serde(default)]
    scopes: Vec<String>,
    #[serde(default)]
    expires_at: Option<String>,
}

fn token_path() -> PathBuf {
    AppConfig::config_dir().join("oauth_token.json")
}

fn load_stored_token() -> Option<StoredOAuthToken> {
    let raw = std::fs::read_to_string(token_path()).ok()?;
    serde_json::from_str(&raw).ok()
}

fn save_stored_token(token: &StoredOAuthToken) -> Result<(), String> {
    let dir = AppConfig::config_dir();
    std::fs::create_dir_all(&dir).map_err(|e| format!("Failed to create config dir: {e}"))?;
    let json = serde_json::to_string_pretty(token)
        .map_err(|e| format!("Failed to serialize OAuth token: {e}"))?;
    std::fs::write(token_path(), json).map_err(|e| format!("Failed to save OAuth token: {e}"))
}

pub fn format_oauth_user_agent(client_id: &str, contact_info: &str) -> String {
    let cid = client_id.trim();
    let contact = contact_info.trim();
    let safe_contact = if contact.is_empty() {
        "local-poe2-companion"
    } else {
        contact
    };
    format!(
        "OAuth {}/{} (contact: {})",
        cid,
        env!("CARGO_PKG_VERSION"),
        safe_contact
    )
}

/// Computes an RFC 7636 PKCE `S256` code challenge from a verifier string.
pub fn compute_pkce_challenge(verifier: &str) -> String {
    let digest = Sha256::digest(verifier.as_bytes());
    URL_SAFE_NO_PAD.encode(digest)
}

fn generate_entropy_bytes(rounds: usize) -> Vec<u8> {
    use std::collections::hash_map::RandomState;
    use std::hash::{BuildHasher, Hasher};

    let mut out = Vec::with_capacity(rounds * 32);
    let mut prev = [0u8; 32];
    for round in 0..rounds {
        let mut hasher = Sha256::new();
        hasher.update(prev);
        hasher.update((round as u64).to_le_bytes());
        hasher.update(std::process::id().to_le_bytes());
        if let Ok(dur) = SystemTime::now().duration_since(UNIX_EPOCH) {
            hasher.update(dur.as_nanos().to_le_bytes());
        }
        hasher.update(Instant::now().elapsed().as_nanos().to_le_bytes());
        let rs = RandomState::new();
        let mut h = rs.build_hasher();
        h.write_usize(round);
        hasher.update(h.finish().to_le_bytes());
        let stack_addr = (&round as *const usize) as usize;
        hasher.update(stack_addr.to_le_bytes());
        let digest = hasher.finalize();
        prev.copy_from_slice(&digest);
        out.extend_from_slice(&digest);
    }
    out
}

/// Generates a high-entropy PKCE `(code_verifier, code_challenge)` pair using `S256`.
pub fn generate_pkce_pair() -> (String, String) {
    let raw = generate_entropy_bytes(2); // 64 bytes -> 86 base64url chars (within RFC 7636 43..=128)
    let verifier = URL_SAFE_NO_PAD.encode(raw);
    let challenge = compute_pkce_challenge(&verifier);
    (verifier, challenge)
}

fn generate_state_token() -> String {
    let raw = generate_entropy_bytes(1);
    URL_SAFE_NO_PAD.encode(&raw[..24])
}

pub fn load_oauth_status(client_id: &str) -> OAuthStatus {
    let has_client_id = !client_id.trim().is_empty();
    let Some(token) = load_stored_token() else {
        return OAuthStatus {
            connected: false,
            account_name: None,
            scopes: Vec::new(),
            expires_at: None,
            has_client_id,
        };
    };

    let expired = token
        .expires_at
        .as_deref()
        .and_then(|ts| chrono::DateTime::parse_from_rfc3339(ts).ok())
        .map(|dt| chrono::Utc::now() >= dt)
        .unwrap_or(false);

    OAuthStatus {
        connected: !expired && !token.access_token.is_empty(),
        account_name: token.account_name,
        scopes: token.scopes,
        expires_at: token.expires_at,
        has_client_id,
    }
}

pub fn disconnect_oauth() -> Result<(), String> {
    let path = token_path();
    if path.exists() {
        std::fs::remove_file(&path).map_err(|e| format!("Failed to remove OAuth token: {e}"))?;
    }
    Ok(())
}

fn parse_query_params(query: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for pair in query.split('&') {
        if let Some((k, v)) = pair.split_once('=') {
            let dk = urlencoding::decode(k).map(|s| s.into_owned()).unwrap_or_else(|_| k.to_string());
            let dv = urlencoding::decode(v).map(|s| s.into_owned()).unwrap_or_else(|_| v.to_string());
            map.insert(dk, dv);
        }
    }
    map
}

fn wait_for_oauth_callback(
    listener: TcpListener,
    expected_state: String,
    timeout: Duration,
) -> Result<String, String> {
    listener
        .set_nonblocking(true)
        .map_err(|e| format!("Failed to configure loopback listener: {e}"))?;
    let deadline = Instant::now() + timeout;

    loop {
        match listener.accept() {
            Ok((mut stream, _addr)) => {
                let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
                let mut buf = [0u8; 4096];
                let n = stream.read(&mut buf).unwrap_or(0);
                let req_text = String::from_utf8_lossy(&buf[..n]);
                let first_line = req_text.lines().next().unwrap_or("");
                let target = first_line.split_whitespace().nth(1).unwrap_or("");

                if target.starts_with("/favicon") {
                    let resp = "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
                    let _ = stream.write_all(resp.as_bytes());
                    continue;
                }

                let query = target.split_once('?').map(|(_, q)| q).unwrap_or("");
                let params = parse_query_params(query);

                if let Some(err) = params.get("error") {
                    let desc = params
                        .get("error_description")
                        .cloned()
                        .unwrap_or_else(|| err.clone());
                    let html = format!(
                        "<!doctype html><html><body style='font-family:sans-serif;background:#111;color:#eee;padding:2rem;'>\
                         <h2>Authorization Cancelled</h2><p>{desc}</p><p>You may close this tab.</p></body></html>"
                    );
                    let resp = format!(
                        "HTTP/1.1 400 Bad Request\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                        html.len(),
                        html
                    );
                    let _ = stream.write_all(resp.as_bytes());
                    return Err(format!("OAuth authorization failed: {desc}"));
                }

                let returned_state = params.get("state").map(String::as_str).unwrap_or("");
                if returned_state != expected_state {
                    let html = "<!doctype html><html><body style='font-family:sans-serif;background:#111;color:#eee;padding:2rem;'>\
                                <h2>Invalid OAuth State</h2><p>State mismatch detected. You may close this tab.</p></body></html>";
                    let resp = format!(
                        "HTTP/1.1 400 Bad Request\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                        html.len(),
                        html
                    );
                    let _ = stream.write_all(resp.as_bytes());
                    return Err("OAuth state verification failed.".to_string());
                }

                let code = params
                    .get("code")
                    .cloned()
                    .filter(|c| !c.is_empty())
                    .ok_or_else(|| "Missing authorization code in OAuth callback.".to_string())?;

                let html = "<!doctype html><html><body style='font-family:sans-serif;background:#141210;color:#f5f0e6;padding:2rem;text-align:center;'>\
                            <h2 style='color:#d4af37;'>Connected!</h2>\
                            <p>PoE 2 Companion is now linked via official read-only OAuth 2.1.</p>\
                            <p>You may close this tab.</p></body></html>";
                let resp = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                    html.len(),
                    html
                );
                let _ = stream.write_all(resp.as_bytes());
                return Ok(code);
            }
            Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                if Instant::now() >= deadline {
                    return Err("OAuth authorization timed out after 120 seconds.".to_string());
                }
                std::thread::sleep(Duration::from_millis(100));
            }
            Err(e) => {
                return Err(format!("OAuth loopback accept error: {e}"));
            }
        }
    }
}

#[derive(Debug, Deserialize)]
struct TokenExchangeResponse {
    access_token: String,
    #[serde(default)]
    refresh_token: Option<String>,
    #[serde(default)]
    expires_in: Option<i64>,
    #[serde(default)]
    scope: Option<String>,
    #[serde(default)]
    username: Option<String>,
}

#[derive(Debug, Deserialize)]
struct ProfileResponse {
    #[serde(default)]
    name: Option<String>,
}

fn build_http_client() -> Result<Client, String> {
    Client::builder()
        .timeout(Duration::from_secs(20))
        .build()
        .map_err(|e| format!("Failed to initialize OAuth HTTP client: {e}"))
}

pub async fn start_oauth_pkce_flow(
    client_id: &str,
    contact_info: &str,
    open_url: impl FnOnce(String) -> Result<(), String>,
) -> Result<OAuthStatus, String> {
    let cid = client_id.trim();
    if cid.is_empty() {
        return Err("Missing GGG OAuth Client ID. Configure it in Settings first.".to_string());
    }

    let listener = TcpListener::bind("127.0.0.1:0")
        .map_err(|e| format!("Failed to bind local OAuth callback port: {e}"))?;
    let port = listener
        .local_addr()
        .map_err(|e| format!("Failed to inspect local OAuth callback port: {e}"))?
        .port();
    let redirect_uri = format!("http://127.0.0.1:{port}/oauth/callback");

    let (code_verifier, code_challenge) = generate_pkce_pair();
    let state = generate_state_token();

    let authorize_url = format!(
        "{AUTHORIZE_URL}?client_id={}&response_type=code&scope={}&state={}&redirect_uri={}&code_challenge={}&code_challenge_method=S256",
        urlencoding::encode(cid),
        urlencoding::encode(DEFAULT_SCOPES),
        urlencoding::encode(&state),
        urlencoding::encode(&redirect_uri),
        urlencoding::encode(&code_challenge),
    );

    open_url(authorize_url)?;

    let code = tokio::task::spawn_blocking(move || {
        wait_for_oauth_callback(listener, state, Duration::from_secs(CALLBACK_TIMEOUT_SECS))
    })
    .await
    .map_err(|e| format!("OAuth callback task failed: {e}"))??;

    let http = build_http_client()?;
    let user_agent = format_oauth_user_agent(cid, contact_info);

    let form_params = [
        ("client_id", cid),
        ("grant_type", "authorization_code"),
        ("code", code.as_str()),
        ("redirect_uri", redirect_uri.as_str()),
        ("scope", DEFAULT_SCOPES),
        ("code_verifier", code_verifier.as_str()),
    ];

    let resp = http
        .post(TOKEN_URL)
        .header(reqwest::header::USER_AGENT, &user_agent)
        .form(&form_params)
        .send()
        .await
        .map_err(|e| format!("OAuth token exchange request failed: {e}"))?;

    if !resp.status().is_success() {
        let status = resp.status();
        let body = resp.text().await.unwrap_or_default();
        return Err(format!("OAuth token exchange failed ({status}): {body}"));
    }

    let token_resp: TokenExchangeResponse = resp
        .json()
        .await
        .map_err(|e| format!("Failed to parse OAuth token response: {e}"))?;

    let scopes: Vec<String> = token_resp
        .scope
        .as_deref()
        .unwrap_or(DEFAULT_SCOPES)
        .split_whitespace()
        .map(String::from)
        .collect();

    let expires_at = token_resp.expires_in.map(|secs| {
        (chrono::Utc::now() + chrono::Duration::seconds(secs.max(0))).to_rfc3339()
    });

    let mut account_name = token_resp.username;
    if account_name.is_none() {
        if let Ok(profile_resp) = http
            .get(PROFILE_URL)
            .header(reqwest::header::USER_AGENT, &user_agent)
            .bearer_auth(&token_resp.access_token)
            .send()
            .await
        {
            if profile_resp.status().is_success() {
                if let Ok(profile) = profile_resp.json::<ProfileResponse>().await {
                    account_name = profile.name;
                }
            }
        }
    }

    let stored = StoredOAuthToken {
        access_token: token_resp.access_token,
        refresh_token: token_resp.refresh_token,
        account_name: account_name.clone(),
        scopes: scopes.clone(),
        expires_at: expires_at.clone(),
    };
    save_stored_token(&stored)?;

    Ok(OAuthStatus {
        connected: true,
        account_name,
        scopes,
        expires_at,
        has_client_id: true,
    })
}

#[derive(Debug, Deserialize)]
struct StashListResponse {
    #[serde(default)]
    stashes: Vec<RawStashTab>,
}

#[derive(Debug, Deserialize)]
struct RawStashTab {
    id: String,
    name: String,
    #[serde(rename = "type")]
    tab_type: String,
    index: u32,
    #[serde(default)]
    items: Option<Vec<serde_json::Value>>,
    #[serde(default)]
    metadata: Option<RawStashMetadata>,
}

#[derive(Debug, Deserialize)]
struct RawStashMetadata {
    #[serde(default)]
    items: Option<usize>,
}

pub async fn fetch_private_stash_tabs(
    league: &str,
    client_id: &str,
    contact_info: &str,
) -> Result<Vec<OAuthStashTabSummary>, String> {
    let cid = client_id.trim();
    if cid.is_empty() {
        return Err("Missing GGG OAuth Client ID.".to_string());
    }

    let token = load_stored_token()
        .ok_or_else(|| "Not connected to GGG OAuth. Please authorize first.".to_string())?;

    if token.access_token.is_empty() {
        return Err("Stored OAuth token is empty. Please reconnect.".to_string());
    }

    let http = build_http_client()?;
    let user_agent = format_oauth_user_agent(cid, contact_info);
    let url = format!("{STASH_URL_BASE}/{}", urlencoding::encode(league.trim()));

    let resp = http
        .get(&url)
        .header(reqwest::header::USER_AGENT, &user_agent)
        .bearer_auth(&token.access_token)
        .send()
        .await
        .map_err(|e| format!("Failed to fetch OAuth stash tabs: {e}"))?;

    if !resp.status().is_success() {
        let status = resp.status();
        return Err(format!("GGG OAuth stash request failed with HTTP {status}."));
    }

    let body: StashListResponse = resp
        .json()
        .await
        .map_err(|e| format!("Failed to parse GGG OAuth stash list: {e}"))?;

    Ok(body
        .stashes
        .into_iter()
        .map(|s| {
            let items_count = s
                .items
                .as_ref()
                .map(Vec::len)
                .or_else(|| s.metadata.as_ref().and_then(|m| m.items));
            OAuthStashTabSummary {
                id: s.id,
                name: s.name,
                tab_type: s.tab_type,
                index: s.index,
                items_count,
            }
        })
        .collect())
}

#[derive(Debug, Deserialize)]
struct CharacterListResponse {
    #[serde(default)]
    characters: Vec<RawOAuthCharacter>,
}

#[derive(Debug, Deserialize)]
struct CharacterDetailResponse {
    character: Option<RawOAuthCharacter>,
}

#[derive(Debug, Deserialize)]
struct RawOAuthCharacter {
    #[serde(default)]
    id: String,
    name: String,
    #[serde(default)]
    class: String,
    #[serde(default)]
    league: Option<String>,
    #[serde(default)]
    level: u32,
    #[serde(default)]
    current: bool,
    #[serde(default)]
    equipment: Vec<serde_json::Value>,
    #[serde(default)]
    items: Vec<serde_json::Value>,
}

fn map_ggg_inventory_id_to_slot(inv_id: &str) -> Option<&'static str> {
    match inv_id.trim() {
        "Weapon" => Some("Weapon 1"),
        "Offhand" => Some("Weapon 2"),
        "Weapon2" => Some("Weapon 1 Swap"),
        "Offhand2" => Some("Weapon 2 Swap"),
        "Helm" => Some("Helmet"),
        "BodyArmour" => Some("Body Armour"),
        "Gloves" => Some("Gloves"),
        "Boots" => Some("Boots"),
        "Belt" => Some("Belt"),
        "Amulet" => Some("Amulet"),
        "Ring" => Some("Ring 1"),
        "Ring2" => Some("Ring 2"),
        _ => None,
    }
}

fn map_ggg_frame_type_to_rarity(frame_type: u64) -> &'static str {
    match frame_type {
        0 => "Normal",
        1 => "Magic",
        2 => "Rare",
        3 => "Unique",
        _ => "Rare",
    }
}

fn extract_string_array(val: &serde_json::Value, key: &str) -> Vec<String> {
    val.get(key)
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|s| s.as_str().map(|t| t.trim().to_string()))
                .filter(|t| !t.is_empty())
                .collect()
        })
        .unwrap_or_default()
}

fn build_raw_item_text_from_ggg_json(item: &serde_json::Value, rarity: &str, name: &str, base_type: &str) -> (String, Vec<String>) {
    let mut lines: Vec<String> = Vec::new();
    lines.push(format!("Rarity: {rarity}"));
    if !name.is_empty() && name != base_type {
        lines.push(name.to_string());
    }
    if !base_type.is_empty() {
        lines.push(base_type.to_string());
    }

    // Properties (Armour, Evasion, Energy Shield, Physical Damage, Attacks per Second, etc.)
    if let Some(props) = item.get("properties").and_then(|v| v.as_array()) {
        let mut prop_lines = Vec::new();
        for p in props {
            let pname = p.get("name").and_then(|v| v.as_str()).unwrap_or("").trim();
            if pname.is_empty() {
                continue;
            }
            let values: Vec<String> = p
                .get("values")
                .and_then(|v| v.as_array())
                .map(|arr| {
                    arr.iter()
                        .filter_map(|pair| pair.as_array()?.first()?.as_str().map(String::from))
                        .collect()
                })
                .unwrap_or_default();
            if values.is_empty() {
                prop_lines.push(pname.to_string());
            } else {
                prop_lines.push(format!("{pname}: {}", values.join(", ")));
            }
        }
        if !prop_lines.is_empty() {
            lines.push("--------".to_string());
            lines.extend(prop_lines);
        }
    }

    if let Some(ilvl) = item.get("ilvl").and_then(|v| v.as_u64()) {
        lines.push("--------".to_string());
        lines.push(format!("Item Level: {ilvl}"));
    }

    let enchants = extract_string_array(item, "enchantMods");
    let runes = extract_string_array(item, "runeMods");
    let implicits = extract_string_array(item, "implicitMods");
    let fractured = extract_string_array(item, "fracturedMods");
    let explicits = extract_string_array(item, "explicitMods");
    let crafted = extract_string_array(item, "craftedMods");
    let desecrated = extract_string_array(item, "desecratedMods");

    if !enchants.is_empty() {
        lines.push("--------".to_string());
        for m in &enchants {
            lines.push(format!("{m} (enchant)"));
        }
    }
    if !runes.is_empty() {
        lines.push("--------".to_string());
        for m in &runes {
            lines.push(format!("{m} (rune)"));
        }
    }
    if !implicits.is_empty() {
        lines.push("--------".to_string());
        for m in &implicits {
            lines.push(format!("{m} (implicit)"));
        }
    }

    let mut body_mods: Vec<String> = Vec::new();
    for m in &fractured {
        body_mods.push(format!("{m} (fractured)"));
    }
    body_mods.extend(explicits.iter().cloned());
    for m in &crafted {
        body_mods.push(format!("{m} (crafted)"));
    }
    for m in &desecrated {
        body_mods.push(format!("{m} (desecrated)"));
    }

    if !body_mods.is_empty() {
        lines.push("--------".to_string());
        lines.extend(body_mods);
    }

    if item.get("corrupted").and_then(|v| v.as_bool()).unwrap_or(false) {
        lines.push("--------".to_string());
        lines.push("Corrupted".to_string());
    }

    let mut key_mods: Vec<String> = Vec::new();
    key_mods.extend(fractured.into_iter());
    key_mods.extend(explicits.into_iter());
    key_mods.extend(implicits.into_iter());
    key_mods.extend(runes.into_iter());
    key_mods.truncate(8);

    (lines.join("\n"), key_mods)
}

pub fn convert_ggg_equipment_to_item_set(
    character_name: &str,
    raw_items: &[serde_json::Value],
) -> crate::build_guide::models::BuildItemSet {
    let mut slots = Vec::new();
    for (idx, item) in raw_items.iter().enumerate() {
        let inv_id = item
            .get("inventoryId")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        let Some(slot) = map_ggg_inventory_id_to_slot(inv_id) else {
            continue;
        };
        let frame_type = item.get("frameType").and_then(|v| v.as_u64()).unwrap_or(2);
        let rarity = map_ggg_frame_type_to_rarity(frame_type).to_string();
        let base_type = item
            .get("baseType")
            .or_else(|| item.get("typeLine"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim()
            .to_string();
        let raw_name = item
            .get("name")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim()
            .to_string();
        let name = if raw_name.is_empty() {
            base_type.clone()
        } else {
            raw_name
        };
        let item_id = item
            .get("id")
            .and_then(|v| v.as_str())
            .map(String::from)
            .unwrap_or_else(|| format!("oauth-{idx}"));

        let (raw_text, key_mods) = build_raw_item_text_from_ggg_json(item, &rarity, &name, &base_type);

        slots.push(crate::build_guide::models::BuildItemSlot {
            slot: slot.to_string(),
            item_id,
            name,
            base_type,
            rarity,
            key_mods,
            raw_text,
        });
    }

    crate::build_guide::models::BuildItemSet {
        id: format!(
            "oauth-char-{}",
            character_name
                .chars()
                .map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '-' })
                .collect::<String>()
        ),
        title: format!("Equipped: {character_name}"),
        slots,
    }
}

pub async fn fetch_oauth_characters(
    client_id: &str,
    contact_info: &str,
) -> Result<Vec<OAuthCharacterSummary>, String> {
    let cid = client_id.trim();
    if cid.is_empty() {
        return Err("Missing GGG OAuth Client ID.".to_string());
    }
    let token = load_stored_token()
        .ok_or_else(|| "Not connected to GGG OAuth. Please authorize in Settings first.".to_string())?;
    if token.access_token.is_empty() {
        return Err("Stored OAuth token is empty. Please reconnect.".to_string());
    }

    let http = build_http_client()?;
    let user_agent = format_oauth_user_agent(cid, contact_info);
    let resp = http
        .get(CHARACTER_URL_BASE)
        .header(reqwest::header::USER_AGENT, &user_agent)
        .bearer_auth(&token.access_token)
        .send()
        .await
        .map_err(|e| format!("Failed to fetch OAuth characters: {e}"))?;

    if !resp.status().is_success() {
        let status = resp.status();
        return Err(format!("GGG OAuth characters request failed with HTTP {status}."));
    }

    let body: CharacterListResponse = resp
        .json()
        .await
        .map_err(|e| format!("Failed to parse GGG OAuth character list: {e}"))?;

    Ok(body
        .characters
        .into_iter()
        .map(|c| OAuthCharacterSummary {
            id: if c.id.is_empty() { c.name.clone() } else { c.id },
            name: c.name,
            class_name: c.class,
            league: c.league.unwrap_or_else(|| "Standard".to_string()),
            level: c.level,
            current: c.current,
        })
        .collect())
}

pub async fn fetch_oauth_character_gear(
    character_name: &str,
    client_id: &str,
    contact_info: &str,
) -> Result<OAuthCharacterGear, String> {
    let cid = client_id.trim();
    if cid.is_empty() {
        return Err("Missing GGG OAuth Client ID.".to_string());
    }
    let char_name = character_name.trim();
    if char_name.is_empty() {
        return Err("Character name is required.".to_string());
    }
    let token = load_stored_token()
        .ok_or_else(|| "Not connected to GGG OAuth. Please authorize in Settings first.".to_string())?;
    if token.access_token.is_empty() {
        return Err("Stored OAuth token is empty. Please reconnect.".to_string());
    }

    let http = build_http_client()?;
    let user_agent = format_oauth_user_agent(cid, contact_info);
    let url = format!("{CHARACTER_URL_BASE}/{}", urlencoding::encode(char_name));

    let resp = http
        .get(&url)
        .header(reqwest::header::USER_AGENT, &user_agent)
        .bearer_auth(&token.access_token)
        .send()
        .await
        .map_err(|e| format!("Failed to fetch character details: {e}"))?;

    if !resp.status().is_success() {
        let status = resp.status();
        return Err(format!("GGG OAuth character detail request failed with HTTP {status}."));
    }

    let body: CharacterDetailResponse = resp
        .json()
        .await
        .map_err(|e| format!("Failed to parse GGG OAuth character detail: {e}"))?;

    let raw = body
        .character
        .ok_or_else(|| format!("Character '{char_name}' not returned by GGG API."))?;

    let equipment_slice = if !raw.equipment.is_empty() {
        &raw.equipment
    } else {
        &raw.items
    };
    let item_set = convert_ggg_equipment_to_item_set(&raw.name, equipment_slice);

    let summary = OAuthCharacterSummary {
        id: if raw.id.is_empty() { raw.name.clone() } else { raw.id },
        name: raw.name,
        class_name: raw.class,
        league: raw.league.unwrap_or_else(|| "Standard".to_string()),
        level: raw.level,
        current: raw.current,
    };

    Ok(OAuthCharacterGear { summary, item_set })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pkce_challenge_matches_rfc7636_vector() {
        // RFC 7636 Appendix B test vector
        let verifier = "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk";
        let expected = "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM";
        assert_eq!(compute_pkce_challenge(verifier), expected);
    }

    #[test]
    fn generated_pkce_pair_is_valid_and_consistent() {
        let (verifier, challenge) = generate_pkce_pair();
        assert!(verifier.len() >= 43 && verifier.len() <= 128);
        assert_eq!(compute_pkce_challenge(&verifier), challenge);
    }

    #[test]
    fn oauth_user_agent_matches_ggg_format() {
        let ua = format_oauth_user_agent("my_poe2_app", "dev@example.com");
        assert_eq!(
            ua,
            format!(
                "OAuth my_poe2_app/{} (contact: dev@example.com)",
                env!("CARGO_PKG_VERSION")
            )
        );
    }

    #[test]
    fn converts_ggg_character_equipment_to_build_item_set() {
        let items = vec![
            serde_json::json!({
                "id": "ring-1",
                "inventoryId": "Ring",
                "frameType": 2,
                "name": "Storm Band",
                "baseType": "Ruby Ring",
                "ilvl": 82,
                "implicitMods": ["+28% to Fire Resistance"],
                "explicitMods": ["+72 to maximum Life", "+34% to Cold Resistance"]
            }),
            serde_json::json!({
                "id": "flask-ignored",
                "inventoryId": "Flask",
                "frameType": 1,
                "baseType": "Ultimate Life Flask"
            }),
        ];

        let set = convert_ggg_equipment_to_item_set("WindRunner", &items);
        assert_eq!(set.title, "Equipped: WindRunner");
        assert_eq!(set.slots.len(), 1);
        assert_eq!(set.slots[0].slot, "Ring 1");
        assert_eq!(set.slots[0].name, "Storm Band");
        assert_eq!(set.slots[0].base_type, "Ruby Ring");
        assert!(set.slots[0].raw_text.contains("+72 to maximum Life"));
        assert!(set.slots[0].raw_text.contains("+28% to Fire Resistance (implicit)"));
    }
}
