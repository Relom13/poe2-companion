use std::collections::{HashMap, HashSet};
use std::io::Read;

use base64::engine::general_purpose::{STANDARD, URL_SAFE, URL_SAFE_NO_PAD};
use base64::Engine;
use flate2::read::{DeflateDecoder, ZlibDecoder};
use quick_xml::events::Event;
use quick_xml::Reader;

use super::models::{
    BuildItemSet, BuildItemSlot, BuildStatEntry, BuildSummary, GemEntry, Pob2Build, SkillGroup,
    SkillSet, TreeSpec,
};

/// Decodes a Path of Building 2 export code (URL-safe Base64 -> Zlib -> XML),
/// raw PoB2 XML, or a PoE 2 `.build` JSON file into a structured `Pob2Build`, 100% offline.
pub fn decode_pob2_code(input: &str) -> Result<Pob2Build, String> {
    let trimmed = input.trim().trim_start_matches('\u{feff}');
    if trimmed.is_empty() {
        return Err("Build code is empty.".to_string());
    }

    if trimmed.starts_with('{') {
        return super::poe2_build_parser::parse_poe2_build_json(trimmed);
    }

    let xml = if trimmed.starts_with("<?xml") || trimmed.starts_with("<PathOfBuilding") {
        trimmed.to_string()
    } else {
        decode_compressed_code(trimmed)?
    };

    parse_pob2_xml(&xml)
}

const MAX_POB_BASE64_BYTES: usize = 2 * 1024 * 1024;
const MAX_POB_XML_BYTES: u64 = 16 * 1024 * 1024;

pub fn decode_compressed_code(code: &str) -> Result<String, String> {
    if code.len() > MAX_POB_BASE64_BYTES {
        return Err("Build code exceeds maximum allowed size (2 MB).".to_string());
    }
    // Strip all whitespace/newlines users may accidentally copy from web pages.
    let compact: String = code.chars().filter(|c| !c.is_whitespace()).collect();
    if compact.is_empty() {
        return Err("Build code is empty.".to_string());
    }
    if compact.len() > MAX_POB_BASE64_BYTES {
        return Err("Build code exceeds maximum allowed size (2 MB).".to_string());
    }

    // PoB2 uses URL-safe Base64 ('-' and '_'), with or without '=' padding.
    let normalized = compact.replace('+', "-").replace('/', "_");
    let without_pad = normalized.trim_end_matches('=');

    let compressed = URL_SAFE_NO_PAD
        .decode(without_pad)
        .or_else(|_| URL_SAFE.decode(&normalized))
        .or_else(|_| STANDARD.decode(&compact))
        .map_err(|e| format!("Invalid PoB2 Base64 string: {e}"))?;

    // Standard PoB2 uses Zlib compression; fall back to raw deflate if needed.
    // Cap decompressed output at 16 MB to prevent zip-bomb memory exhaustion.
    let mut xml = String::new();
    let mut zlib = ZlibDecoder::new(compressed.as_slice()).take(MAX_POB_XML_BYTES);
    if zlib.read_to_string(&mut xml).is_err() || xml.trim().is_empty() {
        xml.clear();
        let mut deflate = DeflateDecoder::new(compressed.as_slice()).take(MAX_POB_XML_BYTES);
        deflate
            .read_to_string(&mut xml)
            .map_err(|e| format!("Failed to decompress PoB2 Zlib payload: {e}"))?;
    }

    if !xml.contains("<PathOfBuilding") {
        return Err("Decoded payload does not look like a Path of Building XML document.".into());
    }
    Ok(xml)
}

fn resolve_xml_general_ref(name: &str) -> String {
    match name {
        "amp" => "&".to_string(),
        "lt" => "<".to_string(),
        "gt" => ">".to_string(),
        "quot" => "\"".to_string(),
        "apos" => "'".to_string(),
        _ if name.starts_with("#x") || name.starts_with("#X") => u32::from_str_radix(&name[2..], 16)
            .ok()
            .and_then(char::from_u32)
            .map(|c| c.to_string())
            .unwrap_or_else(|| format!("&{name};")),
        _ if name.starts_with('#') => name[1..]
            .parse::<u32>()
            .ok()
            .and_then(char::from_u32)
            .map(|c| c.to_string())
            .unwrap_or_else(|| format!("&{name};")),
        _ => format!("&{name};"),
    }
}

