use std::collections::HashSet;

use serde::{Deserialize, Serialize};

use crate::ggg_client::trade2_api::TradeListing;

use super::currency_rates::CurrencyRates;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum ValuationConfidence {
    High,
    Medium,
    Low,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PriceEstimate {
    pub quick_sell_exalted: f64,
    pub recommended_exalted: f64,
    pub patient_sell_exalted: f64,
    pub p25_exalted: f64,
    pub median_exalted: f64,
    pub p75_exalted: f64,
    pub quick_sell_label: String,
    pub recommended_label: String,
    pub patient_sell_label: String,
    pub fair_range_label: String,
    pub confidence: ValuationConfidence,
    pub confidence_reason: String,
    pub sample_size: usize,
    pub unique_sellers: usize,
    pub outliers_filtered: usize,
    pub divine_rate_used: f64,
    #[serde(default)]
    pub high_match_count: usize,
    #[serde(default)]
    pub avg_similarity_pct: Option<f64>,
    #[serde(default)]
    pub price_fix_suspects_count: usize,
    #[serde(default)]
    pub duplicate_seller_skipped_count: usize,
    #[serde(default)]
    pub fresh_snipes_count: usize,
}

fn percentile(sorted: &[f64], p: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    if sorted.len() == 1 {
        return sorted[0];
    }
    let idx = p.clamp(0.0, 1.0) * (sorted.len() - 1) as f64;
    let lo = idx.floor() as usize;
    let hi = idx.ceil() as usize;
    if lo == hi {
        sorted[lo]
    } else {
        let frac = idx - lo as f64;
        sorted[lo] + frac * (sorted[hi] - sorted[lo])
    }
}

fn weighted_percentile(sorted_pairs: &[(f64, f64)], p: f64) -> f64 {
    if sorted_pairs.is_empty() {
        return 0.0;
    }
    if sorted_pairs.len() == 1 {
        return sorted_pairs[0].0;
    }
    let total_w: f64 = sorted_pairs.iter().map(|&(_, w)| w.max(0.01)).sum();
    if total_w <= 0.0 {
        return sorted_pairs[0].0;
    }
    let target = p.clamp(0.0, 1.0) * total_w;
    let mut cum = 0.0;
    for (i, &(val, w)) in sorted_pairs.iter().enumerate() {
        let ww = w.max(0.01);
        let next = cum + ww;
        if next >= target {
            if i == 0 || (next - cum).abs() < 1e-9 {
                return val;
            }
            let prev_val = sorted_pairs[i - 1].0;
            let frac = ((target - cum) / ww).clamp(0.0, 1.0);
            return prev_val + frac * (val - prev_val);
        }
        cum = next;
    }
    sorted_pairs.last().map(|x| x.0).unwrap_or(0.0)
}

fn similarity_weight(sim: Option<f64>) -> f64 {
    match sim {
        Some(s) => {
            let norm = (s / 100.0).clamp(0.1, 1.0);
            0.5 + norm * norm * 1.25
        }
        None => 1.0,
    }
}

fn listing_age_hours(indexed_at: &str) -> Option<f64> {
    let dt = chrono::DateTime::parse_from_rfc3339(indexed_at).ok()?;
    let secs = chrono::Utc::now().signed_duration_since(dt).num_seconds();
    if secs < 0 {
        return Some(0.0);
    }
    Some(secs as f64 / 3600.0)
}

/// Normalizes mixed-currency listings into Exalted equivalents, sorts by true normalized price
/// (correcting GGG's stale internal Divine:Exalted ratio), deduplicates same-seller cartels,
/// applies PoE 2 Async Instant-Buyout vs Whisper price-fixer rules, and computes 3-tier sell prices.
pub fn estimate_market_price(
    listings: &mut [TradeListing],
    total: u64,
    rates: &CurrencyRates,
) -> Option<PriceEstimate> {
    if listings.is_empty() {
        return None;
    }

    let mut all_ex: Vec<(usize, f64)> = Vec::new();
    for (idx, l) in listings.iter_mut().enumerate() {
        l.outlier_tag = None;
        if let Some(ex) = rates.to_exalted(l.price_amount, &l.price_currency) {
            l.exalted_equiv = Some(ex);
            all_ex.push((idx, ex));
        } else {
            l.exalted_equiv = None;
        }
    }

    if all_ex.is_empty() {
        return None;
    }

    // 1. Sort ascending by TRUE Exalted-equivalent value (fixes GGG's internal currency sort lag).
    all_ex.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));

    // 2. Build seller-deduplicated price series so 1 account listing 5 fake 1-Exalt items counts ONCE.
    let mut seen_ref_sellers: HashSet<String> = HashSet::new();
    let mut dedup_all: Vec<(usize, f64)> = Vec::new();
    let mut duplicate_seller_skipped_count: usize = 0;
    for &(idx, ex) in &all_ex {
        let seller_key = listings[idx].seller_account.trim().to_ascii_lowercase();
        if seller_key.is_empty() || seen_ref_sellers.insert(seller_key) {
            dedup_all.push((idx, ex));
        } else {
            listings[idx].outlier_tag = Some("duplicate_seller".to_string());
            duplicate_seller_skipped_count += 1;
        }
    }

    // Reference median skips the cheapest 1-2 unique sellers when >= 5 unique sellers exist.
    let ref_median = if dedup_all.len() >= 5 {
        let tail: Vec<f64> = dedup_all.iter().skip(2).map(|(_, v)| *v).collect();
        percentile(&tail, 0.5)
    } else {
        let vals: Vec<f64> = dedup_all.iter().map(|(_, v)| *v).collect();
        percentile(&vals, 0.5)
    };

    // 3. Classify outliers respecting PoE 2's Async Instant Buyout (`securable`) mechanics:
    // - If local similarity scoring is active and >= 3 unique sellers match >= 60%,
    //   exclude low-similarity (< 45%) filler listings so 2-mod items never tank 5-mod Rare prices.
    // - Non-instant whisper listings sitting at < 45% of ref_median are classic price-fixers.
    // - Instant Buyout (`is_instant_buyout == true`) CANNOT be fake-held by a price-fixer:
    //   * If brand new (< 20 min old) and < 45% of ref_median, it's a live snipe misprice
    //     (flagged `fresh_snipe` and excluded from your sell target so 1 misclick doesn't tank your sale).
    //   * If sitting unsold on Instant Buyout for >= 20 min, it is REAL available supply!
    let strong_sim_count = dedup_all
        .iter()
        .filter(|&&(idx, _)| listings[idx].similarity_score.unwrap_or(100.0) >= 60.0)
        .count();
    let enforce_similarity_floor = dedup_all
        .iter()
        .any(|&(idx, _)| listings[idx].similarity_score.is_some())
        && strong_sim_count >= 3;

    let mut clean_prices: Vec<f64> = Vec::new();
    let mut clean_weighted: Vec<(f64, f64)> = Vec::new();
    let mut clean_entries: Vec<(f64, bool, Option<f64>, Option<f64>)> = Vec::new();
    let mut clean_sims: Vec<f64> = Vec::new();
    let mut outliers_filtered: usize = 0;
    let mut price_fix_suspects_count: usize = 0;
    let mut fresh_snipes_count: usize = 0;

    for (pos, &(idx, ex)) in dedup_all.iter().enumerate() {
        let listing = &mut listings[idx];
        let age_hrs = listing_age_hours(&listing.indexed_at);

        if enforce_similarity_floor {
            if let Some(sim) = listing.similarity_score {
                if sim < 45.0 {
                    listing.outlier_tag = Some("low_similarity".to_string());
                    outliers_filtered += 1;
                    continue;
                }
            }
        }

        let is_low_outlier = pos < 3
            && dedup_all.len() >= 4
            && ref_median > 0.0
            && ex < ref_median * 0.45;

        if is_low_outlier && !listing.is_instant_buyout {
            listing.outlier_tag = Some("suspected_price_fix".to_string());
            price_fix_suspects_count += 1;
            outliers_filtered += 1;
            continue;
        }

        if is_low_outlier && listing.is_instant_buyout && age_hrs.unwrap_or(1.0) < 0.35 {
            listing.outlier_tag = Some("fresh_snipe".to_string());
            fresh_snipes_count += 1;
            outliers_filtered += 1;
            continue;
        }

        if let Some(hrs) = age_hrs {
            if hrs >= 72.0 {
                listing.outlier_tag = Some("stale_listing".to_string());
            }
        }

        clean_prices.push(ex);
        clean_weighted.push((ex, similarity_weight(listing.similarity_score)));
        clean_entries.push((ex, listing.is_instant_buyout, age_hrs, listing.similarity_score));
        if let Some(sim) = listing.similarity_score {
            clean_sims.push(sim);
        }
    }

    if clean_prices.is_empty() {
        clean_prices = dedup_all.iter().map(|(_, v)| *v).collect();
        clean_weighted = dedup_all
            .iter()
            .map(|&(idx, v)| (v, similarity_weight(listings[idx].similarity_score)))
            .collect();
        clean_entries = dedup_all
            .iter()
            .map(|&(idx, ex)| {
                let l = &listings[idx];
                (
                    ex,
                    l.is_instant_buyout,
                    listing_age_hours(&l.indexed_at),
                    l.similarity_score,
                )
            })
            .collect();
        clean_sims = dedup_all
            .iter()
            .filter_map(|&(idx, _)| listings[idx].similarity_score)
            .collect();
        outliers_filtered = 0;
        price_fix_suspects_count = 0;
        fresh_snipes_count = 0;
    }

    clean_prices.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    clean_weighted.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
    clean_entries.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
    let has_similarity = !clean_sims.is_empty();
    let stagnant_matches: Vec<f64> = clean_entries
        .iter()
        .filter(|&&(_, is_instant, age, sim)| {
            is_instant
                && age.unwrap_or(0.0) >= 18.0
                && (!has_similarity || sim.unwrap_or(100.0) >= 65.0)
        })
        .map(|&(ex, _, _, _)| ex)
        .collect();
    // Require at least 2 stagnant >=18h Instant Buyout sellers so a single outlier never caps the price.
    let stagnant_instant_ceiling: Option<f64> = if stagnant_matches.len() >= 2 {
        stagnant_matches.first().copied()
    } else {
        None
    };
    let p25 = if has_similarity {
        weighted_percentile(&clean_weighted, 0.25)
    } else {
        percentile(&clean_prices, 0.25)
    };
    let median = if has_similarity {
        weighted_percentile(&clean_weighted, 0.50)
    } else {
        percentile(&clean_prices, 0.50)
    };
    let p75 = if has_similarity {
        weighted_percentile(&clean_weighted, 0.75)
    } else {
        percentile(&clean_prices, 0.75)
    };

    // Real-world PoE 2 selling prices (Trade2 returns the 10 CHEAPEST available listings!):
    // On Instant Buyout (`securable`), buyers buy from the bottom of the list upward —
    // NEVER at the top-10 median (P50/P80), which gets dragged up by overpriced 1-Divine listings at #9-#10.
    let instant_count = clean_entries
        .iter()
        .filter(|&&(_, is_instant, _, _)| is_instant)
        .count();
    let is_securable_market = instant_count * 2 >= clean_prices.len();

    let (mut quick_sell, mut recommended, mut patient_sell) =
        if is_securable_market && clean_prices.len() >= 3 {
            // Competitive floor = cheapest 25% of purchasable Instant Buyout supply
            let floor_anchor = clean_prices[0].max(percentile(&clean_prices, 0.15));
            let quick = floor_anchor * 0.90;
            let fair = p25;
            let patient = median;
            (quick, fair, patient)
        } else {
            (percentile(&clean_prices, 0.20), median, p75)
        };

    // Unsold Instant-Buyout Ceiling Cap ("Stagnant Supply Rule"):
    // If an Instant Buyout listing has already sat unsold for >= 18h, higher dump-tab
    // listings are not selling and must not push our recommended price above it.
    let mut capped_by_stagnant_supply = false;
    if is_securable_market {
        if let Some(ceiling) = stagnant_instant_ceiling {
            if recommended > ceiling {
                recommended = ceiling;
                quick_sell = (ceiling * 0.85).min(quick_sell);
                let next_above = clean_prices
                    .iter()
                    .copied()
                    .find(|&p| p > ceiling)
                    .unwrap_or(ceiling);
                patient_sell = patient_sell.min(next_above.min(median));
                capped_by_stagnant_supply = true;
            }
        }
    }

    quick_sell = quick_sell.min(recommended);
    patient_sell = patient_sell.max(recommended);

    let spread_ratio = if recommended > 0.0 {
        (p75 - p25) / recommended
    } else {
        1.0
    };

    let high_match_count = clean_sims.iter().filter(|&&s| s >= 65.0).count();
    let avg_similarity_pct = if clean_sims.is_empty() {
        None
    } else {
        Some((clean_sims.iter().sum::<f64>() / clean_sims.len() as f64).round())
    };

    let unique_sellers = clean_prices.len();
    let (mut confidence, mut confidence_reason) = if capped_by_stagnant_supply {
        let ceiling = stagnant_instant_ceiling.unwrap_or(recommended);
        if median > ceiling * 2.5 {
            (
                ValuationConfidence::Low,
                "Capped at unsold Instant Buyout supply (>18h old). Higher listings (e.g. Chaos/Divine dump tabs) are stagnant and not selling."
                    .to_string(),
            )
        } else {
            (
                ValuationConfidence::Medium,
                "Capped by comparable Instant Buyout supply sitting unsold for >18h.".to_string(),
            )
        }
    } else if unique_sellers >= 6 && total >= 10 && spread_ratio <= 0.85 {
        (
            ValuationConfidence::High,
            format!(
                "Competitive floor anchored across {} unique Instant Buyout sellers ({} total).",
                unique_sellers, total
            ),
        )
    } else if unique_sellers >= 3 && spread_ratio <= 2.0 {
        (
            ValuationConfidence::Medium,
            format!(
                "Anchored to the cheapest quartile (P25) of {} unique sellers so overpriced listings at #9–#10 don't inflate your price.",
                unique_sellers
            ),
        )
    } else {
        (
            ValuationConfidence::Low,
            if unique_sellers < 3 {
                "Few unique sellers matched — consider broadening filters for tighter comps."
                    .to_string()
            } else {
                "Wide spread — price near Quick Sell / Fair Market to actually move the item."
                    .to_string()
            },
        )
    };

    if let Some(avg_sim) = avg_similarity_pct {
        if avg_sim < 55.0 && confidence == ValuationConfidence::High {
            confidence = ValuationConfidence::Medium;
            confidence_reason = format!(
                "Comps average {:.0}% local mod similarity — check Open Trade for exact 5–6 mod matches.",
                avg_sim
            );
        }
    }

    let quick_sell_label = rates.format_exalted(quick_sell);
    let recommended_label = rates.format_exalted(recommended);
    let patient_sell_label = rates.format_exalted(patient_sell);
    let fair_range_label = if capped_by_stagnant_supply {
        format!(
            "{} – {}",
            rates.format_exalted(quick_sell),
            rates.format_exalted(patient_sell)
        )
    } else {
        format!(
            "{} – {}",
            rates.format_exalted(p25),
            rates.format_exalted(p75)
        )
    };

    Some(PriceEstimate {
        quick_sell_exalted: (quick_sell * 100.0).round() / 100.0,
        recommended_exalted: (recommended * 100.0).round() / 100.0,
        patient_sell_exalted: (patient_sell * 100.0).round() / 100.0,
        p25_exalted: (p25 * 100.0).round() / 100.0,
        median_exalted: (median * 100.0).round() / 100.0,
        p75_exalted: (p75 * 100.0).round() / 100.0,
        quick_sell_label,
        recommended_label,
        patient_sell_label,
        fair_range_label,
        confidence,
        confidence_reason,
        sample_size: clean_prices.len(),
        unique_sellers,
        outliers_filtered,
        divine_rate_used: rates.divine_to_exalted,
        high_match_count,
        avg_similarity_pct,
        price_fix_suspects_count,
        duplicate_seller_skipped_count,
        fresh_snipes_count,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mock_listing_with_seller(
        id: &str,
        seller: &str,
        amount: f64,
        currency: &str,
        instant: bool,
        hours_ago: i64,
    ) -> TradeListing {
        let indexed = (chrono::Utc::now() - chrono::Duration::hours(hours_ago)).to_rfc3339();
        TradeListing {
            id: id.to_string(),
            icon: None,
            price_amount: amount,
            price_currency: currency.to_string(),
            seller_account: seller.to_string(),
            indexed_at: indexed,
            item_name: "Test".to_string(),
            base_type: "Test Base".to_string(),
            item_level: Some(80),
            quality: None,
            sockets_count: 0,
            socketed_runes: vec![],
            corrupted: false,
            is_instant_buyout: instant,
            total_dps: None,
            physical_dps: None,
            elemental_dps: None,
            armour: None,
            evasion: None,
            energy_shield: None,
            spirit: None,
            properties: vec![],
            implicit_mods: vec![],
            enchant_mods: vec![],
            rune_mods: vec![],
            fractured_mods: vec![],
            explicit_mods: vec![],
            crafted_mods: vec![],
            desecrated_mods: vec![],
            exalted_equiv: None,
            outlier_tag: None,
            similarity_score: None,
            matched_traits: vec![],
        }
    }

    #[test]
    fn defeats_same_seller_cartel_and_respects_aged_instant_buyout() {
        let rates = CurrencyRates::default(); // 1 div = 100 ex
        let mut listings = vec![
            // Same whisper price-fixer spamming 3 fake 1-Exalt listings:
            mock_listing_with_seller("1", "Fixer#0001", 1.0, "exalted", false, 4),
            mock_listing_with_seller("2", "Fixer#0001", 1.0, "exalted", false, 4),
            mock_listing_with_seller("3", "Fixer#0001", 1.0, "exalted", false, 4),
            // Real market sellers:
            mock_listing_with_seller("4", "RealA#1", 90.0, "exalted", true, 3),
            mock_listing_with_seller("5", "RealB#2", 95.0, "exalted", true, 2),
            mock_listing_with_seller("6", "RealC#3", 1.0, "divine", true, 1), // 100 ex
            mock_listing_with_seller("7", "RealD#4", 1.1, "divine", true, 1), // 110 ex
            mock_listing_with_seller("8", "RealE#5", 1.2, "divine", true, 1), // 120 ex
            mock_listing_with_seller("9", "RealF#6", 1.2, "divine", true, 1), // 120 ex
        ];

        let est = estimate_market_price(&mut listings, 42, &rates).expect("should estimate");
        assert_eq!(listings[0].outlier_tag.as_deref(), Some("suspected_price_fix"));
        assert_eq!(listings[1].outlier_tag.as_deref(), Some("duplicate_seller"));
        assert_eq!(est.outliers_filtered, 1);
        assert_eq!(est.unique_sellers, 6);
        assert_eq!(est.confidence, ValuationConfidence::High);
        // Anchored to competitive floor (P25 of Instant Buyout supply = ~96-100 Ex), never inflated!
        assert!(est.recommended_exalted >= 90.0 && est.recommended_exalted <= 115.0);
        assert!(est.quick_sell_exalted <= est.recommended_exalted);
        assert!(est.patient_sell_exalted >= est.recommended_exalted);
    }

    #[test]
    fn does_not_falsely_flag_aged_instant_buyout_supply_as_price_fix() {
        let rates = CurrencyRates::default();
        let mut listings = vec![
            mock_listing_with_seller("1", "SellerA#1", 1.0, "exalted", true, 5),
            mock_listing_with_seller("2", "SellerB#2", 1.0, "exalted", true, 4),
            mock_listing_with_seller("3", "SellerC#3", 3.0, "exalted", true, 3),
            mock_listing_with_seller("4", "SellerD#4", 3.0, "exalted", true, 2),
            mock_listing_with_seller("5", "SellerE#5", 3.0, "exalted", true, 2),
        ];

        let est = estimate_market_price(&mut listings, 50, &rates).expect("should estimate");
        // Aged Instant Buyout items at 1 Exalt are real purchasable supply, never price-fixers!
        assert_eq!(listings[0].outlier_tag, None);
        assert_eq!(est.outliers_filtered, 0);
    }

    #[test]
    fn caps_recommended_price_when_instant_buyout_floor_sits_unsold_over_18h() {
        let rates = CurrencyRates::default();
        let mut listings = vec![
            mock_listing_with_seller("1", "S1#1", 1.0, "exalted", true, 28),
            mock_listing_with_seller("2", "S2#2", 10.0, "exalted", true, 96),
            mock_listing_with_seller("3", "S3#3", 31.0, "exalted", true, 72),
            mock_listing_with_seller("4", "S4#4", 31.0, "exalted", true, 72),
            mock_listing_with_seller("5", "S5#5", 31.0, "exalted", true, 72),
            mock_listing_with_seller("6", "S6#6", 31.0, "exalted", true, 72),
            mock_listing_with_seller("7", "S7#7", 31.0, "exalted", true, 72),
            mock_listing_with_seller("8", "S8#8", 31.0, "exalted", true, 72),
            mock_listing_with_seller("9", "S9#9", 31.0, "exalted", true, 72),
            mock_listing_with_seller("10", "S10#10", 31.0, "exalted", true, 72),
        ];

        let est = estimate_market_price(&mut listings, 20, &rates).expect("should estimate");
        assert_eq!(est.recommended_exalted, 1.0);
        assert_eq!(est.quick_sell_exalted, 0.85);
        assert_eq!(est.patient_sell_exalted, 10.0);
        assert_eq!(est.confidence, ValuationConfidence::Low);
    }

    #[test]
    fn excludes_low_similarity_cheap_listings_when_strong_comps_exist() {
        let rates = CurrencyRates::default();
        let mut l1 = mock_listing_with_seller("1", "CheapJunkA", 2.0, "exalted", true, 30);
        l1.similarity_score = Some(30.0);
        let mut l2 = mock_listing_with_seller("2", "CheapJunkB", 3.0, "exalted", true, 25);
        l2.similarity_score = Some(35.0);
        let mut l3 = mock_listing_with_seller("3", "GoodCompA", 80.0, "exalted", true, 3);
        l3.similarity_score = Some(85.0);
        let mut l4 = mock_listing_with_seller("4", "GoodCompB", 90.0, "exalted", true, 2);
        l4.similarity_score = Some(92.0);
        let mut l5 = mock_listing_with_seller("5", "GoodCompC", 100.0, "exalted", true, 1);
        l5.similarity_score = Some(95.0);

        let mut listings = vec![l1, l2, l3, l4, l5];
        let est = estimate_market_price(&mut listings, 25, &rates).expect("should estimate");

        assert_eq!(listings[0].outlier_tag.as_deref(), Some("low_similarity"));
        assert_eq!(listings[1].outlier_tag.as_deref(), Some("low_similarity"));
        assert_eq!(est.high_match_count, 3);
        assert!(
            est.recommended_exalted >= 75.0,
            "Low-similarity 2-Exalt junk must not drag down 5-mod Rare price, got {}",
            est.recommended_exalted
        );
    }

    #[test]
    fn stagnant_ceiling_ignores_low_similarity_and_keeps_fair_range_consistent() {
        let rates = CurrencyRates::default();
        // 48%-similarity 24h-old listing at 5 Ex must NOT cap a 90%-similarity ~100 Ex Rare.
        let mut l1 = mock_listing_with_seller("1", "MedJunk#1", 5.0, "exalted", true, 24);
        l1.similarity_score = Some(48.0);
        let mut l2 = mock_listing_with_seller("2", "HighA#2", 95.0, "exalted", true, 3);
        l2.similarity_score = Some(90.0);
        let mut l3 = mock_listing_with_seller("3", "HighB#3", 100.0, "exalted", true, 2);
        l3.similarity_score = Some(92.0);
        let mut l4 = mock_listing_with_seller("4", "HighC#4", 105.0, "exalted", true, 1);
        l4.similarity_score = Some(95.0);

        let mut listings = vec![l1, l2, l3, l4];
        let est = estimate_market_price(&mut listings, 20, &rates).expect("should estimate");
        assert!(
            est.recommended_exalted > 5.0,
            "48% similarity listing must not trigger stagnant cap to 5 Ex, got {}",
            est.recommended_exalted
        );
        assert!(
            !est.confidence_reason.contains("Capped"),
            "48% similarity listing must not trigger stagnant cap reason, got {}",
            est.confidence_reason
        );
        assert!(est.quick_sell_exalted <= est.recommended_exalted);
        assert!(est.patient_sell_exalted >= est.recommended_exalted);

        // When stagnant cap DOES trigger, fair_range_label must reflect quick_sell – patient_sell
        // instead of the uncapped IQR (31 Ex – 31 Ex).
        let mut capped_listings = vec![
            mock_listing_with_seller("1", "S1#1", 1.0, "exalted", true, 28),
            mock_listing_with_seller("2", "S2#2", 10.0, "exalted", true, 96),
            mock_listing_with_seller("3", "S3#3", 31.0, "exalted", true, 72),
            mock_listing_with_seller("4", "S4#4", 31.0, "exalted", true, 72),
            mock_listing_with_seller("5", "S5#5", 31.0, "exalted", true, 72),
        ];
        let capped_est =
            estimate_market_price(&mut capped_listings, 15, &rates).expect("should estimate");
        assert_eq!(capped_est.recommended_exalted, 1.0);
        assert_eq!(
            capped_est.fair_range_label,
            format!(
                "{} – {}",
                rates.format_exalted(capped_est.quick_sell_exalted),
                rates.format_exalted(capped_est.patient_sell_exalted)
            )
        );
    }
}
