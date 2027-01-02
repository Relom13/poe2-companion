import { useEffect, useState } from "react";
import {
  AlertTriangle,
  Coins,
  FlaskConical,
  RotateCcw,
  Skull,
  Sparkles,
  Undo2,
} from "lucide-react";
import { api } from "../../../core/bridge/tauriBridge";
import type { CraftSimStepOutcome, ParsedItem } from "../../../core/types";

interface Props {
  baseItem: ParsedItem;
  league: string;
  canCraft: boolean;
  quickAction?: {
    nonce: number;
    actionId: string;
    essenceName?: string | null;
  } | null;
}

interface SimSnapshot {
  item: ParsedItem;
  totalCostExalted: number;
  totalCostLabel: string;
  outcome?: CraftSimStepOutcome;
}

const ESSENCE_TAGS = [
  "Speed",
  "the Body",
  "Enhancement",
  "Sorcery",
  "Torment",
  "Electricity",
  "Flames",
  "Ice",
  "Ruin",
  "the Infinite",
  "Battle",
  "Seeking",
  "the Mind",
];

export function CraftingSimulatorView({
  baseItem,
  league,
  canCraft,
  quickAction,
}: Props) {
  const [snapshots, setSnapshots] = useState<SimSnapshot[]>([
    { item: baseItem, totalCostExalted: 0, totalCostLabel: "0 Exalted" },
  ]);
  const [selectedEssenceTag, setSelectedEssenceTag] = useState("Speed");
  const [busy, setBusy] = useState(false);
  const [simError, setSimError] = useState<string | null>(null);

  useEffect(() => {
    setSnapshots([{ item: baseItem, totalCostExalted: 0, totalCostLabel: "0 Exalted" }]);
    setSimError(null);
  }, [baseItem]);

  useEffect(() => {
    if (!quickAction || !canCraft) return;
    let cancelled = false;
    setBusy(true);
    setSimError(null);
    api
      .simulateCraftStep({
        item: baseItem,
        league,
        action: {
          actionId: quickAction.actionId,
          essenceName: quickAction.essenceName ?? undefined,
        },
        stepIndex: 1,
        previousTotalCostExalted: 0,
      })
      .then((res) => {
        if (cancelled) return;
        setSnapshots([
          { item: baseItem, totalCostExalted: 0, totalCostLabel: "0 Exalted" },
          {
            item: res.updatedItem,
            totalCostExalted: res.totalCostExalted,
            totalCostLabel: res.totalCostLabel,
            outcome: res.outcome,
          },
        ]);
      })
      .catch((err) => {
        if (!cancelled) setSimError(String(err));
      })
      .finally(() => {
        if (!cancelled) setBusy(false);
      });
    return () => {
      cancelled = true;
    };
  }, [quickAction, baseItem, league, canCraft]);

  const current = snapshots[snapshots.length - 1];
  const simItem = current.item;
  const stepCount = snapshots.length - 1;

  const isNormal = simItem.rarity === "normal";
  const isMagic = simItem.rarity === "magic";
  const isRare = simItem.rarity === "rare";
  const openP = simItem.openPrefixes ?? (isNormal ? 3 : isMagic ? 1 : 0);
  const openS = simItem.openSuffixes ?? (isNormal ? 3 : isMagic ? 1 : 0);
  const hasDesecrated = simItem.modifiers.some((m) => m.kind === "desecrated");
  const visibleMods = simItem.modifiers.filter(
    (m) => m.kind !== "implicit" && m.kind !== "enchant" && m.kind !== "rune"
  );

  const runAction = async (actionId: string, essenceName?: string) => {
    if (!canCraft || busy) return;
    setBusy(true);
    setSimError(null);
    try {
      const res = await api.simulateCraftStep({
        item: simItem,
        league,
        action: { actionId, essenceName },
        stepIndex: stepCount + 1,
        previousTotalCostExalted: current.totalCostExalted,
      });
      setSnapshots((prev) => [
        ...prev,
        {
          item: res.updatedItem,
          totalCostExalted: res.totalCostExalted,
          totalCostLabel: res.totalCostLabel,
          outcome: res.outcome,
        },
      ]);
    } catch (err) {
      setSimError(String(err));
    } finally {
      setBusy(false);
    }
  };

  const handleUndo = () => {
    if (snapshots.length <= 1) return;
    setSnapshots((prev) => prev.slice(0, -1));
    setSimError(null);
  };

  const handleReset = () => {
    setSnapshots([{ item: baseItem, totalCostExalted: 0, totalCostLabel: "0 Exalted" }]);
    setSimError(null);
  };

  return (
    <div className="space-y-3">
      {/* Header & Spend Ledger */}
      <div className="flex flex-wrap items-center justify-between gap-2 rounded-xl border border-stone-800 bg-stone-900/70 p-3.5">
        <div className="flex items-center gap-2.5">
          <div className="flex h-8 w-8 items-center justify-center rounded-lg border border-indigo-500/40 bg-indigo-500/15">
            <FlaskConical className="h-4 w-4 text-indigo-300" />
          </div>
          <div>
            <h3 className="text-xs font-bold uppercase tracking-wider text-stone-100">
              Interactive Multi-Step Simulator
            </h3>
            <p className="text-[11px] text-stone-400">
              Test chained crafts on a safe virtual copy — never alters your real item.
            </p>
          </div>
        </div>

        <div className="flex flex-wrap items-center gap-2">
          <div className="rounded-lg border border-amber-500/30 bg-amber-950/30 px-2.5 py-1 text-right">
            <div className="flex items-center gap-1 text-[10px] uppercase text-stone-400">
              <Coins className="h-3 w-3 text-amber-400" />
              <span>Spent ({stepCount} steps)</span>
            </div>
            <div className="font-mono text-xs font-bold text-amber-300">
              {current.totalCostLabel}
            </div>
          </div>

          <button
            onClick={handleUndo}
            disabled={snapshots.length <= 1 || busy}
            className="inline-flex items-center gap-1 rounded-lg border border-stone-700 bg-stone-950 px-2.5 py-1.5 text-xs font-medium text-stone-200 hover:border-amber-500/50 disabled:opacity-40 cursor-pointer"
          >
            <Undo2 className="h-3.5 w-3.5" />
            <span>Undo</span>
          </button>

          <button
            onClick={handleReset}
            disabled={snapshots.length <= 1 || busy}
            className="inline-flex items-center gap-1 rounded-lg border border-stone-700 bg-stone-950 px-2.5 py-1.5 text-xs font-medium text-stone-200 hover:border-rose-500/50 disabled:opacity-40 cursor-pointer"
          >
            <RotateCcw className="h-3.5 w-3.5" />
            <span>Reset</span>
          </button>
        </div>
      </div>

      {simError && (
        <div className="flex items-center gap-2 rounded-lg border border-rose-500/40 bg-rose-950/40 px-3 py-2 text-xs text-rose-200">
          <AlertTriangle className="h-3.5 w-3.5 shrink-0 text-rose-400" />
          <span>{simError}</span>
        </div>
      )}

      {/* Virtual Item State */}
      <div className="rounded-xl border border-stone-800 bg-stone-950/80 p-3.5 space-y-2.5">
        <div className="flex flex-wrap items-center justify-between gap-2 border-b border-stone-800/80 pb-2">
          <div className="flex items-center gap-2">
            <span
              className={`rounded px-1.5 py-0.5 text-[10px] font-bold uppercase ${
                isRare
                  ? "bg-amber-500/20 text-amber-300"
                  : isMagic
                  ? "bg-sky-500/20 text-sky-300"
                  : "bg-stone-700 text-stone-200"
              }`}
            >
              {simItem.rarity}
            </span>
            <span className="text-xs font-bold text-stone-100">
              {simItem.name} ({simItem.baseType})
            </span>
            <span className="font-mono text-[10px] text-stone-400">
              iLvl {simItem.itemLevel ?? 82}
            </span>
          </div>
          <div className="font-mono text-[11px] text-stone-300">
            Open: <span className="text-sky-300">{openP}P</span> /{" "}
            <span className="text-violet-300">{openS}S</span>
          </div>
        </div>

        {visibleMods.length === 0 ? (
          <p className="text-xs text-stone-500">
            Clean base (0 affixes). Apply Transmutation, Essence, or Alchemy below.
          </p>
        ) : (
          <div className="grid grid-cols-1 gap-1.5 sm:grid-cols-2">
            {visibleMods.map((m) => (
              <div
                key={m.id}
                className={`flex items-center gap-1.5 rounded-lg border px-2.5 py-1.5 text-xs ${
                  m.kind === "desecrated"
                    ? "border-emerald-500/35 bg-emerald-950/25 text-emerald-200"
                    : m.isFractured
                    ? "border-amber-500/35 bg-amber-950/25 text-amber-200"
                    : "border-stone-800 bg-stone-900/60 text-stone-200"
                }`}
              >
                <span
                  className={`rounded px-1 py-0.5 text-[9px] font-bold uppercase ${
                    m.kind === "desecrated"
                      ? "bg-emerald-500/20 text-emerald-300"
                      : m.kind === "prefix"
                      ? "bg-sky-500/15 text-sky-300"
                      : m.kind === "suffix"
                      ? "bg-violet-500/15 text-violet-300"
                      : "bg-stone-700/40 text-stone-300"
                  }`}
                >
                  {m.kind === "prefix"
                    ? "P"
                    : m.kind === "suffix"
                    ? "S"
                    : m.kind === "desecrated"
                    ? "DES"
                    : "MOD"}
                </span>
                {m.tier != null && (
                  <span className="rounded bg-stone-800 px-1 py-0.5 font-mono text-[9px] font-bold text-stone-300">
                    T{m.tier}
                  </span>
                )}
                <span className="truncate">{m.text}</span>
              </div>
            ))}
          </div>
        )}
      </div>

      {/* Crafting Bench Controls */}
      <div className="rounded-xl border border-stone-800 bg-stone-900/50 p-3.5 space-y-3">
        {/* Normal / Magic Upgrades */}
        {(isNormal || isMagic) && (
          <div className="space-y-2">
            <div className="text-[10px] font-bold uppercase tracking-wider text-sky-300">
              Normal &amp; Magic Upgrades
            </div>
            <div className="flex flex-wrap gap-1.5">
              {isNormal && (
                <>
                  <SimButton label="Transmutation" disabled={busy || !canCraft} onClick={() => runAction("transmute")} />
                  <SimButton label="Alchemy (4 Mods)" disabled={busy || !canCraft} onClick={() => runAction("alchemy")} />
                </>
              )}
              {isMagic && (
                <>
                  <SimButton
                    label="Augmentation"
                    disabled={busy || !canCraft || (openP === 0 && openS === 0)}
                    onClick={() => runAction("augment")}
                  />
                  <SimButton label="Regal Orb (Keep Mods)" accent="emerald" disabled={busy || !canCraft} onClick={() => runAction("regal")} />
                  <SimButton label="Greater Regal (35+)" accent="amber" disabled={busy || !canCraft} onClick={() => runAction("greater_regal")} />
                  <SimButton label="Perfect Regal (50+)" accent="amber" disabled={busy || !canCraft} onClick={() => runAction("perfect_regal")} />
                  <SimButton
                    label="Alchemy (Wipe → 4 Mods)"
                    accent="rose"
                    disabled={busy || !canCraft}
                    onClick={() => runAction("alchemy")}
                  />
                </>
              )}
            </div>

            {/* Essence Picker (PoE 2 0.3.0+: Essences & Greater Essences apply to Magic → Rare) */}
            {isMagic && (
              <div className="flex flex-wrap items-center gap-2 pt-1">
                <select
                  value={selectedEssenceTag}
                  onChange={(e) => setSelectedEssenceTag(e.target.value)}
                  className="rounded-lg border border-stone-700 bg-stone-950 px-2 py-1 text-xs text-stone-200 focus:border-indigo-500 focus:outline-none"
                >
                  {ESSENCE_TAGS.map((tag) => (
                    <option key={tag} value={tag}>
                      Greater Essence of {tag}
                    </option>
                  ))}
                </select>
                <SimButton
                  label="Apply Essence"
                  accent="indigo"
                  disabled={busy || !canCraft}
                  onClick={() =>
                    runAction("essence", `Essence of ${selectedEssenceTag}`)
                  }
                />
                <SimButton
                  label="Apply Greater Essence"
                  accent="indigo"
                  disabled={busy || !canCraft}
                  onClick={() =>
                    runAction("greater_essence", `Greater Essence of ${selectedEssenceTag}`)
                  }
                />
              </div>
            )}
          </div>
        )}

        {/* Rare Additions */}
        {isRare && (
          <>
            <div className="space-y-1.5">
              <div className="text-[10px] font-bold uppercase tracking-wider text-emerald-300">
                Add Modifiers (Exalted &amp; Greater / Perfect Orbs)
              </div>
              <div className="flex flex-wrap gap-1.5">
                <SimButton label="Exalted Orb" disabled={busy || !canCraft || (openP === 0 && openS === 0)} onClick={() => runAction("exalt")} />
                <SimButton label="Greater Exalted (35+)" accent="amber" disabled={busy || !canCraft || (openP === 0 && openS === 0)} onClick={() => runAction("greater_exalt")} />
                <SimButton label="Perfect Exalted (50+)" accent="amber" disabled={busy || !canCraft || (openP === 0 && openS === 0)} onClick={() => runAction("perfect_exalt")} />
                <SimButton label="Sinistral Exalt (Prefix)" accent="sky" disabled={busy || !canCraft || openP === 0} onClick={() => runAction("omen_sinistral_exalt")} />
                <SimButton label="Dextral Exalt (Suffix)" accent="violet" disabled={busy || !canCraft || openS === 0} onClick={() => runAction("omen_dextral_exalt")} />
                <SimButton label="Greater Exaltation (2×)" accent="indigo" disabled={busy || !canCraft || openP + openS < 2} onClick={() => runAction("omen_greater_exalt")} />
              </div>
            </div>

            {/* Rare Replacements & Removals */}
            <div className="space-y-1.5 border-t border-stone-800/70 pt-2.5">
              <div className="text-[10px] font-bold uppercase tracking-wider text-rose-300">
                Replace &amp; Remove (Chaos, Whittling, Erasure &amp; Annulment)
              </div>
              <div className="flex flex-wrap gap-1.5">
                <SimButton label="Chaos Orb" disabled={busy || !canCraft} onClick={() => runAction("chaos")} />
                <SimButton label="Greater Chaos (35+)" accent="amber" disabled={busy || !canCraft} onClick={() => runAction("greater_chaos")} />
                <SimButton label="Perfect Chaos (50+)" accent="amber" disabled={busy || !canCraft} onClick={() => runAction("perfect_chaos")} />
                <SimButton label="Omen of Whittling" accent="amber" disabled={busy || !canCraft} onClick={() => runAction("omen_whittling")} />
                <SimButton label="Sinistral Erasure" accent="sky" disabled={busy || !canCraft} onClick={() => runAction("omen_sinistral_erasure")} />
                <SimButton label="Dextral Erasure" accent="violet" disabled={busy || !canCraft} onClick={() => runAction("omen_dextral_erasure")} />
                <SimButton label="Annulment" accent="rose" disabled={busy || !canCraft} onClick={() => runAction("annul")} />
                <SimButton label="Sinistral Annul" accent="rose" disabled={busy || !canCraft} onClick={() => runAction("omen_sinistral_annul")} />
                <SimButton label="Dextral Annul" accent="rose" disabled={busy || !canCraft} onClick={() => runAction("omen_dextral_annul")} />
                <SimButton
                  label="Fracturing Orb (≥4 mods)"
                  accent="amber"
                  disabled={busy || !canCraft || simItem.modifiers.some((m) => m.isFractured)}
                  onClick={() => runAction("fracturing_orb")}
                />
              </div>
              {/* Perfect Essence (PoE 2 0.3.0+ Rare replacement) */}
              <div className="flex flex-wrap items-center gap-2 pt-1">
                <select
                  value={selectedEssenceTag}
                  onChange={(e) => setSelectedEssenceTag(e.target.value)}
                  className="rounded-lg border border-stone-700 bg-stone-950 px-2 py-1 text-xs text-stone-200 focus:border-indigo-500 focus:outline-none"
                >
                  {ESSENCE_TAGS.map((tag) => (
                    <option key={tag} value={tag}>
                      Perfect Essence of {tag}
                    </option>
                  ))}
                </select>
                <SimButton
                  label="Apply Perfect Essence"
                  accent="indigo"
                  disabled={busy || !canCraft}
                  onClick={() =>
                    runAction("perfect_essence", `Perfect Essence of ${selectedEssenceTag}`)
                  }
                />
              </div>
            </div>

            {/* Abyssal / Desecration Crafting */}
            <div className="space-y-1.5 border-t border-stone-800/70 pt-2.5">
              <div className="flex items-center gap-1.5 text-[10px] font-bold uppercase tracking-wider text-emerald-400">
                <Skull className="h-3 w-3" />
                <span>Abyssal Desecration &amp; Omen of Light</span>
              </div>
              <div className="flex flex-wrap gap-1.5">
                <SimButton label="Desecrate (Bone)" accent="emerald" disabled={busy || !canCraft || hasDesecrated} onClick={() => runAction("desecrate")} />
                <SimButton label="Sinistral Necromancy (Prefix)" accent="emerald" disabled={busy || !canCraft || hasDesecrated} onClick={() => runAction("omen_sinistral_desecrate")} />
                <SimButton label="Dextral Necromancy (Suffix)" accent="emerald" disabled={busy || !canCraft || hasDesecrated} onClick={() => runAction("omen_dextral_desecrate")} />
                <SimButton label="Omen of Light (Strip Desecrated)" accent="amber" disabled={busy || !canCraft || !hasDesecrated} onClick={() => runAction("omen_light_annul")} />
              </div>
            </div>
          </>
        )}
      </div>

      {/* Crafting Log */}
      {snapshots.length > 1 && (
        <div className="rounded-xl border border-stone-800 bg-stone-900/40 p-3.5 space-y-2">
          <div className="flex items-center justify-between text-[10px] font-bold uppercase tracking-wider text-stone-400">
            <span className="flex items-center gap-1.5">
              <Sparkles className="h-3 w-3 text-amber-400" />
              Simulation History
            </span>
            <span>Newest first</span>
          </div>
          <div className="max-h-64 space-y-1.5 overflow-y-auto pr-1">
            {[...snapshots]
              .slice(1)
              .reverse()
              .map((snap) => {
                const out = snap.outcome!;
                return (
                  <div
                    key={out.stepIndex}
                    className="rounded-lg border border-stone-800/80 bg-stone-950/70 p-2.5 text-xs space-y-1"
                  >
                    <div className="flex items-center justify-between gap-2">
                      <span className="font-semibold text-stone-200">
                        #{out.stepIndex} · {out.actionLabel}
                      </span>
                      <span className="font-mono text-[11px] text-amber-300">
                        +{out.stepCostLabel}
                      </span>
                    </div>
                    {out.removedMods.map((r, i) => (
                      <div key={`r-${i}`} className="text-[11px] text-rose-300">
                        − Removed: {r}
                      </div>
                    ))}
                    {out.addedMods.map((a, i) => (
                      <div key={`a-${i}`} className="text-[11px] text-emerald-300">
                        + Added: {a}
                      </div>
                    ))}
                  </div>
                );
              })}
          </div>
        </div>
      )}
    </div>
  );
}

