use super::models::{TradeSearchRequest, TradeStatFilterInput};

pub(crate) fn normalize_status_option(raw: &str) -> &'static str {
    match raw.trim().to_ascii_lowercase().as_str() {
        "securable" | "instant" | "instant_buyout" => "securable",
        "online" => "online",
        "any" => "any",
        _ => "securable",
    }
}

#[cfg(test)]
pub(crate) fn build_trade_payload(req: &TradeSearchRequest) -> serde_json::Value {
    build_trade_payload_at_level(req, 0).0
}

/// GGG's anonymous Trade2 complexity limit is not documented and strictly penalizes
/// `weight`/`count` groups and `pseudo.*` stat expansions.
/// Per-query simplification levels (always starts at 0 so a single complex item never
/// downgrades subsequent simpler queries):
///   0 = Clean `and` only (no weight/count groups), up to 3 stats (allows pseudo)
///   1 = Clean `and` only, strips `pseudo.*` stats, up to 2 stats
///   2 = Clean `and` only, strips `pseudo.*` + optional ilvl/quality, up to 1 stat
///   3 = Minimal fallback: base/category + equipment filters only (0 stat filters)
pub(crate) fn simplification_note_for_level(
    level: u8,
    dropped_filters: usize,
    has_local_scoring: bool,
) -> Option<String> {
    let suffix = if has_local_scoring {
        " · Local similarity active"
    } else {
        ""
    };
    match level {
        0 => {
            if dropped_filters == 0 {
                None
            } else if has_local_scoring {
                Some(format!(
                    "Top 3 stats sent ({dropped_filters} moved to local scoring)"
                ))
            } else {
                Some(format!(
                    "Capped to 3 stats ({dropped_filters} omitted for anonymous Trade2)"
                ))
            }
        }
        1 => Some(format!("Auto-simplified to 2 stats (no pseudo){suffix}")),
        2 => Some(format!("Auto-simplified to 1 key stat{suffix}")),
        _ => Some(format!("Base/equipment fallback only{suffix}")),
    }
}

pub(crate) fn is_query_too_complex(status: u16, body: &str) -> bool {
    status == 400 && body.to_ascii_lowercase().contains("too complex")
}

pub(crate) fn is_pseudo_stat(stat_id: &str) -> bool {
    stat_id.trim().to_ascii_lowercase().starts_with("pseudo.")
}

