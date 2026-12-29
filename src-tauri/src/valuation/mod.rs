pub mod affix_db;
pub mod archetypes;
pub mod base_advisor;
pub mod corruption_advisor;
pub mod craft_advisor;
pub mod currency_rates;
pub mod price_estimator;
pub mod similarity_scorer;
pub mod stash_valuator;
pub mod waystone_safety;

use serde::{Deserialize, Serialize};

use crate::ggg_client::stat_matcher::StatDictionary;
use crate::parser::{ItemRarity, ParsedItem};

pub use archetypes::{ItemArchetype, ModifierFilterPlan, SmartFilterPlan};
pub use base_advisor::{standard_max_sockets, BaseAlertTier, BasePotentialReport};
pub use corruption_advisor::{
    summarize_corrupted_jackpots, CorruptedJackpotInspection, CorruptedTraitSummary,
    CorruptionPotentialReport, OverRollTarget,
};
pub use craft_advisor::{
    analyze_craft_potential, analyze_craft_potential_with_economy, CraftActionTier,
    CraftPotentialReport, CraftSignal, CraftSignalKind, FinishedStatProjection,
};
pub use currency_rates::CurrencyRates;
pub use price_estimator::{estimate_market_price, PriceEstimate, ValuationConfidence};
pub use similarity_scorer::{score_listings_locally, LocalScoringMod, LocalScoringProfile};
pub use stash_valuator::{
    evaluate_stash_entries, EconomySnapshot, RawStashEntry, StashItemStatus,
    StashValuationResponse, StashValuedItem,
};
pub use waystone_safety::{evaluate_waystone_safety, HazardMatch, WaystoneSafetyReport};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub enum OfflineTriageVerdict {
    VendorOrSkip,
    CheapCraftFirst,
    SellAsCraftBase,
    #[default]
    PriceCheckRecommended,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ItemValuationPlan {
    pub archetype: ItemArchetype,
    pub archetype_label: String,
    pub summary_hint: String,
    pub smart_filters: SmartFilterPlan,
    pub base_potential: Option<BasePotentialReport>,
    pub corruption_potential: Option<CorruptionPotentialReport>,
    pub craft_potential: Option<CraftPotentialReport>,
    pub offline_score: u8,
    pub offline_reasons: Vec<String>,
    pub triage_verdict: OfflineTriageVerdict,
    pub triage_label: String,
    pub triage_detail: String,
}

fn compute_offline_triage(
    item: &ParsedItem,
    archetype: &ItemArchetype,
    base_potential: Option<&BasePotentialReport>,
    corruption_potential: Option<&CorruptionPotentialReport>,
    craft_potential: Option<&CraftPotentialReport>,
) -> (u8, Vec<String>, OfflineTriageVerdict, String, String) {
    if let Some((sc, st, bdg, nt)) = stash_valuator::score_endgame_item_offline(item) {
        return match st {
            StashItemStatus::HighValueAlert | StashItemStatus::NeedsTradeCheck => (
                sc,
                Vec::new(),
                OfflineTriageVerdict::PriceCheckRecommended,
                bdg.unwrap_or_else(|| "Endgame Item".to_string()),
                nt,
            ),
            _ => (
                sc,
                Vec::new(),
                OfflineTriageVerdict::VendorOrSkip,
                "Skip / Low-Tier Endgame Key".to_string(),
                nt,
            ),
        };
    }

    match item.rarity {
        ItemRarity::Currency | ItemRarity::Gem => (
            75,
            Vec::new(),
            OfflineTriageVerdict::PriceCheckRecommended,
            "Instant Economy Item".to_string(),
            "Check automatic market snapshot price.".to_string(),
        ),
        ItemRarity::Unique => {
            if let Some(cp) = corruption_potential.filter(|c| !c.already_hit_jackpots.is_empty()) {
                (
                    96,
                    cp.already_hit_jackpots.clone(),
                    OfflineTriageVerdict::PriceCheckRecommended,
                    "Corrupted Unique Jackpot — Price Check!".to_string(),
                    cp.already_hit_jackpots.join(" · "),
                )
            } else if *archetype == ItemArchetype::UniqueVariant {
                (
                    92,
                    Vec::new(),
                    OfflineTriageVerdict::PriceCheckRecommended,
                    "Boss Variant Unique — Price Exact Mods!".to_string(),
                    "Market value swings 10×–100× by rolled variant — click Auto-Price (ignore generic floor).".to_string(),
                )
            } else {
                (
                    70,
                    Vec::new(),
                    OfflineTriageVerdict::PriceCheckRecommended,
                    "Unique Item — Check Floor / Roll Price".to_string(),
                    "Compare snapshot floor or top-percentile rolls before listing.".to_string(),
                )
            }
        }
        ItemRarity::Normal | ItemRarity::Magic => {
            if let Some(bp) = base_potential.filter(|b| b.tier == BaseAlertTier::CorruptedBaseWarning)
            {
                let detail = bp
                    .highlights
                    .first()
                    .cloned()
                    .unwrap_or_else(|| "Corrupted base cannot be crafted further.".to_string());
                (
                    bp.score,
                    bp.highlights.clone(),
                    OfflineTriageVerdict::VendorOrSkip,
                    "Skip / Uncraftable Corrupted Base".to_string(),
                    detail,
                )
            } else if let Some((cp, sig)) = craft_potential.and_then(|cp| {
                cp.signals
                    .iter()
                    .find(|s| s.action_tier == CraftActionTier::DoItYourselfCheap)
                    .map(|s| (cp, s))
            }) {
                (
                    cp.score,
                    vec![sig.headline.clone()],
                    OfflineTriageVerdict::CheapCraftFirst,
                    "Cheap Essence Starter — Upgrade or List".to_string(),
                    sig.headline.clone(),
                )
            } else if let Some(bp) = base_potential.filter(|b| {
                matches!(
                    b.tier,
                    BaseAlertTier::ChaseChanceBase
                        | BaseAlertTier::ExceptionalBase
                        | BaseAlertTier::EndgameCraftingBase
                )
            }) {
                let detail = bp
                    .highlights
                    .first()
                    .cloned()
                    .unwrap_or_else(|| "In-demand crafting or Chance base.".to_string());
                (
                    bp.score,
                    bp.highlights.clone(),
                    OfflineTriageVerdict::SellAsCraftBase,
                    format!("Sell Base: {}", bp.badge),
                    detail,
                )
            } else {
                (
                    20,
                    Vec::new(),
                    OfflineTriageVerdict::VendorOrSkip,
                    "Skip / Low-Value Base".to_string(),
                    "Standard low-demand base — safe to leave or vendor.".to_string(),
                )
            }
        }
        ItemRarity::Rare => {
            let (rare_score, reasons) = stash_valuator::score_rare_offline(item);
            let is_exceptional = base_potential
                .map(|b| b.is_exceptional_quality || b.is_exceptional_sockets)
                .unwrap_or(false);
            let offline_score = if is_exceptional {
                rare_score.max(92)
            } else {
                rare_score.max(craft_potential.map(|c| c.score).unwrap_or(0))
            };

            if is_exceptional {
                (
                    offline_score,
                    reasons,
                    OfflineTriageVerdict::PriceCheckRecommended,
                    "Exceptional Drop-Only Rare — Price Check!".to_string(),
                    "Over-cap quality or rune sockets detected.".to_string(),
                )
            } else if let Some(sig) = craft_potential.and_then(|cp| {
                cp.signals
                    .iter()
                    .find(|s| s.action_tier == CraftActionTier::DoItYourselfCheap)
            }) {
                (
                    offline_score,
                    reasons,
                    OfflineTriageVerdict::CheapCraftFirst,
                    "Polish Before Selling (+20% Q + Runes)".to_string(),
                    sig.headline.clone(),
                )
            } else if let Some((cp, sig)) = craft_potential.and_then(|cp| {
                cp.signals
                    .iter()
                    .find(|s| {
                        s.kind == CraftSignalKind::FracturedCoreBase
                            || (matches!(
                                s.action_tier,
                                CraftActionTier::SellAsCraftingBase
                                    | CraftActionTier::HighBudgetOmenCraft
                            ) && rare_score < 65)
                    })
                    .map(|s| (cp, s))
            }) {
                (
                    offline_score,
                    reasons,
                    OfflineTriageVerdict::SellAsCraftBase,
                    format!("Sell as Craft Base ({})", cp.primary_badge),
                    sig.headline.clone(),
                )
            } else if rare_score >= 55 {
                let detail = if reasons.is_empty() {
                    "Solid affix combination — click Auto-Price for Quick Sell target.".to_string()
                } else {
                    reasons.join(" · ")
                };
                (
                    offline_score,
                    reasons,
                    OfflineTriageVerdict::PriceCheckRecommended,
                    format!("Worth Pricing (Score {rare_score}/100)"),
                    detail,
                )
            } else {
                (
                    offline_score,
                    reasons,
                    OfflineTriageVerdict::VendorOrSkip,
                    format!("Vendor / Disenchant (Score {rare_score}/100)"),
                    "Low commercial affix demand — safe to vendor without spending a Trade query."
                        .to_string(),
                )
            }
        }
        _ => (
            20,
            Vec::new(),
            OfflineTriageVerdict::VendorOrSkip,
            "Skip / Non-Tradeable".to_string(),
            "Standard non-commercial item.".to_string(),
        ),
    }
}

/// Runs 100% offline valuation analysis on a parsed & stat-enriched PoE 2 item (0 network calls).
pub fn analyze_item(item: &mut ParsedItem, stat_dict: &StatDictionary) {
    analyze_item_with_economy(item, stat_dict, None, None);
}

/// Runs 100% offline valuation analysis enriched with optional cached live economy rates & snapshot
/// (0 network calls).
pub fn analyze_item_with_economy(
    item: &mut ParsedItem,
    stat_dict: &StatDictionary,
    rates: Option<&CurrencyRates>,
    snapshot: Option<&EconomySnapshot>,
) {
    affix_db::enrich_item_affixes_offline(item);

    let base_potential = base_advisor::analyze_base_potential(item);
    let corruption_potential = corruption_advisor::build_corruption_report(item);
    let craft_potential =
        craft_advisor::analyze_craft_potential_with_economy(item, rates, snapshot);
    let (archetype, archetype_label, summary_hint, smart_filters) =
        archetypes::build_smart_filter_plan(
            item,
            stat_dict,
            base_potential.as_ref(),
            corruption_potential.as_ref(),
        );
    let (offline_score, offline_reasons, triage_verdict, triage_label, triage_detail) =
        compute_offline_triage(
            item,
            &archetype,
            base_potential.as_ref(),
            corruption_potential.as_ref(),
            craft_potential.as_ref(),
        );

    item.valuation = Some(ItemValuationPlan {
        archetype,
        archetype_label,
        summary_hint,
        smart_filters,
        base_potential,
        corruption_potential,
        craft_potential,
        offline_score,
        offline_reasons,
        triage_verdict,
        triage_label,
        triage_detail,
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::parse_poe2_item;

    #[test]
    fn classifies_offline_triage_verdicts() {
        let dict = StatDictionary::default();

        // 1. Trash Rare -> VendorOrSkip
        let mut trash = parse_poe2_item(
            "Item Class: Boots\nRarity: Rare\nRusty Stride\nIron Greaves\n--------\nArmour: 42\n--------\nItem Level: 45\n--------\n5.2 Life Regeneration per second\n12% increased Light Radius",
        )
        .unwrap();
        analyze_item(&mut trash, &dict);
        let tv = trash.valuation.unwrap();
        assert_eq!(tv.triage_verdict, OfflineTriageVerdict::VendorOrSkip);

        // 2. 0% Q 340 ES Chest -> CheapCraftFirst
        let mut chest = parse_poe2_item(
            "Item Class: Body Armours\nRarity: Rare\nAstral Shroud\nExpert Robe\n--------\nEnergy Shield: 340 (augmented)\n--------\nItem Level: 82\n--------\n{ Prefix Modifier \"Unassailable\" (Tier: 1) — Defences, Energy Shield }\n+112(95-120) to maximum Energy Shield\n{ Prefix Modifier \"Invincible\" (Tier: 2) — Defences, Energy Shield }\n100(85-105)% increased Energy Shield",
        )
        .unwrap();
        analyze_item(&mut chest, &dict);
        let cv = chest.valuation.unwrap();
        assert_eq!(cv.triage_verdict, OfflineTriageVerdict::CheapCraftFirst);

        // 3. White Stellar Amulet -> SellAsCraftBase
        let mut stellar = parse_poe2_item(
            "Item Class: Amulets\nRarity: Normal\nStellar Amulet\n--------\nItem Level: 70",
        )
        .unwrap();
        analyze_item(&mut stellar, &dict);
        let sv = stellar.valuation.unwrap();
        assert_eq!(sv.triage_verdict, OfflineTriageVerdict::SellAsCraftBase);

        // 4. Strong Fractured T1 base -> SellAsCraftBase
        let mut fractured = parse_poe2_item(
            "Item Class: Boots\nRarity: Rare\nTempest Tread\nExpert Greaves\n--------\nArmour: 240 (augmented)\n--------\nItem Level: 82\n--------\n{ Prefix Modifier \"Bumpy\" (Tier: 7) }\n+14(10-18) to Armour\n{ Prefix Modifier \"Tiny\" (Tier: 8) }\n+12(10-18) to maximum Life\n{ Suffix Modifier \"of the Cheetah\" (Tier: 1) }\n35% increased Movement Speed (fractured)\n{ Suffix Modifier \"of the Glacier\" (Tier: 1) }\n+43(41-45)% to Cold Resistance\n{ Suffix Modifier \"of the Volcano\" (Tier: 2) }\n+38(35-40)% to Fire Resistance",
        )
        .unwrap();
        analyze_item(&mut fractured, &dict);
        let fv = fractured.valuation.unwrap();
        assert_eq!(fv.triage_verdict, OfflineTriageVerdict::SellAsCraftBase);

        // 5. Strong Rare Jewel -> PriceCheckRecommended
        let mut jewel = parse_poe2_item(
            "Item Class: Jewels\nRarity: Rare\nApocalypse Heart\nSapphire\n--------\nItem Level: 80\n--------\n15% increased Maximum Energy Shield\n22% increased Critical Damage Bonus\n10% increased Cast Speed\n12% increased Lightning Damage",
        )
        .unwrap();
        analyze_item(&mut jewel, &dict);
        let jv = jewel.valuation.unwrap();
        assert_eq!(jv.triage_verdict, OfflineTriageVerdict::PriceCheckRecommended);
        assert!(jv.offline_score >= 92);
    }

    #[test]
    fn plain_ctrl_c_rare_unlocks_craft_advisor_via_affix_db() {
        let dict = StatDictionary::default();

        // Plain Ctrl+C fractured boots (NO { Prefix/Suffix Modifier } headers!)
        let mut plain_fractured = parse_poe2_item(
            "Item Class: Boots\nRarity: Rare\nTempest Tread\nExpert Greaves\n--------\nArmour: 240 (augmented)\n--------\nItem Level: 82\n--------\n+14 to Armour\n+12 to maximum Life\n35% increased Movement Speed (fractured)\n+43% to Cold Resistance\n+38% to Fire Resistance",
        )
        .unwrap();
        assert!(!plain_fractured.has_advanced_mod_info);
        analyze_item(&mut plain_fractured, &dict);

        assert_eq!(plain_fractured.open_prefixes, Some(0));
        assert_eq!(plain_fractured.open_suffixes, Some(1));
        let val = plain_fractured.valuation.expect("valuation plan");
        let cp = val.craft_potential.expect("craft potential unlocked");
        assert!(cp
            .signals
            .iter()
            .any(|s| s.kind == CraftSignalKind::FracturedCoreBase));
        assert_eq!(val.triage_verdict, OfflineTriageVerdict::SellAsCraftBase);
    }

    #[test]
    fn phase3_magic_tablet_and_waystones_classification_and_triage() {
        let dict = StatDictionary::default();

        // 1. Magic single-line Breach Precursor Tablet
        let mut tablet = parse_poe2_item(
            "Item Class: Tablets\nRarity: Magic\nBountiful Breach Precursor Tablet of Plenty\n--------\nItem Level: 80\n--------\nCan be used in a personal Map Device to add Breach to maps.\n--------\n15% increased Quantity of Items found in your Maps\n1 additional Breach in Area",
        )
        .unwrap();
        assert_eq!(tablet.base_type, "Breach Precursor Tablet");
        assert_eq!(tablet.item_class, "Tablets");
        assert!(tablet.modifiers.iter().all(|m| !m.text.to_ascii_lowercase().contains("map device")));
        analyze_item(&mut tablet, &dict);
        let tv = tablet.valuation.expect("tablet valuation");
        assert_eq!(tv.archetype, ItemArchetype::EndgameTablet);
        assert!(tv.craft_potential.is_none());
        assert!(tv.base_potential.is_none());
        assert_eq!(tv.triage_verdict, OfflineTriageVerdict::PriceCheckRecommended);

        // 2. Waystone T16 / Delirious T15 vs T6
        let mut t16 = parse_poe2_item(
            "Rarity: Rare\nDoom Road\nWaystone (Tier 16)\n--------\nItem Level: 82\n--------\n30% increased Quantity of Items found in this Area",
        )
        .unwrap();
        assert_eq!(t16.item_class, "Waystones");
        assert_eq!(t16.waystone_tier, Some(16));
        analyze_item(&mut t16, &dict);
        let t16v = t16.valuation.expect("t16 valuation");
        assert_eq!(t16v.archetype, ItemArchetype::EndgameWaystone);
        assert!(t16v.offline_score >= 88);
        assert_eq!(t16v.triage_verdict, OfflineTriageVerdict::PriceCheckRecommended);

        let mut deli_t15 = parse_poe2_item(
            "Rarity: Rare\nMadness Path\nWaystone (Tier 15)\n--------\nItem Level: 81\n--------\nPlayers in Area are 42% Delirious",
        )
        .unwrap();
        analyze_item(&mut deli_t15, &dict);
        let dv = deli_t15.valuation.expect("delirious t15 valuation");
        assert!(dv.offline_score >= 88);
        assert_eq!(dv.triage_verdict, OfflineTriageVerdict::PriceCheckRecommended);

        let mut t6 = parse_poe2_item(
            "Rarity: Magic\nBrutal Waystone (Tier 6) of Hordes\n--------\nItem Level: 70\n--------\n20% increased Pack Size",
        )
        .unwrap();
        assert_eq!(t6.base_type, "Waystone (Tier 6)");
        assert_eq!(t6.waystone_tier, Some(6));
        assert_eq!(t6.item_class, "Waystones");
        analyze_item(&mut t6, &dict);
        let t6v = t6.valuation.expect("t6 valuation");
        assert_eq!(t6v.triage_verdict, OfflineTriageVerdict::VendorOrSkip);
        assert!(t6v.offline_score < 30);
    }

    #[test]
    fn phase3_boss_variant_uniques_and_negative_roll_min() {
        let dict = StatDictionary::default();

        // Against the Darkness
        let mut atd = parse_poe2_item(
            "Item Class: Jewels\nRarity: Unique\nAgainst the Darkness\nTime-Lost Diamond\n--------\nItem Level: 82\n--------\nSmall Passive Skills in Radius also grant 4% increased Spirit\nNotable Passive Skills in Radius also grant +12% to Fire Resistance",
        )
        .unwrap();
        analyze_item(&mut atd, &dict);
        let atdv = atd.valuation.expect("atd valuation");
        assert_eq!(atdv.archetype, ItemArchetype::UniqueVariant);
        assert!(atdv.smart_filters.modifier_plans[0].enabled);
        assert!(atdv.smart_filters.modifier_plans[1].enabled);

        // Prism of Belief (+3 Spark)
        let mut prism = parse_poe2_item(
            "Item Class: Jewels\nRarity: Unique\nPrism of Belief\nDiamond\n--------\nItem Level: 82\n--------\n+3 to Level of all Spark Skills",
        )
        .unwrap();
        analyze_item(&mut prism, &dict);
        let pv = prism.valuation.expect("prism valuation");
        assert_eq!(pv.archetype, ItemArchetype::UniqueVariant);
        assert!(pv.smart_filters.modifier_plans[0].enabled);
        assert_eq!(pv.smart_filters.modifier_plans[0].recommended_min, Some(3.0));

        // Morior Invictus (5-socket)
        let mut morior = parse_poe2_item(
            "Item Class: Body Armours\nRarity: Unique\nMorior Invictus\nGrand Regalia\n--------\nSockets: S S S S S\n--------\nItem Level: 82\n--------\n+10% to all Elemental Resistances per Socketed Rune or Soul Core\n5% increased Attributes per Socketed Rune or Soul Core",
        )
        .unwrap();
        analyze_item(&mut morior, &dict);
        let mv = morior.valuation.expect("morior valuation");
        assert_eq!(mv.archetype, ItemArchetype::UniqueVariant);
        assert_eq!(mv.smart_filters.min_rune_sockets, Some(5));
        assert!(mv.smart_filters.modifier_plans[0].enabled);
        assert!(mv.smart_filters.modifier_plans[1].enabled);

        // Controlled Metamorphosis negative cold res roll (-8% -> <= -8.0, never -7.0)
        let mut cm = parse_poe2_item(
            "Item Class: Jewels\nRarity: Unique\nControlled Metamorphosis\nDiamond\n--------\nItem Level: 82\n--------\nOnly affects Passives in Very Large Ring\n-8% to Cold Resistance",
        )
        .unwrap();
        analyze_item(&mut cm, &dict);
        let cmv = cm.valuation.expect("cm valuation");
        assert_eq!(cmv.archetype, ItemArchetype::UniqueVariant);
        let res_plan = &cmv.smart_filters.modifier_plans[1];
        assert!(res_plan.enabled);
        let rec = res_plan.recommended_min.expect("negative min present");
        assert!(rec <= -8.0, "expected <= -8.0, got {rec}");
    }
}
