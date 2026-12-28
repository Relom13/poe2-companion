use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::parser::{ModifierKind, ParsedItem};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradeStatCategory {
    pub id: String,
    pub label: String,
    pub entries: Vec<TradeStatEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradeStatEntry {
    pub id: String,
    pub text: String,
    #[serde(rename = "type")]
    pub stat_type: String,
}

#[derive(Debug, Clone, Default)]
pub struct StatDictionary {
    /// Key: lowercase normalized template (e.g. `+#% to lightning resistance`)
    by_type: HashMap<String, HashMap<String, TradeStatEntry>>,
    pub total_entries: usize,
}

impl StatDictionary {
    pub fn from_categories(categories: &[TradeStatCategory]) -> Self {
        let mut dict = Self::default();
        for cat in categories {
            let bucket = dict.by_type.entry(cat.id.to_ascii_lowercase()).or_default();
            for entry in &cat.entries {
                let key = canonical_template(&entry.text);
                bucket.entry(key).or_insert_with(|| entry.clone());
                dict.total_entries += 1;
            }
        }
        dict
    }

    pub fn lookup(&self, kind: &ModifierKind, normalized_text: &str) -> Option<&TradeStatEntry> {
        self.lookup_for_item(kind, normalized_text, "")
    }

    pub fn lookup_for_item(
        &self,
        kind: &ModifierKind,
        normalized_text: &str,
        item_class: &str,
    ) -> Option<&TradeStatEntry> {
        let key = canonical_template(normalized_text);
        let preferred_buckets: &[&str] = match kind {
            ModifierKind::Implicit => &["implicit", "explicit"],
            ModifierKind::Enchant => &["enchant", "implicit", "explicit"],
            ModifierKind::Rune => &["rune", "enchant", "explicit"],
            ModifierKind::Fractured => &["fractured", "explicit"],
            ModifierKind::Desecrated => &["desecrated", "explicit"],
            ModifierKind::Crafted => &["crafted", "explicit"],
            _ => &["explicit", "fractured", "desecrated", "implicit"],
        };

        let local_key = if key.ends_with(" (local)") {
            key.clone()
        } else {
            format!("{key} (local)")
        };
        let prefer_local = is_local_equipment_class(item_class) && is_local_eligible_stat(&key);
        let candidate_keys: [String; 2] = if prefer_local {
            [local_key, key]
        } else {
            [key, local_key]
        };

        for bucket_name in preferred_buckets {
            if let Some(bucket) = self.by_type.get(*bucket_name) {
                for cand in &candidate_keys {
                    if let Some(found) = bucket.get(cand) {
                        return Some(found);
                    }
                    // Try fallback without leading `+`
                    let no_plus = cand.replace("+#", "#");
                    if let Some(found) = bucket.get(&no_plus) {
                        return Some(found);
                    }
                    // Try fallback with leading `+`
                    let with_plus = format!("+{cand}");
                    if let Some(found) = bucket.get(&with_plus) {
                        return Some(found);
                    }
                }
            }
        }
        None
    }

    pub fn lookup_pseudo(&self, needle_substr: &str) -> Option<&TradeStatEntry> {
        let needle = needle_substr.to_ascii_lowercase();
        let bucket = self.by_type.get("pseudo")?;
        // Prefer exact substring match on canonical template
        bucket
            .iter()
            .find(|(k, _)| k.contains(&needle))
            .map(|(_, entry)| entry)
    }

    pub fn enrich_item(&self, item: &mut ParsedItem) {
        if self.total_entries == 0 {
            return;
        }
        for m in &mut item.modifiers {
            if let Some(entry) = self.lookup_for_item(&m.kind, &m.normalized_text, &item.item_class)
            {
                m.trade_stat_id = Some(entry.id.clone());
                m.trade_stat_text = Some(entry.text.clone());
            }
        }
    }
}

fn is_local_equipment_class(item_class: &str) -> bool {
    let lower = item_class.to_ascii_lowercase();
    const LOCAL_CLASSES: &[&str] = &[
        "bow",
        "crossbow",
        "quartersta",
        "warsta",
        "wand",
        "staff",
        "staves",
        "sceptre",
        "mace",
        "sword",
        "axe",
        "spear",
        "flail",
        "claw",
        "dagger",
        "helmet",
        "body armour",
        "glove",
        "boot",
        "shield",
        "buckler",
        "foci",
        "focus",
    ];
    LOCAL_CLASSES.iter().any(|c| lower.contains(c))
}

fn is_local_eligible_stat(key: &str) -> bool {
    let no_plus = key.to_ascii_lowercase().replace("+#", "#");
    let is_flat_local_dmg = no_plus.starts_with("adds # to # ")
        && no_plus.ends_with(" damage")
        && !no_plus.contains("to attacks")
        && !no_plus.contains("to spells");
    if is_flat_local_dmg {
        return true;
    }
    matches!(
        no_plus.as_str(),
        "#% increased physical damage"
            | "#% increased attack speed"
            | "#% to critical hit chance"
            | "#% increased armour"
            | "#% increased evasion"
            | "#% increased energy shield"
            | "# to armour"
            | "# to evasion rating"
            | "# to maximum energy shield"
            | "# to accuracy rating"
    )
}

fn canonical_template(input: &str) -> String {
    let mut s = input
        .trim()
        .replace('\n', " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_ascii_lowercase();
    for suffix in [" — unscalable value", " - unscalable value", " – unscalable value"] {
        if let Some(stripped) = s.strip_suffix(suffix) {
            s = stripped.trim_end().to_string();
        }
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_normalized_mod_to_trade_stat_id() {
        let cats = vec![TradeStatCategory {
            id: "explicit".to_string(),
            label: "Explicit".to_string(),
            entries: vec![
                TradeStatEntry {
                    id: "explicit.stat_3299347043".to_string(),
                    text: "+# to maximum Life".to_string(),
                    stat_type: "explicit".to_string(),
                },
                TradeStatEntry {
                    id: "explicit.stat_1671376347".to_string(),
                    text: "+#% to Lightning Resistance".to_string(),
                    stat_type: "explicit".to_string(),
                },
            ],
        }];

        let dict = StatDictionary::from_categories(&cats);
        let found = dict
            .lookup(&ModifierKind::Suffix, "+#% to Lightning Resistance")
            .expect("should match resistance");
        assert_eq!(found.id, "explicit.stat_1671376347");
    }

    #[test]
    fn resolves_local_vs_global_stat_by_item_class() {
        let cats = vec![TradeStatCategory {
            id: "explicit".to_string(),
            label: "Explicit".to_string(),
            entries: vec![
                TradeStatEntry {
                    id: "explicit.stat_global_ias".to_string(),
                    text: "#% increased Attack Speed".to_string(),
                    stat_type: "explicit".to_string(),
                },
                TradeStatEntry {
                    id: "explicit.stat_local_ias".to_string(),
                    text: "#% increased Attack Speed (Local)".to_string(),
                    stat_type: "explicit".to_string(),
                },
            ],
        }];

        let dict = StatDictionary::from_categories(&cats);
        let bow = dict
            .lookup_for_item(&ModifierKind::Suffix, "#% increased Attack Speed", "Bows")
            .expect("bow should resolve local attack speed");
        assert_eq!(bow.id, "explicit.stat_local_ias");

        let ring = dict
            .lookup_for_item(&ModifierKind::Suffix, "#% increased Attack Speed", "Rings")
            .expect("ring should resolve global attack speed");
        assert_eq!(ring.id, "explicit.stat_global_ias");
    }
}