pub(crate) fn build_trade_payload_at_level(
    req: &TradeSearchRequest,
    level: u8,
) -> (serde_json::Value, usize) {
    let mut query = serde_json::Map::new();
    let status_opt = normalize_status_option(&req.status_option);
    query.insert("status".into(), serde_json::json!({ "option": status_opt }));

    if req.use_exact_unique {
        if let Some(ref name) = req.item_name {
            if !name.trim().is_empty() {
                query.insert("name".into(), serde_json::json!(name.trim()));
            }
        }
    }
    if let Some(ref bt) = req.base_type {
        let cleaned = crate::parser::strip_base_type_prefixes(bt);
        if !cleaned.is_empty() {
            query.insert("type".into(), serde_json::json!(cleaned));
        }
    }

    let (max_and_stats, allow_pseudo, allow_optional_misc) = match level {
        0 => (3usize, true, true),
        1 => (2usize, false, true),
        2 => (1usize, false, false),
        _ => (0usize, false, false),
    };

    // Always flatten into a single clean `and` group for anonymous Trade2 compliance
    // (`weight` and `count` groups trigger HTTP 400 "Query is too complex" when logged out).
    let stripped_pseudo = if !allow_pseudo {
        req.filters
            .iter()
            .filter(|f| is_pseudo_stat(&f.stat_id))
            .count()
    } else {
        0
    };
    let mut candidate_filters: Vec<TradeStatFilterInput> = req
        .filters
        .iter()
        .filter(|f| allow_pseudo || !is_pseudo_stat(&f.stat_id))
        .cloned()
        .collect();

    // If the caller only supplied `extra_stat_groups` (e.g. legacy count/weight), promote
    // any concrete stat entries cleanly into `and` up to the budget.
    if candidate_filters.len() < max_and_stats {
        for grp in &req.extra_stat_groups {
            for f in &grp.filters {
                if !allow_pseudo && is_pseudo_stat(&f.stat_id) {
                    continue;
                }
                if candidate_filters.iter().any(|x| x.stat_id == f.stat_id) {
                    continue;
                }
                candidate_filters.push(TradeStatFilterInput {
                    stat_id: f.stat_id.clone(),
                    min: f.min,
                    max: f.max,
                });
                if candidate_filters.len() >= max_and_stats {
                    break;
                }
            }
            if candidate_filters.len() >= max_and_stats {
                break;
            }
        }
    }

    let dropped_filters = stripped_pseudo + candidate_filters.len().saturating_sub(max_and_stats);

    let and_filters: Vec<serde_json::Value> = candidate_filters
        .into_iter()
        .take(max_and_stats)
        .map(|f| {
            let mut val = serde_json::Map::new();
            if let Some(min) = f.min {
                val.insert("min".into(), serde_json::json!(min));
            }
            if let Some(max) = f.max {
                val.insert("max".into(), serde_json::json!(max));
            }
            serde_json::json!({
                "id": f.stat_id,
                "value": val,
                "disabled": false
            })
        })
        .collect();

    let stat_groups = vec![serde_json::json!({
        "type": "and",
        "filters": and_filters
    })];

    query.insert("stats".into(), serde_json::Value::Array(stat_groups));

    let mut filters = serde_json::Map::new();

    let mut type_f = serde_json::Map::new();
    if let Some(ref cat) = req.category_filter {
        let c = cat.trim();
        if !c.is_empty() {
            type_f.insert("category".into(), serde_json::json!({ "option": c }));
        }
    }
    if let Some(ref rarity) = req.rarity_filter {
        let r = rarity.trim().to_ascii_lowercase();
        if !r.is_empty() {
            type_f.insert("rarity".into(), serde_json::json!({ "option": r }));
        }
    }
    if !type_f.is_empty() {
        filters.insert(
            "type_filters".into(),
            serde_json::json!({ "filters": serde_json::Value::Object(type_f) }),
        );
    }

    let mut misc = serde_json::Map::new();
    if allow_optional_misc {
        if let Some(ilvl) = req.min_item_level {
            misc.insert("ilvl".into(), serde_json::json!({ "min": ilvl }));
        }
        if let Some(qual) = req.min_quality {
            misc.insert("quality".into(), serde_json::json!({ "min": qual }));
        }
    }
    if let Some(corrupted) = req.corrupted {
        misc.insert(
            "corrupted".into(),
            serde_json::json!({ "option": if corrupted { "true" } else { "false" } }),
        );
    }
    if let Some(identified) = req.identified {
        misc.insert(
            "identified".into(),
            serde_json::json!({ "option": if identified { "true" } else { "false" } }),
        );
    }
    if !misc.is_empty() {
        filters.insert("misc_filters".into(), serde_json::json!({ "filters": misc }));
    }

    let mut equip = serde_json::Map::new();
    if let Some(dps) = req.min_total_dps {
        equip.insert("dps".into(), serde_json::json!({ "min": dps }));
    }
    if let Some(pdps) = req.min_physical_dps {
        equip.insert("pdps".into(), serde_json::json!({ "min": pdps }));
    }
    if let Some(edps) = req.min_elemental_dps {
        equip.insert("edps".into(), serde_json::json!({ "min": edps }));
    }
    if let Some(ar) = req.min_armour {
        equip.insert("ar".into(), serde_json::json!({ "min": ar }));
    }
    if let Some(ev) = req.min_evasion {
        equip.insert("ev".into(), serde_json::json!({ "min": ev }));
    }
    if let Some(es) = req.min_energy_shield {
        equip.insert("es".into(), serde_json::json!({ "min": es }));
    }
    if let Some(sp) = req.min_spirit {
        equip.insert("spirit".into(), serde_json::json!({ "min": sp }));
    }
    if let Some(rs) = req.min_rune_sockets {
        equip.insert("rune_sockets".into(), serde_json::json!({ "min": rs }));
    }
    if !equip.is_empty() {
        filters.insert(
            "equipment_filters".into(),
            serde_json::json!({ "filters": equip }),
        );
    }

    if let Some(min_div) = req.min_price_divine {
        filters.insert(
            "trade_filters".into(),
            serde_json::json!({
                "filters": {
                    "price": {
                        "option": "divine",
                        "min": min_div
                    }
                }
            }),
        );
    }

    if !filters.is_empty() {
        query.insert("filters".into(), serde_json::Value::Object(filters));
    }

    let sort_dir = if req.sort_price_desc { "desc" } else { "asc" };

    (
        serde_json::json!({
            "query": serde_json::Value::Object(query),
            "sort": { "price": sort_dir }
        }),
        dropped_filters,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ggg_client::trade2::models::{TradeStatGroupInput, TradeStatWeightedFilter};

    #[test]
    fn builds_instant_buyout_payload_by_default() {
        let req = TradeSearchRequest {
            league: "Standard".to_string(),
            item_name: None,
            base_type: Some("Gothic Quarterstaff".to_string()),
            category_filter: Some("weapon.warstaff".to_string()),
            use_exact_unique: false,
            rarity_filter: Some("normal".to_string()),
            min_item_level: Some(82),
            min_quality: Some(24),
            min_rune_sockets: Some(3),
            min_spirit: None,
            min_total_dps: None,
            min_physical_dps: None,
            min_elemental_dps: None,
            min_armour: None,
            min_evasion: None,
            min_energy_shield: None,
            corrupted: Some(false),
            identified: None,
            exclude_seller_account: None,
            status_option: "securable".to_string(),
            min_price_divine: None,
            sort_price_desc: false,
            filters: vec![],
            extra_stat_groups: vec![],
            fetch_limit: None,
            local_scoring: None,
        };
        let payload = build_trade_payload(&req);
        assert_eq!(payload["query"]["status"]["option"], "securable");
        assert_eq!(payload["query"]["type"], "Gothic Quarterstaff");
        assert_eq!(
            payload["query"]["filters"]["type_filters"]["filters"]["rarity"]["option"],
            "normal"
        );
        assert_eq!(
            payload["query"]["filters"]["equipment_filters"]["filters"]["rune_sockets"]["min"],
            3
        );
        assert_eq!(
            payload["query"]["filters"]["misc_filters"]["filters"]["quality"]["min"],
            24
        );
    }

    #[test]
    fn complexity_ladder_strips_weight_and_pseudo_for_anonymous_queries() {
        let req = TradeSearchRequest {
            league: "Standard".to_string(),
            item_name: None,
            base_type: None,
            category_filter: Some("accessory.ring".to_string()),
            use_exact_unique: false,
            rarity_filter: Some("nonunique".to_string()),
            min_item_level: Some(80),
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
            identified: None,
            exclude_seller_account: None,
            status_option: "securable".to_string(),
            min_price_divine: None,
            sort_price_desc: false,
            filters: vec![
                TradeStatFilterInput {
                    stat_id: "explicit.stat_1".to_string(),
                    min: Some(30.0),
                    max: None,
                },
                TradeStatFilterInput {
                    stat_id: "pseudo.pseudo_total_elemental_resistance".to_string(),
                    min: Some(60.0),
                    max: None,
                },
                TradeStatFilterInput {
                    stat_id: "explicit.stat_2".to_string(),
                    min: Some(50.0),
                    max: None,
                },
            ],
            extra_stat_groups: vec![TradeStatGroupInput {
                group_type: "weight".to_string(),
                min: Some(100.0),
                filters: vec![TradeStatWeightedFilter {
                    stat_id: "explicit.stat_3".to_string(),
                    weight: Some(1.0),
                    min: None,
                    max: None,
                }],
            }],
            fetch_limit: None,
            local_scoring: None,
        };

        let (l0, d0) = build_trade_payload_at_level(&req, 0);
        assert_eq!(d0, 0);
        assert_eq!(l0["query"]["stats"].as_array().unwrap().len(), 1);
        assert_eq!(l0["query"]["stats"][0]["type"], "and");
        assert_eq!(l0["query"]["stats"][0]["filters"].as_array().unwrap().len(), 3);

        let (l1, d1) = build_trade_payload_at_level(&req, 1);
        assert_eq!(d1, 1);
        let l1_filters = l1["query"]["stats"][0]["filters"].as_array().unwrap();
        assert_eq!(l1_filters.len(), 2);
        assert!(l1_filters
            .iter()
            .all(|f| !f["id"].as_str().unwrap().starts_with("pseudo.")));

        let (l2, d2) = build_trade_payload_at_level(&req, 2);
        assert_eq!(d2, 2);
        assert_eq!(l2["query"]["stats"][0]["filters"].as_array().unwrap().len(), 1);
        assert!(l2["query"]["filters"]["misc_filters"]["filters"].get("ilvl").is_none());

        let (l3, d3) = build_trade_payload_at_level(&req, 3);
        assert_eq!(d3, 3);
        assert_eq!(l3["query"]["stats"][0]["filters"].as_array().unwrap().len(), 0);
    }

    #[test]
    fn reports_dropped_filters_at_level_zero_when_exceeding_three() {
        let req = TradeSearchRequest {
            league: "Standard".to_string(),
            item_name: None,
            base_type: None,
            category_filter: Some("accessory.ring".to_string()),
            use_exact_unique: false,
            rarity_filter: Some("rare".to_string()),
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
            corrupted: None,
            identified: None,
            exclude_seller_account: None,
            status_option: "securable".to_string(),
            min_price_divine: None,
            sort_price_desc: false,
            filters: (1..=5)
                .map(|i| TradeStatFilterInput {
                    stat_id: format!("explicit.stat_{i}"),
                    min: Some(10.0),
                    max: None,
                })
                .collect(),
            extra_stat_groups: vec![],
            fetch_limit: None,
            local_scoring: None,
        };

        let (payload, dropped) = build_trade_payload_at_level(&req, 0);
        assert_eq!(payload["query"]["stats"][0]["filters"].as_array().unwrap().len(), 3);
        assert_eq!(dropped, 2);
        assert_eq!(
            simplification_note_for_level(0, dropped, true).as_deref(),
            Some("Top 3 stats sent (2 moved to local scoring)")
        );
        assert_eq!(
            simplification_note_for_level(0, dropped, false).as_deref(),
            Some("Capped to 3 stats (2 omitted for anonymous Trade2)")
        );
        assert_eq!(simplification_note_for_level(0, 0, true), None);
    }
}
