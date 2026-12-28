use serde::{Deserialize, Serialize};
use tauri::State;

use crate::crafting::{
    analyze_item_crafting as run_analyze_item_crafting,
    mod_pool::build_mod_pool_for_item,
    plan_crafting_routes as run_plan_crafting_routes,
    run_monte_carlo_craft as exec_monte_carlo_craft,
    simulate_craft_step as run_simulate_craft_step, CraftRouteMode, CraftSimAction,
    CraftSimResponse, CraftingAnalysis, CraftingRoutePlan, MonteCarloRequest, MonteCarloResult,
};
use crate::ggg_client::trade2::TradeStatFilterInput;
use crate::ggg_client::{TradeSearchRequest, TradeSearchResponse};
use crate::parser::{ModifierKind, ParsedItem};
use crate::valuation::archetypes::map_item_class_to_trade_category;

use super::AppState;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CraftingEconomyStatus {
    pub league: String,
    pub items_loaded: usize,
    pub updated_at: Option<String>,
}

#[tauri::command]
pub async fn analyze_item_crafting(
    item: ParsedItem,
    league: String,
    build_focus: Option<String>,
    state: State<'_, AppState>,
) -> Result<CraftingAnalysis, String> {
    let economy = state.trade_client.get_economy_snapshot(&league).await;
    let rates = state.trade_client.get_currency_rates().await;
    Ok(run_analyze_item_crafting(
        &item,
        build_focus.as_deref(),
        &economy,
        &rates,
    ))
}

#[tauri::command]
pub async fn plan_crafting_routes(
    item: ParsedItem,
    league: String,
    mode: CraftRouteMode,
    target_group_id: Option<String>,
    min_tier: Option<u32>,
    existing_mod_id: Option<String>,
    state: State<'_, AppState>,
) -> Result<CraftingRoutePlan, String> {
    let economy = state.trade_client.get_economy_snapshot(&league).await;
    let rates = state.trade_client.get_currency_rates().await;
    run_plan_crafting_routes(
        &item,
        mode,
        target_group_id.as_deref(),
        min_tier,
        existing_mod_id.as_deref(),
        &economy,
        &rates,
    )
}

#[tauri::command]
pub async fn simulate_craft_step(
    item: ParsedItem,
    league: String,
    action: CraftSimAction,
    step_index: usize,
    previous_total_cost_exalted: f64,
    state: State<'_, AppState>,
) -> Result<CraftSimResponse, String> {
    let economy = state.trade_client.get_economy_snapshot(&league).await;
    let rates = state.trade_client.get_currency_rates().await;
    run_simulate_craft_step(
        &item,
        &action,
        step_index,
        previous_total_cost_exalted,
        &economy,
        &rates,
    )
}

#[tauri::command]
pub async fn run_monte_carlo_craft(
    item: ParsedItem,
    league: String,
    request: MonteCarloRequest,
    state: State<'_, AppState>,
) -> Result<MonteCarloResult, String> {
    let economy = state.trade_client.get_economy_snapshot(&league).await;
    let rates = state.trade_client.get_currency_rates().await;
    exec_monte_carlo_craft(&item, &request, &economy, &rates)
}

/// Explicit 1-click "Craft vs. Buy" live Trade2 market check for an item with target mod(s) added.
#[tauri::command]
pub async fn check_finished_craft_market(
    item: ParsedItem,
    league: String,
    target_group_ids: Vec<String>,
    state: State<'_, AppState>,
) -> Result<TradeSearchResponse, String> {
    let dict = state.trade_client.stat_dictionary().await;
    if dict.total_entries == 0 {
        return Err(
            "Trade2 stat dictionary is not synced yet. Click 'Sync Trade2 Data' in the sidebar first."
                .to_string(),
        );
    }

    let pool = build_mod_pool_for_item(&item);
    let mut filters: Vec<TradeStatFilterInput> = Vec::new();
    let mut used_ids: std::collections::HashSet<String> = std::collections::HashSet::new();

    // 1. Add matched Trade2 stat IDs for the target crafting mod(s)
    for gid in &target_group_ids {
        if let Some(g) = pool.iter().find(|m| m.id == *gid) {
            let kind = if g.is_desecrated {
                ModifierKind::Desecrated
            } else {
                ModifierKind::Explicit
            };
            if let Some(entry) = dict.lookup_for_item(&kind, &g.stat_template, &item.item_class) {
                if used_ids.insert(entry.id.clone()) {
                    filters.push(TradeStatFilterInput {
                        stat_id: entry.id.clone(),
                        min: None,
                        max: None,
                    });
                }
            }
        }
    }

    // 2. Include up to 2 strongest existing matched mods on the item so comps are realistic
    for m in &item.modifiers {
        if filters.len() >= 4 {
            break;
        }
        if matches!(
            m.kind,
            ModifierKind::Implicit | ModifierKind::Enchant | ModifierKind::Rune
        ) {
            continue;
        }
        if crate::valuation::archetypes::is_dead_or_filler_mod(&m.normalized_text) {
            continue;
        }
        if let Some(ref sid) = m.trade_stat_id {
            if used_ids.insert(sid.clone()) {
                let min_v = m.primary_value.map(|v| (v * 0.85).floor());
                filters.push(TradeStatFilterInput {
                    stat_id: sid.clone(),
                    min: min_v,
                    max: None,
                });
            }
        }
    }

    let trade_req = TradeSearchRequest {
        league,
        item_name: None,
        base_type: None,
        category_filter: map_item_class_to_trade_category(&item.item_class).map(|s| s.to_string()),
        use_exact_unique: false,
        rarity_filter: Some("rare".to_string()),
        min_item_level: item.item_level.map(|l| l.saturating_sub(4)),
        min_quality: None,
        min_rune_sockets: None,
        min_spirit: None,
        min_total_dps: None,
        min_physical_dps: None,
        min_elemental_dps: None,
        min_armour: None,
        min_evasion: None,
        min_energy_shield: None,
        corrupted: Some(false),
        status_option: "securable".to_string(),
        min_price_divine: None,
        sort_price_desc: false,
        filters,
        extra_stat_groups: Vec::new(),
        fetch_limit: Some(10),
        local_scoring: None,
    };

    state
        .trade_client
        .search_and_fetch(trade_req)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn refresh_crafting_economy(
    league: String,
    state: State<'_, AppState>,
) -> Result<CraftingEconomyStatus, String> {
    let snap = state.trade_client.refresh_economy_snapshot(&league).await?;
    Ok(CraftingEconomyStatus {
        league: snap.league,
        items_loaded: snap.unit_prices_exalted.len(),
        updated_at: snap.updated_at,
    })
}
