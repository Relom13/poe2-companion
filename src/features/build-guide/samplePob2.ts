export const SAMPLE_POB2_XML = `<?xml version="1.0" encoding="UTF-8"?>
<PathOfBuilding2>
  <Build level="88" className="Ranger" ascendClassName="Deadeye" mainSocketGroup="1">
    <PlayerStat stat="Life" value="2420"/>
    <PlayerStat stat="EnergyShield" value="1380"/>
    <PlayerStat stat="Mana" value="640"/>
    <PlayerStat stat="Spirit" value="160"/>
    <PlayerStat stat="FullDPS" value="215400"/>
    <PlayerStat stat="FireResist" value="75"/>
    <PlayerStat stat="ColdResist" value="75"/>
    <PlayerStat stat="LightningResist" value="75"/>
    <PlayerStat stat="ChaosResist" value="48"/>
    <PlayerStat stat="Evasion" value="14800"/>
    <PlayerStat stat="EffectiveMovementSpeedMod" value="1.35"/>
  </Build>
  <Tree activeSpec="2">
    <Spec title="Act 1-3 Leveling (Lv 45)" treeVersion="0_1" classId="4" ascendClassId="1" nodes="101,102,103,104,105,106,107,108,109,110,111,112">
      <URL>https://maxroll.gg/poe2/passive-tree/</URL>
    </Spec>
    <Spec title="Endgame Mapping (Lv 88)" treeVersion="0_1" classId="4" ascendClassId="1" nodes="101,102,103,104,105,106,107,108,109,110,111,112,201,202,203,204,205,206,207,208">
      <URL>https://maxroll.gg/poe2/passive-tree/</URL>
      <Sockets>
        <Socket nodeId="204" itemId="3"/>
      </Sockets>
    </Spec>
  </Tree>
  <Skills activeSkillSet="2">
    <SkillSet id="1" title="Act 1-2 Leveling">
      <Skill label="Main Clear" slot="Weapon 1" enabled="true" mainActiveSkill="1">
        <Gem nameSpec="Lightning Arrow" gemId="Metadata/Items/Gems/SkillGemLightningArrow" level="8" quality="0" enabled="true"/>
        <Gem nameSpec="Martial Tempo" gemId="Metadata/Items/Gems/SupportGemMartialTempo" level="1" quality="0" enabled="true"/>
        <Gem nameSpec="Scattershot" gemId="Metadata/Items/Gems/SupportGemScattershot" level="1" quality="0" enabled="true"/>
      </Skill>
      <Skill label="Boss Setup" slot="Weapon 1" enabled="true" mainActiveSkill="1">
        <Gem nameSpec="Lightning Rod" gemId="Metadata/Items/Gems/SkillGemLightningRod" level="8" quality="0" enabled="true"/>
        <Gem nameSpec="Concentrated Effect" gemId="Metadata/Items/Gems/SupportGemConcentratedEffect" level="1" quality="0" enabled="true"/>
      </Skill>
      <Skill label="Spirit Buff" enabled="true">
        <Gem nameSpec="Herald of Thunder" gemId="Metadata/Items/Gems/SkillGemHeraldOfThunder" level="8" quality="0" enabled="true"/>
      </Skill>
    </SkillSet>
    <SkillSet id="2" title="Endgame Maps">
      <Skill label="Main Clear" slot="Weapon 1" enabled="true" mainActiveSkill="1">
        <Gem nameSpec="Lightning Arrow" gemId="Metadata/Items/Gems/SkillGemLightningArrow" level="20" quality="20" enabled="true"/>
        <Gem nameSpec="Martial Tempo" gemId="Metadata/Items/Gems/SupportGemMartialTempo" level="20" quality="0" enabled="true"/>
        <Gem nameSpec="Primal Armament" gemId="Metadata/Items/Gems/SupportGemPrimalArmament" level="20" quality="0" enabled="true"/>
        <Gem nameSpec="Lightning Infusion" gemId="Metadata/Items/Gems/SupportGemLightningInfusion" level="20" quality="0" enabled="true"/>
        <Gem nameSpec="Innervate" gemId="Metadata/Items/Gems/SupportGemInnervate" level="20" quality="0" enabled="true"/>
      </Skill>
      <Skill label="Single Target" slot="Weapon 1" enabled="true" mainActiveSkill="1">
        <Gem nameSpec="Lightning Rod" gemId="Metadata/Items/Gems/SkillGemLightningRod" level="20" quality="20" enabled="true"/>
        <Gem nameSpec="Scattershot" gemId="Metadata/Items/Gems/SupportGemScattershot" level="20" quality="0" enabled="true"/>
        <Gem nameSpec="Conduction" gemId="Metadata/Items/Gems/SupportGemConduction" level="20" quality="0" enabled="true"/>
        <Gem nameSpec="Concentrated Effect" gemId="Metadata/Items/Gems/SupportGemConcentratedEffect" level="20" quality="0" enabled="true"/>
      </Skill>
      <Skill label="Spirit Reservations" enabled="true">
        <Gem nameSpec="Herald of Thunder" gemId="Metadata/Items/Gems/SkillGemHeraldOfThunder" level="20" quality="20" enabled="true"/>
        <Gem nameSpec="Wind Dancer" gemId="Metadata/Items/Gems/SkillGemWindDancer" level="20" quality="0" enabled="true"/>
        <Gem nameSpec="Ghost Dance" gemId="Metadata/Items/Gems/SkillGemGhostDance" level="20" quality="0" enabled="true"/>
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
168% increased Physical Damage
Adds 28 to 54 Lightning Damage
+2 to Level of all Projectile Skills
18% increased Attack Speed
    </Item>
    <Item id="2">
Rarity: RARE
Gale Flight
Primed Quiver
Item Level: 82
Implicits: 1
10% increased Attack Speed
+2 to Level of all Projectile Skills
Adds 14 to 29 Physical Damage to Attacks
+34% to Critical Damage Bonus
+24 to Dexterity
    </Item>
    <Item id="3">
Rarity: RARE
Shimmering Prism
Emerald
Item Level: 80
14% increased Bow Damage
12% increased Attack Speed with Bows
+12% to Critical Damage Bonus
    </Item>
    <ItemSet id="1" title="Endgame Gear">
      <Slot name="Weapon 1" itemId="1"/>
      <Slot name="Weapon 2" itemId="2"/>
    </ItemSet>
  </Items>
  <Notes>=== LEVELING CHECKLIST ===
Act 1:
- Kill Beira in Clearfell (+10% Cold Res).
- Clear Freythorn Rituals for +30 permanent Spirit (enables Herald of Thunder).
- Kill Candlemass in Ogham Manor (+20 Max Life).

Act 2:
- Unlock Trial of the Sekhemas via Balbala -> take Gathering Winds first!
- Grab +10% Lightning Res at Sisters of Garukhan in Spires of Deshar.

Act 3:
- Defeat Ignagduk in The Azak Bog for +30 permanent Spirit.
- Complete Trial of Chaos for 2nd Ascendancy (Endless Munitions).
- Grab +10% Fire Res from Blackjaw in Jiquani's Machinarium.

=== GEAR PRIORITIES ===
1. High flat Lightning + Physical Dualstring Bow (+Projectile Skills).
2. Primed Quiver with +2 Projectile Skills & Attack Speed.
3. Cap 75% Elemental Resistances and stack Evasion + Energy Shield.</Notes>
</PathOfBuilding2>`;
