import {
  Activity,
  Bomb,
  Crosshair,
  Eye,
  Flame,
  Gauge,
  Ghost,
  Heart,
  Link2,
  Repeat,
  Shield,
  Skull,
  Snowflake,
  Sparkles,
  Sword,
  Target,
  Wind,
  Zap,
  type LucideIcon,
} from "lucide-react";
import type { GemEntry } from "../../../core/types";

export interface GemVisualTheme {
  icon: LucideIcon;
  bgGradient: string;
  border: string;
  ring: string;
  iconColor: string;
  glow: string;
  attrLabel: "STR" | "DEX" | "INT" | "SPI" | "GEN";
  attrBadgeClass: string;
}

const THEMES = {
  fire: {
    icon: Flame,
    bgGradient: "from-orange-500/35 via-red-900/55 to-stone-950",
    border: "border-orange-500/60",
    ring: "ring-orange-400/50",
    iconColor: "text-orange-300",
    glow: "shadow-[0_0_14px_rgba(249,115,22,0.28)]",
    attrLabel: "STR",
    attrBadgeClass: "bg-red-950/90 text-red-300 border-red-500/40",
  },
  lightning: {
    icon: Zap,
    bgGradient: "from-sky-400/35 via-blue-900/55 to-stone-950",
    border: "border-sky-400/60",
    ring: "ring-sky-300/55",
    iconColor: "text-sky-200",
    glow: "shadow-[0_0_14px_rgba(56,189,248,0.3)]",
    attrLabel: "INT",
    attrBadgeClass: "bg-blue-950/90 text-sky-300 border-sky-500/40",
  },
  cold: {
    icon: Snowflake,
    bgGradient: "from-cyan-300/35 via-cyan-900/55 to-stone-950",
    border: "border-cyan-400/60",
    ring: "ring-cyan-300/55",
    iconColor: "text-cyan-200",
    glow: "shadow-[0_0_14px_rgba(34,211,238,0.25)]",
    attrLabel: "INT",
    attrBadgeClass: "bg-cyan-950/90 text-cyan-300 border-cyan-500/40",
  },
  minion: {
    icon: Skull,
    bgGradient: "from-emerald-500/30 via-teal-950/70 to-stone-950",
    border: "border-emerald-500/55",
    ring: "ring-emerald-400/50",
    iconColor: "text-emerald-300",
    glow: "shadow-[0_0_14px_rgba(16,185,129,0.22)]",
    attrLabel: "INT",
    attrBadgeClass: "bg-indigo-950/90 text-indigo-300 border-indigo-500/40",
  },
  curse: {
    icon: Eye,
    bgGradient: "from-rose-500/35 via-fuchsia-950/65 to-stone-950",
    border: "border-rose-400/60",
    ring: "ring-rose-400/55",
    iconColor: "text-rose-200",
    glow: "shadow-[0_0_14px_rgba(244,63,94,0.26)]",
    attrLabel: "INT",
    attrBadgeClass: "bg-fuchsia-950/90 text-fuchsia-300 border-fuchsia-500/40",
  },
  chaos: {
    icon: Ghost,
    bgGradient: "from-purple-500/35 via-violet-950/70 to-stone-950",
    border: "border-purple-400/60",
    ring: "ring-purple-400/55",
    iconColor: "text-purple-200",
    glow: "shadow-[0_0_14px_rgba(168,85,247,0.28)]",
    attrLabel: "INT",
    attrBadgeClass: "bg-purple-950/90 text-purple-300 border-purple-500/40",
  },
  physical: {
    icon: Sword,
    bgGradient: "from-red-500/35 via-red-950/70 to-stone-950",
    border: "border-red-500/55",
    ring: "ring-red-400/50",
    iconColor: "text-red-300",
    glow: "shadow-[0_0_14px_rgba(239,68,68,0.24)]",
    attrLabel: "STR",
    attrBadgeClass: "bg-red-950/90 text-red-300 border-red-500/40",
  },
  projectile: {
    icon: Crosshair,
    bgGradient: "from-emerald-400/30 via-green-950/65 to-stone-950",
    border: "border-emerald-400/55",
    ring: "ring-emerald-300/50",
    iconColor: "text-emerald-200",
    glow: "shadow-[0_0_14px_rgba(52,211,153,0.22)]",
    attrLabel: "DEX",
    attrBadgeClass: "bg-emerald-950/90 text-emerald-300 border-emerald-500/40",
  },
  speed: {
    icon: Wind,
    bgGradient: "from-blue-400/35 via-indigo-950/70 to-stone-950",
    border: "border-blue-400/55",
    ring: "ring-blue-300/50",
    iconColor: "text-blue-200",
    glow: "shadow-[0_0_14px_rgba(96,165,250,0.24)]",
    attrLabel: "DEX",
    attrBadgeClass: "bg-emerald-950/90 text-emerald-300 border-emerald-500/40",
  },
  defense: {
    icon: Shield,
    bgGradient: "from-amber-500/30 via-stone-800/80 to-stone-950",
    border: "border-amber-400/55",
    ring: "ring-amber-300/50",
    iconColor: "text-amber-200",
    glow: "shadow-[0_0_12px_rgba(245,158,11,0.22)]",
    attrLabel: "STR",
    attrBadgeClass: "bg-red-950/90 text-red-300 border-red-500/40",
  },
  life: {
    icon: Heart,
    bgGradient: "from-rose-500/35 via-red-950/70 to-stone-950",
    border: "border-rose-400/55",
    ring: "ring-rose-300/50",
    iconColor: "text-rose-200",
    glow: "shadow-[0_0_12px_rgba(244,63,94,0.24)]",
    attrLabel: "STR",
    attrBadgeClass: "bg-red-950/90 text-red-300 border-red-500/40",
  },
  spirit: {
    icon: Sparkles,
    bgGradient: "from-amber-400/35 via-amber-950/65 to-stone-950",
    border: "border-amber-400/60",
    ring: "ring-amber-300/55",
    iconColor: "text-amber-200",
    glow: "shadow-[0_0_14px_rgba(251,191,36,0.26)]",
    attrLabel: "SPI",
    attrBadgeClass: "bg-amber-950/90 text-amber-300 border-amber-500/40",
  },
  arcane: {
    icon: Gauge,
    bgGradient: "from-indigo-400/35 via-indigo-950/70 to-stone-950",
    border: "border-indigo-400/55",
    ring: "ring-indigo-300/50",
    iconColor: "text-indigo-200",
    glow: "shadow-[0_0_12px_rgba(129,140,248,0.24)]",
    attrLabel: "INT",
    attrBadgeClass: "bg-indigo-950/90 text-indigo-300 border-indigo-500/40",
  },
  aoe: {
    icon: Bomb,
    bgGradient: "from-sky-500/30 via-indigo-950/70 to-stone-950",
    border: "border-sky-400/55",
    ring: "ring-sky-300/50",
    iconColor: "text-sky-200",
    glow: "shadow-[0_0_12px_rgba(56,189,248,0.22)]",
    attrLabel: "INT",
    attrBadgeClass: "bg-sky-950/90 text-sky-300 border-sky-500/40",
  },
  echo: {
    icon: Repeat,
    bgGradient: "from-teal-400/30 via-slate-900/75 to-stone-950",
    border: "border-teal-400/55",
    ring: "ring-teal-300/50",
    iconColor: "text-teal-200",
    glow: "shadow-[0_0_12px_rgba(45,212,191,0.22)]",
    attrLabel: "DEX",
    attrBadgeClass: "bg-teal-950/90 text-teal-300 border-teal-500/40",
  },
  defaultActive: {
    icon: Target,
    bgGradient: "from-amber-400/30 via-stone-800/80 to-stone-950",
    border: "border-amber-400/55",
    ring: "ring-amber-300/50",
    iconColor: "text-amber-200",
    glow: "shadow-[0_0_12px_rgba(245,158,11,0.22)]",
    attrLabel: "GEN",
    attrBadgeClass: "bg-stone-800 text-stone-300 border-stone-600/50",
  },
  defaultSupport: {
    icon: Link2,
    bgGradient: "from-slate-500/25 via-slate-900/80 to-stone-950",
    border: "border-slate-500/50",
    ring: "ring-slate-400/40",
    iconColor: "text-slate-200",
    glow: "",
    attrLabel: "GEN",
    attrBadgeClass: "bg-stone-800 text-stone-300 border-stone-600/50",
  },
} satisfies Record<string, GemVisualTheme>;

