use super::models::CampaignMilestone;

/// Curated Path of Exile 2 campaign permanent rewards & key progression checkpoints.
/// Focuses on permanent character power (Spirit, Resistances, Passive Skill Points,
/// Life/Attribute bonuses, and Ascendancy Trials) so players never miss key bosses.
pub fn poe2_campaign_milestones() -> Vec<CampaignMilestone> {
    vec![
        // Act 1
        CampaignMilestone {
            id: "a1_clearfell_beira".into(),
            act: 1,
            act_label: "Act 1".into(),
            zone: "Clearfell".into(),
            objective: "Defeat Beira of the Rotten Pack".into(),
            reward: "+10% Cold Resistance (Permanent)".into(),
            reward_type: "resistance".into(),
            optional: true,
        },
        CampaignMilestone {
            id: "a1_mud_burrow".into(),
            act: 1,
            act_label: "Act 1".into(),
            zone: "The Mud Burrow".into(),
            objective: "Defeat The Devourer".into(),
            reward: "Uncut Support Gem".into(),
            reward_type: "gem".into(),
            optional: true,
        },
        CampaignMilestone {
            id: "a1_hunting_grounds_crowbell".into(),
            act: 1,
            act_label: "Act 1".into(),
            zone: "The Hunting Grounds".into(),
            objective: "Defeat The Crowbell".into(),
            reward: "+2 Weapon Set Passive Skill Points".into(),
            reward_type: "passive".into(),
            optional: true,
        },
        CampaignMilestone {
            id: "a1_freythorn_king".into(),
            act: 1,
            act_label: "Act 1".into(),
            zone: "Freythorn".into(),
            objective: "Complete Rituals & defeat The King in the Mists".into(),
            reward: "+30 Maximum Spirit (Permanent)".into(),
            reward_type: "spirit".into(),
            optional: true,
        },
        CampaignMilestone {
            id: "a1_ogham_farmlands_lute".into(),
            act: 1,
            act_label: "Act 1".into(),
            zone: "Ogham Farmlands".into(),
            objective: "Find Una's Lute & return to Una".into(),
            reward: "+2 Weapon Set Passive Skill Points".into(),
            reward_type: "passive".into(),
            optional: true,
        },
        CampaignMilestone {
            id: "a1_ogham_manor_candlemass".into(),
            act: 1,
            act_label: "Act 1".into(),
            zone: "Ogham Manor".into(),
            objective: "Defeat Candlemass, the Living Rite".into(),
            reward: "+20 Maximum Life (Permanent)".into(),
            reward_type: "life".into(),
            optional: true,
        },
        CampaignMilestone {
            id: "a1_ogham_manor_geonor".into(),
            act: 1,
            act_label: "Act 1".into(),
            zone: "Ogham Manor".into(),
            objective: "Defeat Count Geonor (Act 1 Boss)".into(),
            reward: "Unlock Act 2 (Vastiri Outskirts)".into(),
            reward_type: "progression".into(),
            optional: false,
        },
        // Act 2
        CampaignMilestone {
            id: "a2_keth_kabala".into(),
            act: 2,
            act_label: "Act 2".into(),
            zone: "Keth".into(),
            objective: "Defeat Kabala, Constrictor Queen".into(),
            reward: "+2 Weapon Set Passive Skill Points".into(),
            reward_type: "passive".into(),
            optional: true,
        },
        CampaignMilestone {
            id: "a2_traitors_passage_balbala".into(),
            act: 2,
            act_label: "Act 2".into(),
            zone: "Traitor's Passage".into(),
            objective: "Defeat Balbala, the Traitor".into(),
            reward: "Unlock Trial of the Sekhemas (1st Ascendancy)".into(),
            reward_type: "ascendancy".into(),
            optional: false,
        },
        CampaignMilestone {
            id: "a2_trial_sekhemas".into(),
            act: 2,
            act_label: "Act 2".into(),
            zone: "Trial of the Sekhemas".into(),
            objective: "Complete Trial of the Sekhemas".into(),
            reward: "1st Ascendancy Class & +2 Ascendancy Points".into(),
            reward_type: "ascendancy".into(),
            optional: false,
        },
        CampaignMilestone {
            id: "a2_valley_titans_medallion".into(),
            act: 2,
            act_label: "Act 2".into(),
            zone: "Valley of the Titans".into(),
            objective: "Place Ancient Relics at the Altar".into(),
            reward: "30% Increased Charm Charges Gained OR 15% Mana Recovery from Flasks".into(),
            reward_type: "buff".into(),
            optional: true,
        },
        CampaignMilestone {
            id: "a2_deshar_letter".into(),
            act: 2,
            act_label: "Act 2".into(),
            zone: "Deshar".into(),
            objective: "Find the Final Letter & return to Shambrin".into(),
            reward: "+2 Weapon Set Passive Skill Points".into(),
            reward_type: "passive".into(),
            optional: true,
        },
        CampaignMilestone {
            id: "a2_spires_deshar_sisters".into(),
            act: 2,
            act_label: "Act 2".into(),
            zone: "The Spires of Deshar".into(),
            objective: "Interact with the Sisters of Garukhan Shrine".into(),
            reward: "+10% Lightning Resistance (Permanent)".into(),
            reward_type: "resistance".into(),
            optional: true,
        },
        CampaignMilestone {
            id: "a2_dreadnought_jamanra".into(),
            act: 2,
            act_label: "Act 2".into(),
            zone: "Dreadnought Vanguard".into(),
            objective: "Defeat Jamanra, the Abomination (Act 2 Boss)".into(),
            reward: "Unlock Act 3 (Ziggurat Encampment)".into(),
            reward_type: "progression".into(),
            optional: false,
        },
        // Act 3
        CampaignMilestone {
            id: "a3_jungle_ruins_silverfist".into(),
            act: 3,
            act_label: "Act 3".into(),
            zone: "Jungle Ruins".into(),
            objective: "Defeat Mighty Silverfist".into(),
            reward: "+2 Weapon Set Passive Skill Points".into(),
            reward_type: "passive".into(),
            optional: true,
        },
        CampaignMilestone {
            id: "a3_azaks_bog_ignagduk".into(),
            act: 3,
            act_label: "Act 3".into(),
            zone: "The Azak Bog".into(),
            objective: "Defeat Ignagduk, the Bog Witch".into(),
            reward: "+30 Maximum Spirit (Permanent)".into(),
            reward_type: "spirit".into(),
            optional: true,
        },
        CampaignMilestone {
            id: "a3_chimeral_wetlands_trial".into(),
            act: 3,
            act_label: "Act 3".into(),
            zone: "The Temple of Chaos".into(),
            objective: "Complete Trial of Chaos (Chimeral Inscribed Ultimatum)".into(),
            reward: "2nd Ascendancy (+2 Ascendancy Points)".into(),
            reward_type: "ascendancy".into(),
            optional: false,
        },
        CampaignMilestone {
            id: "a3_venom_crypts".into(),
            act: 3,
            act_label: "Act 3".into(),
            zone: "The Venom Crypts".into(),
            objective: "Bring Corpsewade Venom to Servi".into(),
            reward: "Permanent Draught (+25% Stun Threshold / +30% Ele Ailment Threshold / +25% Mana Regen)".into(),
            reward_type: "buff".into(),
            optional: true,
        },
        CampaignMilestone {
            id: "a3_jiquanis_machinarium_blackjaw".into(),
            act: 3,
            act_label: "Act 3".into(),
            zone: "Jiquani's Machinarium".into(),
            objective: "Defeat Blackjaw, the Remnant".into(),
            reward: "+10% Fire Resistance (Permanent)".into(),
            reward_type: "resistance".into(),
            optional: true,
        },
        CampaignMilestone {
            id: "a3_aggorat_heart".into(),
            act: 3,
            act_label: "Act 3".into(),
            zone: "Aggorat".into(),
            objective: "Sacrifice Sacrificial Heart at the Blood Altar".into(),
            reward: "+2 Weapon Set Passive Skill Points".into(),
            reward_type: "passive".into(),
            optional: true,
        },
        CampaignMilestone {
            id: "a3_black_chambers_doryani".into(),
            act: 3,
            act_label: "Act 3".into(),
            zone: "The Black Chambers".into(),
            objective: "Defeat Doryani, Royal Thaumaturge (Act 3 Boss)".into(),
            reward: "Complete Act 3 / Progress to Cruel or Endgame".into(),
            reward_type: "progression".into(),
            optional: false,
        },
    ]
}

