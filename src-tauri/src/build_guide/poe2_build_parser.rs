use serde::Deserialize;

use super::models::{
    BuildItemSet, BuildItemSlot, BuildSummary, GemEntry, PassiveStep, Pob2Build, SkillGroup,
    SkillSet, TreeSpec,
};

#[derive(Debug, Deserialize)]
struct Poe2BuildFile {
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    link: Option<String>,
    #[serde(default)]
    description: Option<String>,
    #[serde(default)]
    ascendancy: Option<String>,
    #[serde(default)]
    passives: Vec<Poe2BuildPassive>,
    #[serde(default)]
    skills: Vec<Poe2BuildSkill>,
    #[serde(default)]
    inventory_slots: Vec<Poe2BuildInventorySlot>,
}

#[derive(Debug, Deserialize)]
struct Poe2BuildPassive {
    id: String,
    #[serde(default)]
    additional_text: Option<String>,
}

#[derive(Debug, Deserialize)]
struct Poe2BuildSkill {
    id: String,
    #[serde(default)]
    support_skills: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct Poe2BuildInventorySlot {
    inventory_id: String,
    #[serde(default)]
    slot_x: Option<u32>,
    #[serde(default)]
    unique_name: Option<String>,
    #[serde(default)]
    additional_text: Option<String>,
}

/// Parses a PoE 2 `.build` JSON file (official PoE 2 In-Game Build Guide / PoE-Vault format)
/// into our unified `Pob2Build` representation.
pub fn parse_poe2_build_json(raw_json: &str) -> Result<Pob2Build, String> {
    let file: Poe2BuildFile = serde_json::from_str(raw_json)
        .map_err(|e| format!("Invalid PoE 2 .build JSON format: {e}"))?;

    if file.passives.is_empty() && file.skills.is_empty() && file.inventory_slots.is_empty() {
        return Err("JSON file does not contain PoE 2 build passives, skills, or gear.".to_string());
    }

    let (class_name, ascend_class_name) = map_ascendancy_code(file.ascendancy.as_deref());

    let summary = BuildSummary {
        class_name,
        ascend_class_name,
        level: 0,
        main_socket_group: if file.skills.is_empty() { None } else { Some(1) },
        ..BuildSummary::default()
    };

    // Skills
    let groups: Vec<SkillGroup> = file
        .skills
        .iter()
        .enumerate()
        .map(|(idx, sk)| {
            let main_name = prettify_gem_metadata_id(&sk.id);
            let mut gems = Vec::with_capacity(1 + sk.support_skills.len());
            gems.push(GemEntry {
                name: main_name.clone(),
                gem_id: sk.id.clone(),
                level: 20,
                quality: 0,
                enabled: true,
                is_support: false,
            });
            for sup in &sk.support_skills {
                let sup_is_support = sup.to_ascii_lowercase().contains("support");
                gems.push(GemEntry {
                    name: prettify_gem_metadata_id(sup),
                    gem_id: sup.clone(),
                    level: 20,
                    quality: 0,
                    enabled: true,
                    is_support: sup_is_support,
                });
            }
            SkillGroup {
                index: idx + 1,
                label: main_name,
                slot: None,
                enabled: true,
                main_active_skill: Some(1),
                gems,
            }
        })
        .collect();

    let skill_sets = if groups.is_empty() {
        Vec::new()
    } else {
        vec![SkillSet {
            id: "1".to_string(),
            title: file
                .name
                .clone()
                .unwrap_or_else(|| "Build Skills".to_string()),
            groups,
        }]
    };

    // Passives (ordered step-by-step!)
    let passive_steps = build_passive_steps(&file.passives);
    let tree_specs = if passive_steps.is_empty() && file.link.is_none() {
        Vec::new()
    } else {
        vec![TreeSpec {
            index: 0,
            title: format!(
                "{} ({} steps)",
                file.name.as_deref().unwrap_or("Passive Tree"),
                passive_steps.len()
            ),
            tree_version: "PoE2 .build".to_string(),
            class_id: None,
            ascend_class_id: None,
            node_ids: Vec::new(),
            node_count: passive_steps.len(),
            added_since_previous: 0,
            removed_since_previous: 0,
            mastery_count: 0,
            socket_count: 0,
            url: file.link.clone(),
            passive_steps,
        }]
    };

    // Gear / Inventory slots
    let slots: Vec<BuildItemSlot> = file
        .inventory_slots
        .iter()
        .enumerate()
        .map(|(idx, slot)| parse_inventory_slot(idx, slot))
        .collect();

    let item_sets = if slots.is_empty() {
        Vec::new()
    } else {
        vec![BuildItemSet {
            id: "1".to_string(),
            title: "Build Gear".to_string(),
            slots,
        }]
    };

    let mut notes_parts = Vec::new();
    if let Some(desc) = file
        .description
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        notes_parts.push(desc.to_string());
    }
    if let Some(link) = file.link.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        notes_parts.push(format!("Planner Link:\n{link}"));
    }

    Ok(Pob2Build {
        summary,
        skill_sets,
        active_skill_set_id: Some("1".to_string()),
        tree_specs,
        active_tree_spec: 0,
        item_sets,
        active_item_set_id: Some("1".to_string()),
        notes: notes_parts.join("\n\n"),
        source_format: "poe2-build".to_string(),
        source_name: file.name.filter(|s| !s.trim().is_empty()),
    })
}

