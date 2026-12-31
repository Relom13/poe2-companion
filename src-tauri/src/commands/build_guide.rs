use std::collections::hash_map::DefaultHasher;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};

use tauri::{AppHandle, Emitter, State};

use super::AppState;
use crate::build_guide::{
    compare_item_against_build, decode_pob2_code, detect_poe2_client_log,
    load_passive_tree_dataset, poe2_campaign_milestones, resolve_gem_icons_batch,
    resolve_item_icons_batch, save_library, BuildLibraryState, BuildUpgradeReport,
    CampaignMilestone, ItemIconQuery, PassiveTreeDataset, SavedBuildEntry, ZoneTrackerState,
};
use crate::parser::ParsedItem;
use crate::valuation::WaystoneSafetyReport;

pub const EVENT_BUILD_LIBRARY_UPDATED: &str = "poe2://build-library-updated";

fn build_id_from_seed(seed: &str) -> String {
    let mut hasher = DefaultHasher::new();
    seed.hash(&mut hasher);
    chrono::Utc::now()
        .timestamp_nanos_opt()
        .unwrap_or(0)
        .hash(&mut hasher);
    format!("pob2-{:016x}", hasher.finish())
}

#[tauri::command]
pub async fn import_pob2_code(
    app: AppHandle,
    state: State<'_, AppState>,
    code: String,
    title: Option<String>,
) -> Result<BuildLibraryState, String> {
    let parsed = decode_pob2_code(&code)?;

    let derived_title = title
        .map(|t| t.trim().to_string())
        .filter(|t| !t.is_empty())
        .or_else(|| parsed.source_name.clone())
        .unwrap_or_else(|| {
            let cls = if !parsed.summary.ascend_class_name.is_empty() {
                parsed.summary.ascend_class_name.clone()
            } else {
                parsed.summary.class_name.clone()
            };
            let main_skill = parsed
                .skill_sets
                .first()
                .and_then(|ss| {
                    let grp_idx = parsed.summary.main_socket_group.unwrap_or(1).saturating_sub(1);
                    ss.groups.get(grp_idx).or_else(|| ss.groups.first())
                })
                .and_then(|g| g.gems.iter().find(|gem| !gem.is_support && gem.enabled))
                .map(|g| g.name.clone());

            match main_skill {
                Some(skill) => format!("{skill} {cls} (Lv {})", parsed.summary.level.max(1)),
                None => format!("{cls} Build (Lv {})", parsed.summary.level.max(1)),
            }
        });

    let entry = SavedBuildEntry {
        id: build_id_from_seed(&derived_title),
        title: derived_title,
        imported_at: chrono::Utc::now().to_rfc3339(),
        build: parsed,
        completed_milestones: Vec::new(),
    };

    let snapshot = {
        let mut lib = state.build_library.write().await;
        lib.active_build_id = Some(entry.id.clone());
        lib.builds.insert(0, entry);
        lib.builds.truncate(20);
        lib.clone()
    };

    if let Err(err) = save_library(&snapshot) {
        eprintln!("[build_guide] failed to persist build library: {err}");
    }
    let _ = app.emit(EVENT_BUILD_LIBRARY_UPDATED, &snapshot);
    Ok(snapshot)
}

#[tauri::command]
pub async fn get_build_library(state: State<'_, AppState>) -> Result<BuildLibraryState, String> {
    Ok(state.build_library.read().await.clone())
}

#[tauri::command]
pub async fn set_active_build(
    app: AppHandle,
    state: State<'_, AppState>,
    build_id: String,
) -> Result<BuildLibraryState, String> {
    let snapshot = {
        let mut lib = state.build_library.write().await;
        if !lib.builds.iter().any(|b| b.id == build_id) {
            return Err("Build not found.".to_string());
        }
        lib.active_build_id = Some(build_id);
        lib.clone()
    };
    if let Err(err) = save_library(&snapshot) {
        eprintln!("[build_guide] failed to persist active build: {err}");
    }
    let _ = app.emit(EVENT_BUILD_LIBRARY_UPDATED, &snapshot);
    Ok(snapshot)
}