export function getGemTheme(gem: Pick<GemEntry, "name" | "gemId" | "isSupport">): GemVisualTheme {
  const s = `${gem.name} ${gem.gemId}`.toLowerCase();

  // Curses & Debuffs
  if (
    s.includes("curse") ||
    s.includes("vulnerability") ||
    s.includes("despair") ||
    s.includes("flammability") ||
    s.includes("hypothermia") ||
    s.includes("conductivity") ||
    s.includes("enfeeble") ||
    s.includes("temporal chains") ||
    s.includes("cursed ground")
  ) {
    return THEMES.curse;
  }

  // Minions / Undead / Offerings / Spectres
  if (
    s.includes("minion") ||
    s.includes("spectre") ||
    s.includes("skeleton") ||
    s.includes("skeletal") ||
    s.includes("zombie") ||
    s.includes("unearth") ||
    s.includes("offering") ||
    s.includes("feeding frenzy") ||
    s.includes("swarm") ||
    s.includes("meat shield") ||
    s.includes("danse macabre") ||
    s.includes("sacrificial lamb") ||
    s.includes("detonate dead") ||
    s.includes("bonestorm") ||
    s.includes("demon magus") ||
    s.includes("elemental army") ||
    s.includes("necrom")
  ) {
    if (s.includes("storm mage") || s.includes("lightning")) return THEMES.lightning;
    if (s.includes("meat shield") || s.includes("rage")) return THEMES.fire;
    if (s.includes("feeding frenzy")) return THEMES.lightning;
    return THEMES.minion;
  }

  // Lightning
  if (
    s.includes("lightning") ||
    s.includes("thunder") ||
    s.includes("shock") ||
    s.includes("storm") ||
    s.includes("spark") ||
    s.includes("arc") ||
    s.includes("conduction") ||
    s.includes("overcharge") ||
    s.includes("innervate") ||
    s.includes("electroc") ||
    s.includes("herald of thunder")
  ) {
    return THEMES.lightning;
  }

  // Fire
  if (
    s.includes("fire") ||
    s.includes("flame") ||
    s.includes("ignite") ||
    s.includes("burn") ||
    s.includes("smelting") ||
    s.includes("rage") ||
    s.includes("solar") ||
    s.includes("ember") ||
    s.includes("magma") ||
    s.includes("meteor") ||
    s.includes("herald of ash") ||
    s.includes("infernal")
  ) {
    return THEMES.fire;
  }

  // Cold
  if (
    s.includes("cold") ||
    s.includes("ice") ||
    s.includes("frost") ||
    s.includes("freeze") ||
    s.includes("chill") ||
    s.includes("comet") ||
    s.includes("herald of ice")
  ) {
    return THEMES.cold;
  }

  // Chaos / Poison
  if (
    s.includes("chaos") ||
    s.includes("poison") ||
    s.includes("blight") ||
    s.includes("essence drain") ||
    s.includes("contagion") ||
    s.includes("wither") ||
    s.includes("profane")
  ) {
    return THEMES.chaos;
  }

  // Physical / Heavy / Melee
  if (
    s.includes("brutality") ||
    s.includes("heavy swing") ||
    s.includes("heft") ||
    s.includes("bleed") ||
    s.includes("slams") ||
    s.includes("strike") ||
    s.includes("sunder") ||
    s.includes("physical") ||
    s.includes("melee") ||
    s.includes("martial")
  ) {
    return THEMES.physical;
  }

  // Projectile / Bow
  if (
    s.includes("scattershot") ||
    s.includes("arrow") ||
    s.includes("projectile") ||
    s.includes("chain") ||
    s.includes("fork") ||
    s.includes("pierce") ||
    s.includes("bow") ||
    s.includes("crossbow") ||
    s.includes("bolt")
  ) {
    return THEMES.projectile;
  }

  // Cooldown / Speed / Second Wind / Tempo
  if (
    s.includes("tempo") ||
    s.includes("second wind") ||
    s.includes("ingenuity") ||
    s.includes("haste") ||
    s.includes("rapid") ||
    s.includes("fast") ||
    s.includes("wind dancer") ||
    s.includes("ghost dance") ||
    s.includes("blink")
  ) {
    return THEMES.speed;
  }

  // Area / Penetration
  if (
    s.includes("magnified") ||
    s.includes("concentrated") ||
    s.includes("penetration") ||
    s.includes("area") ||
    s.includes("expanse") ||
    s.includes("echo")
  ) {
    return THEMES.aoe;
  }

  // Efficiency / Inspiration / Mana / Convalescence
  if (
    s.includes("inspiration") ||
    s.includes("efficiency") ||
    s.includes("arcane") ||
    s.includes("convalescence") ||
    s.includes("mana") ||
    s.includes("clarity") ||
    s.includes("energy shield")
  ) {
    return THEMES.arcane;
  }

  // Life / Recovery
  if (s.includes("life") || s.includes("vital") || s.includes("leech") || s.includes("regen")) {
    return THEMES.life;
  }

  // Spirit / Buffs
  if (s.includes("spirit") || s.includes("aura") || s.includes("herald") || s.includes("blessing")) {
    return THEMES.spirit;
  }

  // Shield / Guard
  if (s.includes("shield") || s.includes("armour") || s.includes("guard") || s.includes("block")) {
    return THEMES.defense;
  }

  if (s.includes("repeat") || s.includes("multistrike") || s.includes("unleash")) {
    return THEMES.echo;
  }

  return gem.isSupport ? THEMES.defaultSupport : THEMES.defaultActive;
}

