use std::collections::{HashMap, HashSet};
use std::f64::consts::PI;
use std::path::{Path, PathBuf};
use std::time::Duration;

use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::core::config::AppConfig;

const COMPACT_CACHE_VERSION: &str = "v1";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PassiveTreeNode {
    pub id: u32,
    pub name: String,
    pub x: f64,
    pub y: f64,
    /// "normal" | "notable" | "keystone" | "socket" | "classStart" | "ascendancy" | "ascendancyNotable" | "ascendancyStart"
    pub kind: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub stats: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ascendancy_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub class_start_index: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group_id: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub orbit: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub orbit_index: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_only_image: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PassiveTreeClassInfo {
    pub id: u32,
    pub name: String,
    pub ascendancies: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PassiveTreeDataset {
    pub version: String,
    pub source: String,
    pub min_x: f64,
    pub max_x: f64,
    pub min_y: f64,
    pub max_y: f64,
    pub node_count: usize,
    pub nodes: Vec<PassiveTreeNode>,
    pub edges: Vec<[u32; 2]>,
    pub classes: Vec<PassiveTreeClassInfo>,
}

fn tree_cache_dir() -> PathBuf {
    AppConfig::cache_dir().join("passive_tree")
}

fn sanitize_version(ver: &str) -> String {
    let cleaned: String = ver
        .trim()
        .chars()
        .map(|c| match c {
            '.' | '-' => '_',
            c if c.is_ascii_alphanumeric() || c == '_' => c,
            _ => '_',
        })
        .collect();
    let trimmed = cleaned.trim_matches('_').to_string();
    if trimmed.is_empty() {
        "default".to_string()
    } else {
        trimmed
    }
}

fn compact_cache_path(dir: &Path, version_key: &str) -> PathBuf {
    dir.join(format!("tree_{COMPACT_CACHE_VERSION}_{version_key}.json"))
}

fn try_read_compact_cache(dir: &Path, version_key: &str) -> Option<PassiveTreeDataset> {
    let path = compact_cache_path(dir, version_key);
    let raw = std::fs::read_to_string(path).ok()?;
    let dataset: PassiveTreeDataset = serde_json::from_str(&raw).ok()?;
    if dataset.nodes.is_empty() {
        return None;
    }
    Some(dataset)
}

fn find_any_cached_dataset(dir: &Path) -> Option<PassiveTreeDataset> {
    let entries = std::fs::read_dir(dir).ok()?;
    let prefix = format!("tree_{COMPACT_CACHE_VERSION}_");
    let mut best: Option<(std::time::SystemTime, PathBuf)> = None;
    for entry in entries.flatten() {
        let path = entry.path();
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if name.starts_with(&prefix) && name.ends_with(".json") {
            let modified = entry
                .metadata()
                .and_then(|m| m.modified())
                .unwrap_or(std::time::UNIX_EPOCH);
            if best.as_ref().map(|(t, _)| modified > *t).unwrap_or(true) {
                best = Some((modified, path));
            }
        }
    }
    let (_, path) = best?;
    let raw = std::fs::read_to_string(path).ok()?;
    let dataset: PassiveTreeDataset = serde_json::from_str(&raw).ok()?;
    if dataset.nodes.is_empty() {
        None
    } else {
        Some(dataset)
    }
}

fn save_compact_cache(dir: &Path, dataset: &PassiveTreeDataset) {
    let _ = std::fs::create_dir_all(dir);
    let key = sanitize_version(&dataset.version);
    let path = compact_cache_path(dir, &key);
    if let Ok(json) = serde_json::to_string(dataset) {
        let _ = std::fs::write(path, json);
    }
}

fn candidate_versions(requested: Option<&str>) -> Vec<String> {
    let mut list = Vec::new();
    if let Some(req) = requested {
        let key = sanitize_version(req);
        if key != "default" && !key.to_ascii_lowercase().contains("build") {
            list.push(key);
        }
    }
    for fallback in ["0_4", "0_5", "0_3", "0_2", "0_1"] {
        if !list.iter().any(|v| v == fallback) {
            list.push(fallback.to_string());
        }
    }
    list
}

fn fallback_orbit_angle(skills_in_orbit: u32, orbit_index: u32) -> f64 {
    let idx = orbit_index as usize;
    match skills_in_orbit {
        16 => {
            const DEGS: [f64; 16] = [
                0.0, 30.0, 45.0, 60.0, 90.0, 120.0, 135.0, 150.0, 180.0, 210.0, 225.0, 240.0,
                270.0, 300.0, 315.0, 330.0,
            ];
            DEGS[idx % 16].to_radians()
        }
        40 => {
            const DEGS: [f64; 40] = [
                0.0, 10.0, 20.0, 30.0, 40.0, 45.0, 50.0, 60.0, 70.0, 80.0, 90.0, 100.0, 110.0,
                120.0, 130.0, 135.0, 140.0, 150.0, 160.0, 170.0, 180.0, 190.0, 200.0, 210.0,
                220.0, 225.0, 230.0, 240.0, 250.0, 260.0, 270.0, 280.0, 290.0, 300.0, 310.0,
                315.0, 320.0, 330.0, 340.0, 350.0,
            ];
            DEGS[idx % 40].to_radians()
        }
        n if n > 0 => (2.0 * PI * (orbit_index as f64)) / (n as f64),
        _ => 0.0,
    }
}

fn parse_pob2_tree_json(raw: &str, version: &str, source: &str) -> Result<PassiveTreeDataset, String> {
    let root: Value = serde_json::from_str(raw)
        .map_err(|e| format!("Failed to parse PoE 2 tree.json: {e}"))?;

    let constants = root.get("constants");
    let orbit_radii: Vec<f64> = constants
        .and_then(|c| c.get("orbitRadii"))
        .and_then(|v| v.as_array())
        .map(|arr| arr.iter().map(|x| x.as_f64().unwrap_or(0.0)).collect())
        .unwrap_or_else(|| vec![0.0, 82.0, 162.0, 335.0, 493.0, 662.0, 846.0]);

    let skills_per_orbit: Vec<u32> = constants
        .and_then(|c| c.get("skillsPerOrbit"))
        .and_then(|v| v.as_array())
        .map(|arr| arr.iter().map(|x| x.as_u64().unwrap_or(1) as u32).collect())
        .unwrap_or_else(|| vec![1, 12, 24, 24, 72, 72, 72]);

    let orbit_angles: Vec<Vec<f64>> = constants
        .and_then(|c| c.get("orbitAnglesByOrbit"))
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .map(|inner| {
                    inner
                        .as_array()
                        .map(|xs| xs.iter().map(|x| x.as_f64().unwrap_or(0.0)).collect())
                        .unwrap_or_default()
                })
                .collect()
        })
        .unwrap_or_default();

    let groups = root
        .get("groups")
        .and_then(|v| v.as_object())
        .ok_or_else(|| "tree.json is missing 'groups' object.".to_string())?;

    let mut group_coords: HashMap<u32, (f64, f64)> = HashMap::with_capacity(groups.len());
    for (k, v) in groups {
        if let Ok(gid) = k.parse::<u32>() {
            if let (Some(x), Some(y)) = (
                v.get("x").and_then(|n| n.as_f64()),
                v.get("y").and_then(|n| n.as_f64()),
            ) {
                group_coords.insert(gid, (x, y));
            }
        }
    }

    let nodes_obj = root
        .get("nodes")
        .and_then(|v| v.as_object())
        .ok_or_else(|| "tree.json is missing 'nodes' object.".to_string())?;

    let mut nodes: Vec<PassiveTreeNode> = Vec::with_capacity(nodes_obj.len());
    let mut valid_ids: HashSet<u32> = HashSet::with_capacity(nodes_obj.len());
    let mut raw_connections: Vec<(u32, u32)> = Vec::new();

    let mut min_x = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_y = f64::NEG_INFINITY;

    for (key, node_val) in nodes_obj {
        if key == "root" {
            continue;
        }
        let skill_id = node_val
            .get("skill")
            .and_then(|v| v.as_u64())
            .map(|n| n as u32)
            .or_else(|| key.parse::<u32>().ok());
        let Some(id) = skill_id else {
            continue;
        };

        let is_only_image = node_val
            .get("isOnlyImage")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);

        let group_id = node_val
            .get("group")
            .and_then(|v| v.as_u64())
            .map(|n| n as u32);
        let Some(gid) = group_id else {
            continue;
        };
        let Some(&(gx, gy)) = group_coords.get(&gid) else {
            continue;
        };

        let orbit = node_val
            .get("orbit")
            .and_then(|v| v.as_u64())
            .map(|n| n as u32)
            .unwrap_or(0);
        let orbit_index = node_val
            .get("orbitIndex")
            .and_then(|v| v.as_u64())
            .map(|n| n as u32)
            .unwrap_or(0);

        let radius = orbit_radii.get(orbit as usize).copied().unwrap_or(0.0);
        let angle = orbit_angles
            .get(orbit as usize)
            .and_then(|arr| arr.get(orbit_index as usize))
            .copied()
            .unwrap_or_else(|| {
                let count = skills_per_orbit.get(orbit as usize).copied().unwrap_or(1);
                fallback_orbit_angle(count, orbit_index)
            });

        let x = ((gx + radius * angle.sin()) * 10.0).round() / 10.0;
        let y = ((gy - radius * angle.cos()) * 10.0).round() / 10.0;

        if !x.is_finite() || !y.is_finite() {
            continue;
        }

        let name = node_val
            .get("name")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim()
            .to_string();

        let stats: Vec<String> = node_val
            .get("stats")
            .and_then(|v| v.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|s| s.as_str().map(|t| t.trim().to_string()))
                    .filter(|t| !t.is_empty())
                    .collect()
            })
            .unwrap_or_default();

        let ascendancy_name = node_val
            .get("ascendancyName")
            .and_then(|v| v.as_str())
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());

        let class_start_index = node_val
            .get("classStartIndex")
            .and_then(|v| v.as_u64())
            .map(|n| n as u32);

        let is_notable = node_val
            .get("isNotable")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        let is_keystone = node_val
            .get("isKeystone")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        let is_socket = node_val
            .get("isJewelSocket")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        let is_asc_start = node_val
            .get("isAscendancyStart")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);

        let kind = if class_start_index.is_some() {
            "classStart"
        } else if is_asc_start {
            "ascendancyStart"
        } else if is_keystone {
            "keystone"
        } else if is_socket {
            "socket"
        } else if ascendancy_name.is_some() && is_notable {
            "ascendancyNotable"
        } else if ascendancy_name.is_some() {
            "ascendancy"
        } else if is_notable {
            "notable"
        } else {
            "normal"
        };

        if !is_only_image {
            if x < min_x {
                min_x = x;
            }
            if x > max_x {
                max_x = x;
            }
            if y < min_y {
                min_y = y;
            }
            if y > max_y {
                max_y = y;
            }
        }

        if let Some(arr) = node_val.get("out").and_then(|v| v.as_array()) {
            for target in arr {
                if let Some(tid) = parse_node_ref_id(target) {
                    raw_connections.push((id, tid));
                }
            }
        }
        if let Some(arr) = node_val.get("in").and_then(|v| v.as_array()) {
            for target in arr {
                if let Some(tid) = parse_node_ref_id(target) {
                    raw_connections.push((id, tid));
                }
            }
        }

        valid_ids.insert(id);
        nodes.push(PassiveTreeNode {
            id,
            name,
            x,
            y,
            kind: kind.to_string(),
            stats,
            ascendancy_name,
            class_start_index,
            group_id: Some(gid),
            orbit: Some(orbit),
            orbit_index: Some(orbit_index),
            is_only_image: if is_only_image { Some(true) } else { None },
        });
    }

    // Deduplicate edges
    let mut edge_set: HashSet<(u32, u32)> = HashSet::with_capacity(raw_connections.len());
    let mut edges: Vec<[u32; 2]> = Vec::new();
    for (a, b) in raw_connections {
        if a == b || !valid_ids.contains(&a) || !valid_ids.contains(&b) {
            continue;
        }
        let pair = if a < b { (a, b) } else { (b, a) };
        if edge_set.insert(pair) {
            edges.push([pair.0, pair.1]);
        }
    }

    let classes: Vec<PassiveTreeClassInfo> = root
        .get("classes")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .enumerate()
                .map(|(idx, c)| PassiveTreeClassInfo {
                    id: idx as u32,
                    name: c
                        .get("name")
                        .and_then(|n| n.as_str())
                        .unwrap_or("")
                        .to_string(),
                    ascendancies: c
                        .get("ascendancies")
                        .and_then(|a| a.as_array())
                        .map(|list| {
                            list.iter()
                                .filter_map(|x| x.get("name").and_then(|n| n.as_str()).map(String::from))
                                .collect()
                        })
                        .unwrap_or_default(),
                })
                .collect()
        })
        .unwrap_or_default();

    if !min_x.is_finite() {
        min_x = root.get("min_x").and_then(|v| v.as_f64()).unwrap_or(-10000.0);
        max_x = root.get("max_x").and_then(|v| v.as_f64()).unwrap_or(10000.0);
        min_y = root.get("min_y").and_then(|v| v.as_f64()).unwrap_or(-10000.0);
        max_y = root.get("max_y").and_then(|v| v.as_f64()).unwrap_or(10000.0);
    }

    let node_count = nodes.len();
    Ok(PassiveTreeDataset {
        version: version.to_string(),
        source: source.to_string(),
        min_x,
        max_x,
        min_y,
        max_y,
        node_count,
        nodes,
        edges,
        classes,
    })
}