fn map_ascendancy_code(code: Option<&str>) -> (String, String) {
    let raw = code.unwrap_or("").trim();
    match raw {
        "Witch1" => ("Witch".into(), "Infernalist".into()),
        "Witch2" => ("Witch".into(), "Blood Mage".into()),
        "Witch3" => ("Witch".into(), "Lich".into()),
        "Sorceress1" => ("Sorceress".into(), "Stormweaver".into()),
        "Sorceress2" => ("Sorceress".into(), "Chronomancer".into()),
        "Ranger1" => ("Ranger".into(), "Deadeye".into()),
        "Ranger2" => ("Ranger".into(), "Pathfinder".into()),
        "Warrior1" => ("Warrior".into(), "Titan".into()),
        "Warrior2" => ("Warrior".into(), "Warbringer".into()),
        "Warrior3" => ("Warrior".into(), "Smith of Kitava".into()),
        "Mercenary1" => ("Mercenary".into(), "Witchhunter".into()),
        "Mercenary2" => ("Mercenary".into(), "Gemling Legionnaire".into()),
        "Mercenary3" => ("Mercenary".into(), "Tactician".into()),
        "Monk1" => ("Monk".into(), "Invoker".into()),
        "Monk2" => ("Monk".into(), "Acolyte of Chayula".into()),
        "Huntress1" => ("Huntress".into(), "Amazon".into()),
        "Huntress2" => ("Huntress".into(), "Ritualist".into()),
        "" => ("Unknown Class".into(), String::new()),
        other => (other.to_string(), String::new()),
    }
}

/// Converts PoE 2 metadata paths like `Metadata/Items/Gems/SupportGemBrutalityTwo`
/// into readable names like `Brutality II`.
pub fn prettify_gem_metadata_id(id: &str) -> String {
    let leaf = id.rsplit('/').next().unwrap_or(id).trim();
    let stripped = leaf
        .strip_prefix("SkillGem")
        .or_else(|| leaf.strip_prefix("SupportGem"))
        .unwrap_or(leaf);

    // Split PascalCase into words
    let mut words: Vec<String> = Vec::new();
    let mut current = String::new();
    for ch in stripped.chars() {
        if ch.is_uppercase() && !current.is_empty() {
            words.push(std::mem::take(&mut current));
        }
        current.push(ch);
    }
    if !current.is_empty() {
        words.push(current);
    }

    // Drop trailing "Weapon Skill" noise into "(Weapon)" and convert tier suffixes Two/Three -> II/III
    if words.len() >= 2
        && words[words.len() - 2] == "Weapon"
        && words[words.len() - 1] == "Skill"
    {
        words.truncate(words.len() - 2);
        words.push("(Weapon)".to_string());
    } else if let Some(last) = words.last_mut() {
        match last.as_str() {
            "Two" => *last = "II".to_string(),
            "Three" => *last = "III".to_string(),
            "Four" => *last = "IV".to_string(),
            _ => {}
        }
    }

    if words.is_empty() {
        leaf.to_string()
    } else {
        words.join(" ")
    }
}