#[tauri::command]
pub async fn delete_saved_build(
    app: AppHandle,
    state: State<'_, AppState>,
    build_id: String,
) -> Result<BuildLibraryState, String> {
    let snapshot = {
        let mut lib = state.build_library.write().await;
        lib.builds.retain(|b| b.id != build_id);
        if lib.active_build_id.as_deref() == Some(build_id.as_str()) {
            lib.active_build_id = lib.builds.first().map(|b| b.id.clone());
        }
        lib.clone()
    };
    if let Err(err) = save_library(&snapshot) {
        eprintln!("[build_guide] failed to persist build deletion: {err}");
    }
    let _ = app.emit(EVENT_BUILD_LIBRARY_UPDATED, &snapshot);
    Ok(snapshot)
}

#[tauri::command]
pub async fn toggle_build_milestone(
    app: AppHandle,
    state: State<'_, AppState>,
    build_id: String,
    milestone_id: String,
) -> Result<BuildLibraryState, String> {
    let snapshot = {
        let mut lib = state.build_library.write().await;
        let entry = lib
            .builds
            .iter_mut()
            .find(|b| b.id == build_id)
            .ok_or_else(|| "Build not found.".to_string())?;
        if let Some(pos) = entry
            .completed_milestones
            .iter()
            .position(|m| m == &milestone_id)
        {
            entry.completed_milestones.remove(pos);
        } else {
            entry.completed_milestones.push(milestone_id);
        }
        lib.clone()
    };
    if let Err(err) = save_library(&snapshot) {
        eprintln!("[build_guide] failed to persist milestone toggle: {err}");
    }
    let _ = app.emit(EVENT_BUILD_LIBRARY_UPDATED, &snapshot);
    Ok(snapshot)
}

#[tauri::command]
pub fn get_campaign_milestones() -> Vec<CampaignMilestone> {
    poe2_campaign_milestones()
}

#[tauri::command]
pub fn detect_client_log_path() -> Option<String> {
    detect_poe2_client_log()
}

#[tauri::command]
pub async fn get_zone_tracker_state(
    state: State<'_, AppState>,
) -> Result<ZoneTrackerState, String> {
    Ok(state.zone_tracker.read().await.clone())
}

#[tauri::command]
pub async fn resolve_gem_icons(
    state: State<'_, AppState>,
    gem_names: Vec<String>,
) -> Result<HashMap<String, String>, String> {
    let ua = state.config.read().await.user_agent();
    Ok(resolve_gem_icons_batch(gem_names, &ua).await)
}

#[tauri::command]
pub async fn resolve_item_icons(
    state: State<'_, AppState>,
    items: Vec<ItemIconQuery>,
) -> Result<HashMap<String, String>, String> {
    let ua = state.config.read().await.user_agent();
    Ok(resolve_item_icons_batch(items, &ua).await)
}

#[tauri::command]
pub async fn load_passive_tree_data(
    state: State<'_, AppState>,
    tree_version: Option<String>,
    force_refresh: Option<bool>,
) -> Result<PassiveTreeDataset, String> {
    let ua = state.config.read().await.user_agent();
    load_passive_tree_dataset(tree_version, force_refresh.unwrap_or(false), &ua).await
}

#[tauri::command(rename_all = "camelCase")]
pub async fn compare_item_with_active_build(
    item: ParsedItem,
    state: State<'_, AppState>,
) -> Result<Option<BuildUpgradeReport>, String> {
    let lib = state.build_library.read().await;
    let entry = lib
        .active_build_id
        .as_deref()
        .and_then(|id| lib.builds.iter().find(|b| b.id == id))
        .or_else(|| lib.builds.first());
    Ok(entry.and_then(|e| compare_item_against_build(&item, &e.title, &e.build)))
}