fn unescape_xml_entities(s: &str) -> String {
    if !s.contains('&') {
        return s.to_string();
    }
    s.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&#10;", "\n")
        .replace("&#13;", "\r")
        .replace("&#xA;", "\n")
        .replace("&#xD;", "\r")
}

fn extract_attrs(e: &quick_xml::events::BytesStart<'_>) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for attr in e.attributes().flatten() {
        let key = attr.key.as_ref().to_string();
        let raw_val = attr.value.as_ref();
        map.insert(key, unescape_xml_entities(raw_val));
    }
    map
}

fn parse_bool_attr(attrs: &HashMap<String, String>, key: &str, default: bool) -> bool {
    match attrs.get(key).map(|s| s.trim().to_ascii_lowercase()) {
        Some(ref v) if v == "true" || v == "1" => true,
        Some(ref v) if v == "false" || v == "0" => false,
        _ => default,
    }
}

fn is_support_gem(name: &str, gem_id: &str, skill_id: &str) -> bool {
    let n = name.to_ascii_lowercase();
    let g = gem_id.to_ascii_lowercase();
    let s = skill_id.to_ascii_lowercase();
    g.contains("support")
        || s.contains("support")
        || n.ends_with(" support")
        || n.starts_with("support ")
}

#[derive(Debug, Clone)]
struct RawItemDef {
    name: String,
    base_type: String,
    rarity: String,
    key_mods: Vec<String>,
    raw_text: String,
}

fn parse_raw_pob_item(raw: &str) -> RawItemDef {
    let lines: Vec<String> = raw
        .lines()
        .map(|l| l.trim().to_string())
        .filter(|l| !l.is_empty())
        .collect();

    let mut rarity = "Rare".to_string();
    let mut header_lines: Vec<String> = Vec::new();
    let mut key_mods: Vec<String> = Vec::new();
    let mut past_header = false;

    for line in &lines {
        if let Some(rest) = line.strip_prefix("Rarity:") {
            rarity = rest.trim().to_string();
            continue;
        }
        if line.starts_with("Unique ID:")
            || line.starts_with("Item Level:")
            || line.starts_with("Quality:")
            || line.starts_with("Sockets:")
            || line.starts_with("LevelReq:")
            || line.starts_with("Implicits:")
            || line.starts_with("Variant:")
            || line.starts_with("Selected Variant:")
            || line.starts_with("Armour:")
            || line.starts_with("Evasion:")
            || line.starts_with("Energy Shield:")
            || line.starts_with("ArmourBasePercentile:")
            || line.starts_with("EvasionBasePercentile:")
            || line.starts_with("EnergyShieldBasePercentile:")
            || line.starts_with("Rune:")
            || line.starts_with("Radius:")
            || line.starts_with("Limited to:")
        {
            past_header = true;
            continue;
        }
        if !past_header && header_lines.len() < 2 {
            header_lines.push(line.clone());
        } else {
            past_header = true;
            // Strip PoB {tags:...} / {range:...} metadata prefixes for readability
            let cleaned = strip_pob_mod_braces(line);
            if !cleaned.is_empty() && key_mods.len() < 8 {
                key_mods.push(cleaned);
            }
        }
    }

    let (name, base_type) = match header_lines.len() {
        0 => ("Unknown Item".to_string(), String::new()),
        1 => (header_lines[0].clone(), header_lines[0].clone()),
        _ => (header_lines[0].clone(), header_lines[1].clone()),
    };

    RawItemDef {
        name,
        base_type,
        rarity,
        key_mods,
        raw_text: raw.trim().to_string(),
    }
}

fn strip_pob_mod_braces(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut depth = 0usize;
    for ch in line.chars() {
        match ch {
            '{' => depth += 1,
            '}' => depth = depth.saturating_sub(1),
            _ if depth == 0 => out.push(ch),
            _ => {}
        }
    }
    out.trim().to_string()
}