/// Strips PoE 2 rich-text markup like `<m>{<b>{Step #1}\n<rgb(228,47,15)>{Strength} recommended}`
/// into clean plain text while preserving line breaks.
pub fn strip_poe2_markup(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let chars: Vec<char> = input.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '<' {
            if let Some(close) = chars[i + 1..].iter().position(|&c| c == '>') {
                i = i + 1 + close + 1;
                if i < chars.len() && chars[i] == '{' {
                    i += 1;
                }
                continue;
            }
        }
        if chars[i] == '{' || chars[i] == '}' {
            i += 1;
            continue;
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

fn build_passive_steps(passives: &[Poe2BuildPassive]) -> Vec<PassiveStep> {
    // Notice in PoE-Vault .build files, each node's `additional_text` mentions
    // `Next node: <Name>` for the NEXT entry, plus optional attribute recommendation
    // like `Strength recommended` for the current node.
    let mut next_node_hints: Vec<Option<String>> = vec![None; passives.len()];
    let mut notes: Vec<Option<String>> = vec![None; passives.len()];

    for (idx, p) in passives.iter().enumerate() {
        let Some(ref raw) = p.additional_text else {
            continue;
        };
        let cleaned = strip_poe2_markup(raw);
        let mut extra_lines = Vec::new();
        for line in cleaned.lines().map(str::trim).filter(|l| !l.is_empty()) {
            if line.starts_with("Step #") || line == "---" {
                continue;
            }
            if let Some(next_name) = line.strip_prefix("Next node:") {
                let name = next_name.trim().to_string();
                if !name.is_empty() && idx + 1 < passives.len() {
                    next_node_hints[idx + 1] = Some(name);
                }
            } else {
                extra_lines.push(line.to_string());
            }
        }
        if !extra_lines.is_empty() {
            notes[idx] = Some(extra_lines.join(" · "));
        }
    }

    passives
        .iter()
        .enumerate()
        .map(|(idx, p)| {
            let label = next_node_hints[idx]
                .clone()
                .unwrap_or_else(|| prettify_passive_id(&p.id));
            PassiveStep {
                step: idx + 1,
                node_id: p.id.clone(),
                label,
                note: notes[idx].clone(),
            }
        })
        .collect()
}

fn prettify_passive_id(id: &str) -> String {
    let cleaned = id.trim_end_matches('_');
    if cleaned.starts_with("Ascendancy") {
        return format!("Ascendancy ({cleaned})");
    }
    cleaned.replace('_', " ")
}

fn prettify_slot_name(inventory_id: &str, slot_x: Option<u32>) -> String {
    let base = match inventory_id {
        "Helm1" => "Helmet",
        "Amulet1" => "Amulet",
        "Ring1" => "Ring 1",
        "Ring2" => "Ring 2",
        "BodyArmour1" => "Body Armour",
        "Gloves1" => "Gloves",
        "Boots1" => "Boots",
        "Belt1" => "Belt",
        "Weapon1" => "Weapon 1",
        "Offhand1" => "Offhand 1",
        "Weapon2" => "Weapon 2",
        "Offhand2" => "Offhand 2",
        "Flask1" => "Flask",
        "Charm1" => "Charm",
        other => other,
    };
    match slot_x {
        Some(x) => format!("{base} {}", x + 1),
        None => base.to_string(),
    }
}

fn parse_inventory_slot(idx: usize, slot: &Poe2BuildInventorySlot) -> BuildItemSlot {
    let slot_label = prettify_slot_name(&slot.inventory_id, slot.slot_x);

    if let Some(ref unique_name) = slot.unique_name {
        return BuildItemSlot {
            slot: slot_label,
            item_id: format!("slot-{idx}"),
            name: unique_name.clone(),
            base_type: "Unique Item".to_string(),
            rarity: "Unique".to_string(),
            key_mods: Vec::new(),
            raw_text: unique_name.clone(),
        };
    }

    let cleaned = slot
        .additional_text
        .as_deref()
        .map(strip_poe2_markup)
        .unwrap_or_default();
    let lines: Vec<String> = cleaned
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(ToString::to_string)
        .collect();

    let (name, base_type) = if let Some(first) = lines.first() {
        if let Some((n, b)) = first.split_once(',') {
            (n.trim().to_string(), b.trim().to_string())
        } else {
            (first.clone(), first.clone())
        }
    } else {
        ("Target Item".to_string(), String::new())
    };

    let rarity = if slot.inventory_id.starts_with("Flask") || slot.inventory_id.starts_with("Charm")
    {
        "Magic".to_string()
    } else {
        "Rare".to_string()
    };

    let key_mods: Vec<String> = lines.into_iter().skip(1).take(10).collect();

    BuildItemSlot {
        slot: slot_label,
        item_id: format!("slot-{idx}"),
        name,
        base_type,
        rarity,
        key_mods,
        raw_text: cleaned.trim().to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE_BUILD_JSON: &str = r#"{
      "name": "Infernalist - Medium Budget",
      "link": "https://www.poe-vault.com/poe2/tools/build-planner?hash=abc",
      "description": "Other gear:\nWeapon Set 1 Weapon 2: Prism Guardian",
      "ascendancy": "Witch1",
      "passives": [
        {
          "id": "AscendancyWitch1Small7",
          "additional_text": "<m>{<b>{Step #1}\n<r>{---}\n<i>{Next node: <b>{Vassal of K'Tash}}}"
        },
        {
          "id": "AscendancyWitch1Notable7",
          "additional_text": "<m>{<b>{Step #2}\n<b>{<rgb(228,47,15)>{Strength} recommended}\n<r>{---}\n<i>{Next node: <b>{Life}}}"
        }
      ],
      "skills": [
        {
          "id": "Metadata/Items/Gems/SkillGemSummonSpectre",
          "support_skills": [
            "Metadata/Items/Gems/SupportGemRageThree",
            "Metadata/Items/Gems/SupportGemBrutalityTwo"
          ]
        }
      ],
      "inventory_slots": [
        {
          "inventory_id": "Helm1",
          "additional_text": "<m>{<b>{Dire Crown, Twilight Tiara}\n+20 to Intelligence\n+2 to Level of all Minion Skills}"
        },
        {
          "inventory_id": "Boots1",
          "unique_name": "Bones of Ullr"
        }
      ]
    }"#;

    #[test]
    fn parses_poe2_build_json_file() {
        let build = parse_poe2_build_json(SAMPLE_BUILD_JSON).expect("should parse .build JSON");
        assert_eq!(build.source_format, "poe2-build");
        assert_eq!(
            build.source_name.as_deref(),
            Some("Infernalist - Medium Budget")
        );
        assert_eq!(build.summary.class_name, "Witch");
        assert_eq!(build.summary.ascend_class_name, "Infernalist");

        assert_eq!(build.skill_sets.len(), 1);
        let grp = &build.skill_sets[0].groups[0];
        assert_eq!(grp.label, "Summon Spectre");
        assert_eq!(grp.gems[1].name, "Rage III");
        assert_eq!(grp.gems[2].name, "Brutality II");

        assert_eq!(build.tree_specs.len(), 1);
        assert_eq!(build.tree_specs[0].passive_steps.len(), 2);
        assert_eq!(build.tree_specs[0].passive_steps[1].label, "Vassal of K'Tash");
        assert_eq!(
            build.tree_specs[0].passive_steps[1].note.as_deref(),
            Some("Strength recommended")
        );

        assert_eq!(build.item_sets[0].slots.len(), 2);
        assert_eq!(build.item_sets[0].slots[0].name, "Dire Crown");
        assert_eq!(build.item_sets[0].slots[0].base_type, "Twilight Tiara");
        assert_eq!(build.item_sets[0].slots[1].name, "Bones of Ullr");
        assert_eq!(build.item_sets[0].slots[1].rarity, "Unique");
    }
}