export function extractGemTier(name: string): string | null {
  const m = name.match(/\b(II|III|IV|V)$/);
  return m ? m[1] : null;
}

export function GemIconTile({
  gem,
  size = "md",
  iconSrc,
}: {
  gem: Pick<GemEntry, "name" | "gemId" | "isSupport">;
  size?: "sm" | "md" | "lg";
  iconSrc?: string;
}) {
  const theme = getGemTheme(gem);
  const Icon = theme.icon;
  const tier = extractGemTier(gem.name);

  const boxCls =
    size === "lg"
      ? "h-11 w-11 rounded-lg"
      : size === "md"
      ? "h-9 w-9 rounded-lg"
      : "h-7 w-7 rounded-md";
  const iconCls =
    size === "lg" ? "h-5 w-5" : size === "md" ? "h-4 w-4" : "h-3.5 w-3.5";

  return (
    <div
      className={`relative flex shrink-0 items-center justify-center overflow-hidden border bg-gradient-to-br ${boxCls} ${theme.bgGradient} ${theme.border} ${theme.glow}`}
    >
      {iconSrc ? (
        <img
          src={iconSrc}
          alt={gem.name}
          className="h-full w-full object-cover"
          draggable={false}
        />
      ) : (
        <Icon className={`${iconCls} ${theme.iconColor} drop-shadow`} />
      )}
      <div className="pointer-events-none absolute inset-[1px] rounded-[inherit] border border-white/10" />
      {tier && (
        <span className="absolute bottom-0 right-0 rounded-tl border-l border-t border-stone-600/80 bg-stone-950/95 px-1 text-[8px] font-bold leading-tight text-amber-200 shadow">
          {tier}
        </span>
      )}
    </div>
  );
}