pub fn parse_pob2_xml(xml: &str) -> Result<Pob2Build, String> {
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(false);

    let mut summary = BuildSummary::default();
    let mut skill_sets: Vec<SkillSet> = Vec::new();
    let mut active_skill_set_id: Option<String> = None;
    let mut current_skill_set: Option<SkillSet> = None;
    let mut loose_skill_groups: Vec<SkillGroup> = Vec::new();
    let mut current_skill_group: Option<SkillGroup> = None;

    let mut tree_specs: Vec<TreeSpec> = Vec::new();
    let mut active_tree_spec: usize = 0;
    let mut current_spec: Option<TreeSpec> = None;
    let mut in_spec_url = false;
    let mut spec_url_buf = String::new();

    let mut raw_items_by_id: HashMap<String, RawItemDef> = HashMap::new();
    let mut current_item_id: Option<String> = None;
    let mut current_item_buf = String::new();

    struct PendingItemSet {
        id: String,
        title: String,
        slots: Vec<(String, String)>,
    }
    let mut pending_item_sets: Vec<PendingItemSet> = Vec::new();
    let mut active_item_set_id: Option<String> = None;
    let mut current_item_set: Option<PendingItemSet> = None;
    let mut loose_slots: Vec<(String, String)> = Vec::new();

    let mut in_notes = false;
    let mut notes = String::new();

    let mut section_stack: Vec<String> = Vec::new();

    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) => {
                let tag = e.name().as_ref().to_string();
                let attrs = extract_attrs(&e);
                section_stack.push(tag.clone());

                match tag.as_str() {
                    "Build" => apply_build_attrs(&mut summary, &attrs),
                    "PlayerStat" => apply_player_stat(&mut summary, &attrs),
                    "Skills" => {
                        if let Some(id) = attrs.get("activeSkillSet") {
                            active_skill_set_id = Some(id.clone());
                        }
                    }
                    "SkillSet" => {
                        let id = attrs
                            .get("id")
                            .cloned()
                            .unwrap_or_else(|| (skill_sets.len() + 1).to_string());
                        let title = attrs
                            .get("title")
                            .filter(|s| !s.trim().is_empty())
                            .cloned()
                            .unwrap_or_else(|| format!("Skill Set {id}"));
                        current_skill_set = Some(SkillSet {
                            id,
                            title,
                            groups: Vec::new(),
                        });
                    }
                    "Skill" => {
                        let next_idx = current_skill_set
                            .as_ref()
                            .map(|s| s.groups.len() + 1)
                            .unwrap_or_else(|| loose_skill_groups.len() + 1);
                        current_skill_group = Some(make_skill_group(next_idx, &attrs));
                    }
                    "Gem" => {
                        if let Some(ref mut grp) = current_skill_group {
                            grp.gems.push(make_gem_entry(&attrs));
                        }
                    }
                    "Tree" => {
                        if let Some(idx) = attrs
                            .get("activeSpec")
                            .and_then(|s| s.parse::<usize>().ok())
                        {
                            active_tree_spec = idx.saturating_sub(1);
                        }
                    }
                    "Spec" => {
                        current_spec = Some(make_tree_spec(tree_specs.len(), &attrs));
                    }
                    "URL" if current_spec.is_some() => {
                        in_spec_url = true;
                        spec_url_buf.clear();
                    }
                    "Items" => {
                        if let Some(id) = attrs.get("activeItemSet") {
                            active_item_set_id = Some(id.clone());
                        }
                    }
                    "Item" => {
                        if let Some(id) = attrs.get("id") {
                            current_item_id = Some(id.clone());
                            current_item_buf.clear();
                        }
                    }
                    "ItemSet" => {
                        let id = attrs
                            .get("id")
                            .cloned()
                            .unwrap_or_else(|| (pending_item_sets.len() + 1).to_string());
                        let title = attrs
                            .get("title")
                            .filter(|s| !s.trim().is_empty())
                            .cloned()
                            .unwrap_or_else(|| format!("Item Set {id}"));
                        current_item_set = Some(PendingItemSet {
                            id,
                            title,
                            slots: Vec::new(),
                        });
                    }
                    "Slot" => {
                        if let (Some(name), Some(item_id)) =
                            (attrs.get("name"), attrs.get("itemId"))
                        {
                            if item_id != "0" && !item_id.is_empty() {
                                if let Some(ref mut set) = current_item_set {
                                    set.slots.push((name.clone(), item_id.clone()));
                                } else {
                                    loose_slots.push((name.clone(), item_id.clone()));
                                }
                            }
                        }
                    }
                    "Notes" => {
                        in_notes = true;
                    }
                    _ => {}
                }
            }
            Ok(Event::Empty(e)) => {
                let tag = e.name().as_ref().to_string();
                let attrs = extract_attrs(&e);

                match tag.as_str() {
                    "Build" => apply_build_attrs(&mut summary, &attrs),
                    "PlayerStat" => apply_player_stat(&mut summary, &attrs),
                    "Gem" => {
                        if let Some(ref mut grp) = current_skill_group {
                            grp.gems.push(make_gem_entry(&attrs));
                        }
                    }
                    "Spec" => {
                        tree_specs.push(make_tree_spec(tree_specs.len(), &attrs));
                    }
                    "Socket" => {
                        if let Some(ref mut spec) = current_spec {
                            if attrs
                                .get("itemId")
                                .map(|id| id != "0" && !id.is_empty())
                                .unwrap_or(false)
                            {
                                spec.socket_count += 1;
                            }
                        }
                    }
                    "Slot" => {
                        if let (Some(name), Some(item_id)) =
                            (attrs.get("name"), attrs.get("itemId"))
                        {
                            if item_id != "0" && !item_id.is_empty() {
                                if let Some(ref mut set) = current_item_set {
                                    set.slots.push((name.clone(), item_id.clone()));
                                } else {
                                    loose_slots.push((name.clone(), item_id.clone()));
                                }
                            }
                        }
                    }
                    _ => {}
                }
            }
            Ok(Event::Text(t)) => {
                let txt = unescape_xml_entities(t.as_ref());
                if in_notes {
                    notes.push_str(&txt);
                } else if in_spec_url {
                    spec_url_buf.push_str(&txt);
                } else if current_item_id.is_some() {
                    current_item_buf.push_str(&txt);
                }
            }
            Ok(Event::GeneralRef(r)) => {
                let resolved = resolve_xml_general_ref(r.as_ref());
                if in_notes {
                    notes.push_str(&resolved);
                } else if in_spec_url {
                    spec_url_buf.push_str(&resolved);
                } else if current_item_id.is_some() {
                    current_item_buf.push_str(&resolved);
                }
            }
            Ok(Event::CData(c)) => {
                let txt = c.as_ref();
                if in_notes {
                    notes.push_str(txt);
                } else if in_spec_url {
                    spec_url_buf.push_str(txt);
                } else if current_item_id.is_some() {
                    current_item_buf.push_str(txt);
                }
            }
            Ok(Event::End(e)) => {
                let tag = e.name().as_ref().to_string();
                section_stack.pop();

                match tag.as_str() {
                    "Skill" => {
                        if let Some(mut grp) = current_skill_group.take() {
                            if grp.label.is_empty() {
                                grp.label = grp
                                    .gems
                                    .iter()
                                    .find(|g| !g.is_support && g.enabled)
                                    .or_else(|| grp.gems.first())
                                    .map(|g| g.name.clone())
                                    .unwrap_or_else(|| format!("Skill Group {}", grp.index));
                            }
                            if let Some(ref mut set) = current_skill_set {
                                set.groups.push(grp);
                            } else {
                                loose_skill_groups.push(grp);
                            }
                        }
                    }
                    "SkillSet" => {
                        if let Some(set) = current_skill_set.take() {
                            skill_sets.push(set);
                        }
                    }
                    "URL" => {
                        if in_spec_url {
                            in_spec_url = false;
                            let trimmed = spec_url_buf.trim().to_string();
                            if !trimmed.is_empty() {
                                if let Some(ref mut spec) = current_spec {
                                    spec.url = Some(trimmed);
                                }
                            }
                            spec_url_buf.clear();
                        }
                    }
                    "Spec" => {
                        if let Some(spec) = current_spec.take() {
                            tree_specs.push(spec);
                        }
                    }
                    "Item" => {
                        if let Some(id) = current_item_id.take() {
                            raw_items_by_id.insert(id, parse_raw_pob_item(&current_item_buf));
                            current_item_buf.clear();
                        }
                    }
                    "ItemSet" => {
                        if let Some(set) = current_item_set.take() {
                            pending_item_sets.push(set);
                        }
                    }
                    "Notes" => {
                        in_notes = false;
                    }
                    _ => {}
                }
            }
            Ok(Event::Eof) => break,
            Err(err) => return Err(format!("Failed to parse PoB2 XML: {err}")),
            _ => {}
        }
    }

    if skill_sets.is_empty() && !loose_skill_groups.is_empty() {
        skill_sets.push(SkillSet {
            id: "1".to_string(),
            title: "Default".to_string(),
            groups: loose_skill_groups,
        });
    }

    // Compute passive node deltas between consecutive tree specs (great for leveling!)
    for i in 1..tree_specs.len() {
        let prev_set: HashSet<u32> = tree_specs[i - 1].node_ids.iter().copied().collect();
        let curr_set: HashSet<u32> = tree_specs[i].node_ids.iter().copied().collect();
        tree_specs[i].added_since_previous = curr_set.difference(&prev_set).count();
        tree_specs[i].removed_since_previous = prev_set.difference(&curr_set).count();
    }

    if active_tree_spec >= tree_specs.len() && !tree_specs.is_empty() {
        active_tree_spec = 0;
    }

    // Resolve item sets against raw item definitions
    if pending_item_sets.is_empty() && !loose_slots.is_empty() {
        pending_item_sets.push(PendingItemSet {
            id: "1".to_string(),
            title: "Default".to_string(),
            slots: loose_slots,
        });
    }

    let item_sets: Vec<BuildItemSet> = pending_item_sets
        .into_iter()
        .map(|ps| {
            let slots = ps
                .slots
                .into_iter()
                .filter_map(|(slot, item_id)| {
                    raw_items_by_id.get(&item_id).map(|def| BuildItemSlot {
                        slot,
                        item_id,
                        name: def.name.clone(),
                        base_type: def.base_type.clone(),
                        rarity: def.rarity.clone(),
                        key_mods: def.key_mods.clone(),
                        raw_text: def.raw_text.clone(),
                    })
                })
                .collect();
            BuildItemSet {
                id: ps.id,
                title: ps.title,
                slots,
            }
        })
        .collect();

    if summary.class_name.is_empty() {
        summary.class_name = "Unknown Class".to_string();
    }

    Ok(Pob2Build {
        summary,
        skill_sets,
        active_skill_set_id,
        tree_specs,
        active_tree_spec,
        item_sets,
        active_item_set_id,
        notes: notes.trim().to_string(),
        source_format: "pob2".to_string(),
        source_name: None,
    })
}