/// Finds all campaign milestones whose zone matches the given entered zone name.
pub fn match_milestones_for_zone(zone_name: &str) -> Vec<CampaignMilestone> {
    let norm = normalize_zone(zone_name);
    if norm.is_empty() {
        return Vec::new();
    }
    poe2_campaign_milestones()
        .into_iter()
        .filter(|m| {
            let m_norm = normalize_zone(&m.zone);
            m_norm == norm || norm.contains(&m_norm) || m_norm.contains(&norm)
        })
        .collect()
}

/// Infers Act number and display label for a PoE 2 zone name.
pub fn infer_act_for_zone(zone_name: &str) -> Option<(u8, String)> {
    let norm = normalize_zone(zone_name);
    if norm.is_empty() {
        return None;
    }
    if let Some(m) = match_milestones_for_zone(zone_name).first() {
        return Some((m.act, m.act_label.clone()));
    }
    const ACT1_ZONES: &[&str] = &[
        "riverbank",
        "clearfell encampment",
        "grelwood",
        "red vale",
        "grim tangle",
        "cemetery of the eternals",
        "mausoleum of the praetor",
        "tomb of the consort",
        "ogham village",
        "manor ramparts",
    ];
    const ACT2_ZONES: &[&str] = &[
        "vastiri outskirts",
        "ardura caravan",
        "mawden quarry",
        "mawden mine",
        "halani gates",
        "lost city",
        "buried shrines",
        "mastodon badlands",
        "bone pits",
        "titan grotto",
        "path of mourning",
        "dreadnought",
    ];
    const ACT3_ZONES: &[&str] = &[
        "sandswept marsh",
        "ziggurat encampment",
        "infested barrens",
        "chimeral wetlands",
        "matlan waterways",
        "drowned city",
        "apex of filth",
        "jiquani's sanctum",
        "molten vault",
        "utzaal",
    ];
    if ACT1_ZONES.iter().any(|z| norm.contains(z)) {
        return Some((1, "Act 1".to_string()));
    }
    if ACT2_ZONES.iter().any(|z| norm.contains(z)) {
        return Some((2, "Act 2".to_string()));
    }
    if ACT3_ZONES.iter().any(|z| norm.contains(z)) {
        return Some((3, "Act 3".to_string()));
    }
    if norm.contains("hideout") || norm.contains("ziggurat refuge") {
        return Some((0, "Hideout / Refuge".to_string()));
    }
    None
}

fn normalize_zone(s: &str) -> String {
    s.trim()
        .to_ascii_lowercase()
        .trim_start_matches("the ")
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_freythorn_spirit_boss() {
        let hits = match_milestones_for_zone("Freythorn");
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].reward_type, "spirit");
        assert_eq!(hits[0].act, 1);
    }

    #[test]
    fn infers_act_for_non_milestone_zone() {
        assert_eq!(
            infer_act_for_zone("The Ardura Caravan"),
            Some((2, "Act 2".to_string()))
        );
        assert_eq!(
            infer_act_for_zone("Clearfell Encampment"),
            Some((1, "Act 1".to_string()))
        );
    }
}