#[tauri::command(rename_all = "camelCase")]
pub async fn evaluate_waystone_safety(
    item: ParsedItem,
    state: State<'_, AppState>,
) -> Result<Option<WaystoneSafetyReport>, String> {
    let lib = state.build_library.read().await;
    let active_build = lib
        .active_build_id
        .as_deref()
        .and_then(|id| lib.builds.iter().find(|b| b.id == id))
        .or_else(|| lib.builds.first())
        .map(|e| &e.build);
    let cfg = state.config.read().await;
    Ok(crate::valuation::waystone_safety::evaluate_waystone_safety(
        &item,
        active_build,
        &cfg.waystone_hazard_profile,
    ))
}

#[tauri::command]
pub async fn fetch_oauth_characters(
    state: State<'_, AppState>,
) -> Result<Vec<crate::ggg_client::oauth::OAuthCharacterSummary>, String> {
    let (client_id, contact) = {
        let cfg = state.config.read().await;
        (cfg.oauth_client_id.clone(), cfg.contact_info.clone())
    };
    crate::ggg_client::oauth::fetch_oauth_characters(&client_id, &contact).await
}

#[tauri::command]
pub async fn sync_oauth_character_to_build(
    app: AppHandle,
    state: State<'_, AppState>,
    character_name: String,
    mode: Option<String>,
) -> Result<BuildLibraryState, String> {
    let (client_id, contact) = {
        let cfg = state.config.read().await;
        (cfg.oauth_client_id.clone(), cfg.contact_info.clone())
    };

    let gear = crate::ggg_client::oauth::fetch_oauth_character_gear(
        &character_name,
        &client_id,
        &contact,
    )
    .await?;

    let create_new = mode.as_deref() == Some("new_build");
    let snapshot = {
        let mut lib = state.build_library.write().await;
        let active_idx = if !create_new {
            lib.active_build_id
                .as_deref()
                .and_then(|id| lib.builds.iter().position(|b| b.id == id))
                .or_else(|| if lib.builds.is_empty() { None } else { Some(0) })
        } else {
            None
        };

        if let Some(idx) = active_idx {
            let entry = &mut lib.builds[idx];
            if let Some(existing) = entry
                .build
                .item_sets
                .iter_mut()
                .find(|s| s.id == gear.item_set.id)
            {
                *existing = gear.item_set.clone();
            } else {
                entry.build.item_sets.insert(0, gear.item_set.clone());
            }
            entry.build.active_item_set_id = Some(gear.item_set.id.clone());
        } else {
            let title = format!(
                "{} ({} Lv {})",
                gear.summary.name, gear.summary.class_name, gear.summary.level
            );
            let new_build = crate::build_guide::models::Pob2Build {
                summary: crate::build_guide::models::BuildSummary {
                    class_name: gear.summary.class_name.clone(),
                    ascend_class_name: gear.summary.class_name.clone(),
                    level: gear.summary.level,
                    ..Default::default()
                },
                skill_sets: Vec::new(),
                active_skill_set_id: None,
                tree_specs: Vec::new(),
                active_tree_spec: 0,
                active_item_set_id: Some(gear.item_set.id.clone()),
                item_sets: vec![gear.item_set],
                notes: format!(
                    "Synced directly from GGG OAuth 2.1 ({} — {}).",
                    gear.summary.name, gear.summary.league
                ),
                source_format: "oauth-character".to_string(),
                source_name: Some(gear.summary.name.clone()),
            };
            let entry = SavedBuildEntry {
                id: build_id_from_seed(&title),
                title,
                imported_at: chrono::Utc::now().to_rfc3339(),
                build: new_build,
                completed_milestones: Vec::new(),
            };
            lib.active_build_id = Some(entry.id.clone());
            lib.builds.insert(0, entry);
            lib.builds.truncate(20);
        }
        lib.clone()
    };

    if let Err(err) = save_library(&snapshot) {
        eprintln!("[build_guide] failed to persist synced OAuth character: {err}");
    }
    let _ = app.emit(EVENT_BUILD_LIBRARY_UPDATED, &snapshot);
    Ok(snapshot)
}