fn apply_build_attrs(summary: &mut BuildSummary, attrs: &HashMap<String, String>) {
    if let Some(c) = attrs.get("className") {
        summary.class_name = c.clone();
    }
    if let Some(a) = attrs.get("ascendClassName") {
        if !a.eq_ignore_ascii_case("None") {
            summary.ascend_class_name = a.clone();
        }
    }
    if let Some(lvl) = attrs.get("level").and_then(|s| s.parse::<u32>().ok()) {
        summary.level = lvl;
    }
    if let Some(grp) = attrs
        .get("mainSocketGroup")
        .and_then(|s| s.parse::<usize>().ok())
    {
        summary.main_socket_group = Some(grp);
    }
}

fn apply_player_stat(summary: &mut BuildSummary, attrs: &HashMap<String, String>) {
    let Some(stat) = attrs.get("stat") else {
        return;
    };
    let Some(val) = attrs.get("value").and_then(|v| v.parse::<f64>().ok()) else {
        return;
    };
    if !val.is_finite() {
        return;
    }

    match stat.as_str() {
        "Life" => summary.life = Some(val),
        "EnergyShield" => summary.energy_shield = Some(val),
        "Mana" => summary.mana = Some(val),
        "Spirit" => summary.spirit = Some(val),
        "FullDPS" => summary.total_dps = Some(val),
        "CombinedDPS" | "TotalDPS" if summary.total_dps.is_none() => {
            summary.total_dps = Some(val);
        }
        "FireResist" => summary.fire_res = Some(val),
        "ColdResist" => summary.cold_res = Some(val),
        "LightningResist" => summary.lightning_res = Some(val),
        "ChaosResist" => summary.chaos_res = Some(val),
        "Armour" => summary.armour = Some(val),
        "Evasion" => summary.evasion = Some(val),
        "EffectiveMovementSpeedMod" => summary.movement_speed = Some((val - 1.0) * 100.0),
        _ => {}
    }

    summary.raw_stats.push(BuildStatEntry {
        stat: stat.clone(),
        value: val,
    });
}