export function GemSocketCircle({
  gem,
  primary = false,
  iconSrc,
}: {
  gem?: Pick<GemEntry, "name" | "gemId" | "isSupport"> | null;
  primary?: boolean;
  iconSrc?: string;
}) {
  const sizeCls = primary ? "h-10 w-10" : "h-7 w-7";
  const iconCls = primary ? "h-4 w-4" : "h-3 w-3";

  if (!gem) {
    return (
      <div
        title="Empty support socket"
        className={`${sizeCls} shrink-0 rounded-full border-2 border-stone-700/80 bg-stone-950/90 shadow-inner`}
      />
    );
  }

  const theme = getGemTheme(gem);
  const Icon = theme.icon;

  return (
    <div
      title={gem.name}
      className={`relative flex shrink-0 items-center justify-center overflow-hidden rounded-full border-2 bg-gradient-to-br ring-1 ${sizeCls} ${theme.bgGradient} ${theme.border} ${theme.ring} ${theme.glow}`}
    >
      {iconSrc ? (
        <img
          src={iconSrc}
          alt={gem.name}
          className="h-full w-full object-cover"
          draggable={false}
        />
      ) : (
        <Icon className={`${iconCls} ${theme.iconColor} drop-shadow`} />
      )}
    </div>
  );
}

export function GemActivityIcon({ className }: { className?: string }) {
  return <Activity className={className} />;
}