fn parse_node_ref_id(v: &Value) -> Option<u32> {
    if let Some(n) = v.as_u64() {
        return Some(n as u32);
    }
    if let Some(s) = v.as_str() {
        return s.parse::<u32>().ok();
    }
    None
}

/// Loads the PoE 2 passive tree dataset from the local disk cache if present,
/// or downloads the public PathOfBuilding-PoE2 `tree.json` once and caches the compact graph.
pub async fn load_passive_tree_dataset(
    tree_version: Option<String>,
    force_refresh: bool,
    user_agent: &str,
) -> Result<PassiveTreeDataset, String> {
    let dir = tree_cache_dir();
    let req_ver = tree_version.as_deref().map(sanitize_version);

    if !force_refresh {
        if let Some(ref key) = req_ver {
            if key != "default" && !key.to_ascii_lowercase().contains("build") {
                if let Some(cached) = try_read_compact_cache(&dir, key) {
                    return Ok(cached);
                }
            }
        }
        if let Some(any_cached) = find_any_cached_dataset(&dir) {
            return Ok(any_cached);
        }
    }

    let client = Client::builder()
        .timeout(Duration::from_secs(25))
        .user_agent(user_agent)
        .build()
        .map_err(|e| format!("Failed to build HTTP client: {e}"))?;

    let versions = candidate_versions(tree_version.as_deref());
    let branches = ["dev", "main"];
    let mut errors = Vec::new();

    for ver in &versions {
        for branch in &branches {
            let url = format!(
                "https://raw.githubusercontent.com/PathOfBuildingCommunity/PathOfBuilding-PoE2/{branch}/src/TreeData/{ver}/tree.json"
            );
            match client.get(&url).send().await {
                Ok(resp) if resp.status().is_success() => {
                    match resp.text().await {
                        Ok(text) if text.len() > 10_000 => {
                            let source = format!("PathOfBuilding-PoE2 ({branch}/{ver})");
                            match parse_pob2_tree_json(&text, ver, &source) {
                                Ok(dataset) => {
                                    save_compact_cache(&dir, &dataset);
                                    return Ok(dataset);
                                }
                                Err(err) => errors.push(format!("{ver}@{branch}: {err}")),
                            }
                        }
                        Ok(_) => errors.push(format!("{ver}@{branch}: payload too small")),
                        Err(err) => errors.push(format!("{ver}@{branch}: read error {err}")),
                    }
                }
                Ok(resp) => {
                    errors.push(format!("{ver}@{branch}: HTTP {}", resp.status()));
                }
                Err(err) => {
                    errors.push(format!("{ver}@{branch}: {err}"));
                }
            }
        }
    }

    // Last resort: return any cached file even if force_refresh failed offline
    if let Some(any_cached) = find_any_cached_dataset(&dir) {
        return Ok(any_cached);
    }

    Err(format!(
        "Could not download PoE 2 passive tree data ({}). You can still use the Step Timeline & Spec Diff view offline.",
        errors.into_iter().take(4).collect::<Vec<_>>().join("; ")
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_minimal_pob2_tree_json() {
        let sample = r#"{
            "constants": {
                "orbitRadii": [0, 100],
                "skillsPerOrbit": [1, 4],
                "orbitAnglesByOrbit": [[0], [0, 1.5707963, 3.1415926, 4.7123889]]
            },
            "groups": {
                "1": { "x": 100, "y": 200, "orbits": [0, 1] }
            },
            "nodes": {
                "root": { "skill": 0, "name": "Root" },
                "10": { "skill": 10, "name": "Start", "group": 1, "orbit": 0, "orbitIndex": 0, "classStartIndex": 0, "out": ["20"] },
                "20": { "skill": 20, "name": "Test Notable", "group": 1, "orbit": 1, "orbitIndex": 1, "isNotable": true, "stats": ["+20% increased Damage"], "in": ["10"] }
            },
            "classes": [
                { "name": "Ranger", "ascendancies": [{ "name": "Deadeye" }] }
            ]
        }"#;
        let ds = parse_pob2_tree_json(sample, "0_4", "unit-test").expect("should parse");
        assert_eq!(ds.nodes.len(), 2);
        assert_eq!(ds.edges.len(), 1);
        assert_eq!(ds.edges[0], [10, 20]);
        let n20 = ds.nodes.iter().find(|n| n.id == 20).unwrap();
        assert_eq!(n20.kind, "notable");
        assert!((n20.x - 200.0).abs() < 0.2);
        assert!((n20.y - 200.0).abs() < 0.2);
    }
}