fn make_skill_group(index: usize, attrs: &HashMap<String, String>) -> SkillGroup {
    SkillGroup {
        index,
        label: attrs.get("label").cloned().unwrap_or_default(),
        slot: attrs
            .get("slot")
            .filter(|s| !s.trim().is_empty())
            .cloned(),
        enabled: parse_bool_attr(attrs, "enabled", true),
        main_active_skill: attrs
            .get("mainActiveSkill")
            .and_then(|s| s.parse::<usize>().ok()),
        gems: Vec::new(),
    }
}

fn make_gem_entry(attrs: &HashMap<String, String>) -> GemEntry {
    let name = attrs
        .get("nameSpec")
        .or_else(|| attrs.get("skillId"))
        .cloned()
        .unwrap_or_else(|| "Unknown Gem".to_string());
    let gem_id = attrs.get("gemId").cloned().unwrap_or_default();
    let skill_id = attrs.get("skillId").cloned().unwrap_or_default();
    let level = attrs
        .get("level")
        .and_then(|s| s.parse::<u32>().ok())
        .unwrap_or(1);
    let quality = attrs
        .get("quality")
        .and_then(|s| s.parse::<u32>().ok())
        .unwrap_or(0);
    let enabled = parse_bool_attr(attrs, "enabled", true);
    let is_support = is_support_gem(&name, &gem_id, &skill_id);

    GemEntry {
        name,
        gem_id,
        level,
        quality,
        enabled,
        is_support,
    }
}