function SimButton({
  label,
  onClick,
  disabled,
  accent = "stone",
}: {
  label: string;
  onClick: () => void;
  disabled?: boolean;
  accent?: "stone" | "amber" | "sky" | "violet" | "indigo" | "emerald" | "rose";
}) {
  const styles: Record<typeof accent, string> = {
    stone: "border-stone-700 bg-stone-950 text-stone-200 hover:border-amber-500/50",
    amber: "border-amber-500/40 bg-amber-950/35 text-amber-200 hover:bg-amber-900/45",
    sky: "border-sky-500/40 bg-sky-950/35 text-sky-200 hover:bg-sky-900/45",
    violet: "border-violet-500/40 bg-violet-950/35 text-violet-200 hover:bg-violet-900/45",
    indigo: "border-indigo-500/40 bg-indigo-950/35 text-indigo-200 hover:bg-indigo-900/45",
    emerald: "border-emerald-500/40 bg-emerald-950/35 text-emerald-200 hover:bg-emerald-900/45",
    rose: "border-rose-500/40 bg-rose-950/35 text-rose-200 hover:bg-rose-900/45",
  };
  return (
    <button
      onClick={onClick}
      disabled={disabled}
      className={`rounded-lg border px-2.5 py-1.5 text-[11px] font-medium transition-colors disabled:opacity-35 disabled:cursor-not-allowed cursor-pointer ${styles[accent]}`}
    >
      {label}
    </button>
  );
}
