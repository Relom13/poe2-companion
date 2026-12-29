export interface BuildStatEntry {
  stat: string;
  value: number;
}

export interface BuildSummary {
  className: string;
  ascendClassName: string;
  level: number;
  mainSocketGroup: number | null;
  life: number | null;
  energyShield: number | null;
  mana: number | null;
  spirit: number | null;
  totalDps: number | null;
  fireRes: number | null;
  coldRes: number | null;
  lightningRes: number | null;
  chaosRes: number | null;
  armour: number | null;
  evasion: number | null;
  movementSpeed: number | null;
  rawStats: BuildStatEntry[];
}

export interface GemEntry {
  name: string;
  gemId: string;
  level: number;
  quality: number;
  enabled: boolean;
  isSupport: boolean;
}

export interface SkillGroup {
  index: number;
  label: string;
  slot: string | null;
  enabled: boolean;
  mainActiveSkill: number | null;
  gems: GemEntry[];
}

export interface SkillSet {
  id: string;
  title: string;
  groups: SkillGroup[];
}

export interface PassiveStep {
  step: number;
  nodeId: string;
  label: string;
  note: string | null;
}

export interface TreeSpec {
  index: number;
  title: string;
  treeVersion: string;
  classId: number | null;
  ascendClassId: number | null;
  nodeIds: number[];
  nodeCount: number;
  addedSincePrevious: number;
  removedSincePrevious: number;
  masteryCount: number;
  socketCount: number;
  url: string | null;
  passiveSteps?: PassiveStep[];
}

export interface BuildItemSlot {
  slot: string;
  itemId: string;
  name: string;
  baseType: string;
  rarity: string;
  keyMods: string[];
  rawText: string;
}

export interface BuildItemSet {
  id: string;
  title: string;
  slots: BuildItemSlot[];
}

export interface Pob2Build {
  summary: BuildSummary;
  skillSets: SkillSet[];
  activeSkillSetId: string | null;
  treeSpecs: TreeSpec[];
  activeTreeSpec: number;
  itemSets: BuildItemSet[];
  activeItemSetId: string | null;
  notes: string;
  sourceFormat?: string;
  sourceName?: string | null;
}

export interface SavedBuildEntry {
  id: string;
  title: string;
  importedAt: string;
  build: Pob2Build;
  completedMilestones: string[];
}

export interface BuildLibraryState {
  activeBuildId: string | null;
  builds: SavedBuildEntry[];
}

export interface CampaignMilestone {
  id: string;
  act: number;
  actLabel: string;
  zone: string;
  objective: string;
  reward: string;
  rewardType: string;
  optional: boolean;
}

export interface TradeWhisperEvent {
  id: string;
  receivedAt: string;
  buyer: string;
  itemName: string;
  priceAmount: string;
  priceCurrency: string;
  league: string;
  stashTab: string;
  left: number;
  top: number;
  isQuadHint: boolean;
}

export interface ZoneTrackerState {
  watching: boolean;
  logPath: string | null;
  currentZone: string | null;
  currentAct: number | null;
  currentActLabel: string | null;
  characterName: string | null;
  characterLevel: number | null;
  matchingMilestones: CampaignMilestone[];
  lastEventAt: string | null;
  error: string | null;
  recentWhispers?: TradeWhisperEvent[];
}

export type PassiveNodeKind =
  | "normal"
  | "notable"
  | "keystone"
  | "socket"
  | "classStart"
  | "ascendancy"
  | "ascendancyNotable"
  | "ascendancyStart";

export interface PassiveTreeNode {
  id: number;
  name: string;
  x: number;
  y: number;
  kind: PassiveNodeKind;
  stats?: string[];
  ascendancyName?: string;
  classStartIndex?: number;
  groupId?: number;
  orbit?: number;
  orbitIndex?: number;
  isOnlyImage?: boolean;
}

export interface PassiveTreeClassInfo {
  id: number;
  name: string;
  ascendancies: string[];
}

export interface PassiveTreeDataset {
  version: string;
  source: string;
  minX: number;
  maxX: number;
  minY: number;
  maxY: number;
  nodeCount: number;
  nodes: PassiveTreeNode[];
  edges: [number, number][];
  classes: PassiveTreeClassInfo[];
}