fn make_tree_spec(index: usize, attrs: &HashMap<String, String>) -> TreeSpec {
    let title = attrs
        .get("title")
        .filter(|s| !s.trim().is_empty())
        .cloned()
        .unwrap_or_else(|| format!("Tree Spec {}", index + 1));
    let tree_version = attrs
        .get("treeVersion")
        .cloned()
        .unwrap_or_else(|| "0_1".to_string());
    let class_id = attrs.get("classId").and_then(|s| s.parse::<u32>().ok());
    let ascend_class_id = attrs
        .get("ascendClassId")
        .and_then(|s| s.parse::<u32>().ok());
    let node_ids: Vec<u32> = attrs
        .get("nodes")
        .map(|s| {
            s.split(',')
                .filter_map(|p| p.trim().parse::<u32>().ok())
                .collect()
        })
        .unwrap_or_default();
    let mastery_count = attrs
        .get("masteryEffects")
        .map(|s| s.split('{').count().saturating_sub(1))
        .unwrap_or(0);
    let node_count = node_ids.len();

    TreeSpec {
        index,
        title,
        tree_version,
        class_id,
        ascend_class_id,
        node_ids,
        node_count,
        added_since_previous: 0,
        removed_since_previous: 0,
        mastery_count,
        socket_count: 0,
        url: None,
        passive_steps: Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    use flate2::write::ZlibEncoder;
    use flate2::Compression;

    use super::*;

    const SAMPLE_XML: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<PathOfBuilding2>
  <Build level="88" className="Ranger" ascendClassName="Deadeye" mainSocketGroup="1">
    <PlayerStat stat="Life" value="2450"/>
    <PlayerStat stat="EnergyShield" value="1120"/>
    <PlayerStat stat="Spirit" value="160"/>
    <PlayerStat stat="FullDPS" value="184500.5"/>
    <PlayerStat stat="FireResist" value="75"/>
    <PlayerStat stat="ColdResist" value="75"/>
    <PlayerStat stat="LightningResist" value="75"/>
    <PlayerStat stat="ChaosResist" value="42"/>
  </Build>
  <Tree activeSpec="2">
    <Spec title="Act 1-3 Leveling" treeVersion="0_1" classId="4" ascendClassId="1" nodes="101,102,103,104">
      <URL>https://example.com/tree-leveling</URL>
    </Spec>
    <Spec title="Endgame Maps" treeVersion="0_1" classId="4" ascendClassId="1" nodes="101,102,103,104,205,206,207">
      <URL>https://example.com/tree-endgame</URL>
      <Sockets>
        <Socket nodeId="205" itemId="2"/>
      </Sockets>
    </Spec>
  </Tree>
  <Skills activeSkillSet="1">
    <SkillSet id="1" title="Endgame Setup">
      <Skill label="Main Clear" slot="Weapon 1" enabled="true" mainActiveSkill="1">
        <Gem nameSpec="Lightning Arrow" gemId="Metadata/Items/Gems/SkillGemLightningArrow" level="20" quality="20" enabled="true"/>
        <Gem nameSpec="Martial Tempo" gemId="Metadata/Items/Gems/SupportGemMartialTempo" level="20" quality="0" enabled="true"/>
        <Gem nameSpec="Primal Armament" gemId="Metadata/Items/Gems/SupportGemPrimalArmament" level="20" quality="0" enabled="true"/>
      </Skill>
    </SkillSet>
  </Skills>
  <Items activeItemSet="1">
    <Item id="1">
Rarity: RARE
Storm Song
Dualstring Bow
Item Level: 82
Implicits: 1
Bow Attacks fire an additional Arrow
{tags:physical,damage}160% increased Physical Damage
Adds 24 to 48 Lightning Damage
+2 to Level of all Projectile Skills
    </Item>
    <ItemSet id="1" title="Endgame Gear">
      <Slot name="Weapon 1" itemId="1"/>
    </ItemSet>
  </Items>
  <Notes>Act 1: Grab +30 Spirit from King in the Mists in Freythorn!
Act 2: Prioritize Lightning &amp; Cold res before Jamanra.</Notes>
</PathOfBuilding2>"#;

    fn encode_pob2(xml: &str) -> String {
        let mut enc = ZlibEncoder::new(Vec::new(), Compression::default());
        enc.write_all(xml.as_bytes()).unwrap();
        let bytes = enc.finish().unwrap();
        URL_SAFE.encode(bytes)
    }

    #[test]
    fn decodes_compressed_pob2_code_end_to_end() {
        let code = encode_pob2(SAMPLE_XML);
        let build = decode_pob2_code(&code).expect("should decode PoB2 code");

        assert_eq!(build.summary.class_name, "Ranger");
        assert_eq!(build.summary.ascend_class_name, "Deadeye");
        assert_eq!(build.summary.level, 88);
        assert_eq!(build.summary.life, Some(2450.0));
        assert_eq!(build.summary.spirit, Some(160.0));
        assert_eq!(build.summary.total_dps, Some(184500.5));

        assert_eq!(build.tree_specs.len(), 2);
        assert_eq!(build.active_tree_spec, 1);
        assert_eq!(build.tree_specs[0].node_count, 4);
        assert_eq!(build.tree_specs[1].node_count, 7);
        assert_eq!(build.tree_specs[1].added_since_previous, 3);
        assert_eq!(build.tree_specs[1].socket_count, 1);
        assert_eq!(
            build.tree_specs[1].url.as_deref(),
            Some("https://example.com/tree-endgame")
        );

        assert_eq!(build.skill_sets.len(), 1);
        let grp = &build.skill_sets[0].groups[0];
        assert_eq!(grp.gems.len(), 3);
        assert!(!grp.gems[0].is_support);
        assert!(grp.gems[1].is_support);
        assert!(grp.gems[2].is_support);

        assert_eq!(build.item_sets.len(), 1);
        assert_eq!(build.item_sets[0].slots.len(), 1);
        assert_eq!(build.item_sets[0].slots[0].name, "Storm Song");
        assert_eq!(build.item_sets[0].slots[0].base_type, "Dualstring Bow");
        assert!(build.item_sets[0].slots[0]
            .key_mods
            .iter()
            .any(|m| m.contains("160% increased Physical Damage")));

        assert!(build.notes.contains("Lightning & Cold res"));
    }

    #[test]
    fn rejects_invalid_base64() {
        assert!(decode_pob2_code("!!!not-valid-base64!!!").is_err());
    }
}
