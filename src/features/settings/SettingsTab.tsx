import { useEffect, useState } from "react";
import { RefreshCw, ShieldCheck } from "lucide-react";
import type { AppConfig, CurrencyRates, DisplayMode } from "../../core/types";

interface Props {
  config: AppConfig;
  currencyRates: CurrencyRates | null;
  syncingRates: boolean;
  onConfigPatch: (patch: Partial<AppConfig>) => void;
  onRefreshRates: () => void;
  onSaveManualRates: (patch: Partial<CurrencyRates>) => void;
}

export function SettingsTab({
  config,
  currencyRates,
  syncingRates,
  onConfigPatch,
  onRefreshRates,
  onSaveManualRates,
}: Props) {
  const [shortcutDraft, setShortcutDraft] = useState(config.overlayShortcut);
  const [contactDraft, setContactDraft] = useState(config.contactInfo);
  const [oauthClientIdDraft, setOauthClientIdDraft] = useState(config.oauthClientId ?? "");

  useEffect(() => {
    setShortcutDraft(config.overlayShortcut);
  }, [config.overlayShortcut]);

  useEffect(() => {
    setContactDraft(config.contactInfo);
  }, [config.contactInfo]);

  useEffect(() => {
    setOauthClientIdDraft(config.oauthClientId ?? "");
  }, [config.oauthClientId]);

  return (
    <div className="mx-auto max-w-2xl space-y-5">
      <h2 className="text-base font-bold text-stone-100">Settings &amp; Safety</h2>

      <div className="space-y-4 rounded-xl border border-stone-800 bg-stone-900/50 p-4 text-xs">
        <div>
          <label className="block font-medium text-stone-300">Display Mode</label>
          <div className="mt-2 grid grid-cols-3 gap-2">
            {(["desktop", "overlay", "dual"] as DisplayMode[]).map((mode) => (
              <button
                key={mode}
                onClick={() => onConfigPatch({ displayMode: mode })}
                className={`rounded-lg border px-3 py-2 font-medium capitalize transition-colors cursor-pointer ${
                  config.displayMode === mode
                    ? "border-amber-500 bg-amber-950/50 text-amber-200"
                    : "border-stone-700 bg-stone-950 text-stone-400 hover:text-stone-200"
                }`}
              >
                {mode}
              </button>
            ))}
          </div>
        </div>

        <div>
          <label className="block font-medium text-stone-300">
            Global Overlay Hotkey (uses Win32 RegisterHotKey)
          </label>
          <input
            type="text"
            value={shortcutDraft}
            onChange={(e) => setShortcutDraft(e.target.value)}
            onBlur={() => {
              const val = shortcutDraft.trim();
              if (val && val !== config.overlayShortcut) {
                onConfigPatch({ overlayShortcut: val });
              } else {
                setShortcutDraft(config.overlayShortcut);
              }
            }}
            className="mt-1.5 w-48 rounded-lg border border-stone-700 bg-stone-950 px-3 py-1.5 font-mono text-stone-100 focus:border-amber-500 focus:outline-none"
          />
          <p className="mt-1 text-[10px] text-stone-500">
            Example: Alt+Q, F9, Control+Shift+O. Applies when leaving the field.
          </p>
        </div>

        <label className="flex items-center justify-between gap-4 cursor-pointer">
          <div>
            <div className="font-medium text-stone-300">Passive Clipboard Listener</div>
            <div className="text-[10px] text-stone-500">
              Reads PoE 2 item text after native Ctrl+C / Ctrl+Alt+C. Ignores all other text.
            </div>
          </div>
          <input
            type="checkbox"
            checked={config.clipboardEnabled}
            onChange={(e) => onConfigPatch({ clipboardEnabled: e.target.checked })}
            className="h-4 w-4 accent-amber-500"
          />
        </label>

        <label className="flex items-center justify-between gap-4 cursor-pointer">
          <div>
            <div className="font-medium text-stone-300">Auto-show Overlay on Item Copy</div>
            <div className="text-[10px] text-stone-500">
              Appears without stealing focus in Dual or Overlay mode.
            </div>
          </div>
          <input
            type="checkbox"
            checked={config.autoShowOverlayOnCopy}
            onChange={(e) =>
              onConfigPatch({ autoShowOverlayOnCopy: e.target.checked })
            }
            className="h-4 w-4 accent-amber-500"
          />
        </label>

        <label className="flex items-center justify-between gap-4 cursor-pointer">
          <div>
            <div className="font-medium text-stone-300">Minimize to System Tray on Close</div>
            <div className="text-[10px] text-stone-500">
              Keeps the companion running in the tray in Dual or Overlay mode when closing the dashboard.
            </div>
          </div>
          <input
            type="checkbox"
            checked={config.minimizeToTray ?? true}
            onChange={(e) =>
              onConfigPatch({ minimizeToTray: e.target.checked })
            }
            className="h-4 w-4 accent-amber-500"
          />
        </label>

        <label className="flex items-center justify-between gap-4 cursor-pointer">
          <div>
            <div className="font-medium text-stone-300">
              Pin Overlay (Stay Visible When Clicking Outside)
            </div>
            <div className="text-[10px] text-stone-500">
              When disabled, clicking outside the overlay automatically hides it.
            </div>
          </div>
          <input
            type="checkbox"
            checked={config.overlayPinned ?? true}
            onChange={(e) =>
              onConfigPatch({ overlayPinned: e.target.checked })
            }
            className="h-4 w-4 accent-amber-500"
          />
        </label>

        <label className="flex items-center justify-between gap-4 cursor-pointer">
          <div>
            <div className="font-medium text-stone-300">Auto-show Overlay on Trade Whisper</div>
            <div className="text-[10px] text-stone-500">
              Defaults to off so incoming whispers only appear when you open the Overlay.
            </div>
          </div>
          <input
            type="checkbox"
            checked={config.autoShowOverlayOnWhisper ?? false}
            onChange={(e) =>
              onConfigPatch({ autoShowOverlayOnWhisper: e.target.checked })
            }
            className="h-4 w-4 accent-amber-500"
          />
        </label>

        <div>
          <label className="block font-medium text-stone-300">
            API Contact (Honest User-Agent Header)
          </label>
          <input
            type="text"
            value={contactDraft}
            onChange={(e) => setContactDraft(e.target.value)}
            onBlur={() => {
              const val = contactDraft.trim();
              if (val !== config.contactInfo) {
                onConfigPatch({ contactInfo: val });
              } else {
                setContactDraft(config.contactInfo);
              }
            }}
            className="mt-1.5 w-full rounded-lg border border-stone-700 bg-stone-950 px-3 py-1.5 font-mono text-stone-200 focus:border-amber-500 focus:outline-none"
          />
        </div>

        <div>
          <label className="block font-medium text-stone-300">
            GGG OAuth 2.1 Client ID (Optional)
          </label>
          <input
            type="text"
            placeholder="Leave empty for public-only mode"
            value={oauthClientIdDraft}
            onChange={(e) => setOauthClientIdDraft(e.target.value)}
            onBlur={() => {
              const val = oauthClientIdDraft.trim();
              if (val !== (config.oauthClientId ?? "")) {
                onConfigPatch({ oauthClientId: val });
              } else {
                setOauthClientIdDraft(config.oauthClientId ?? "");
              }
            }}
            className="mt-1.5 w-full rounded-lg border border-stone-700 bg-stone-950 px-3 py-1.5 font-mono text-stone-200 focus:border-amber-500 focus:outline-none"
          />
          <p className="mt-1 text-[10px] text-stone-500">
            Only used for official GGG OAuth 2.1 PKCE. POESESSID is never used, and Public Stash works without it.
          </p>
        </div>

        <div>
          <label className="block font-medium text-stone-300">
            Stash Valuator Stale Warning (hours)
          </label>
          <input
            type="number"
            min={1}
            max={720}
            step={1}
            defaultValue={config.stashStaleWarningHours ?? 6}
            key={`stale-${config.stashStaleWarningHours ?? 6}`}
            onBlur={(e) => {
              const val = Math.floor(Number(e.target.value));
              if (Number.isFinite(val) && val >= 1 && val !== (config.stashStaleWarningHours ?? 6)) {
                onConfigPatch({ stashStaleWarningHours: Math.min(720, val) });
              }
            }}
            className="mt-1.5 w-28 rounded-lg border border-stone-700 bg-stone-950 px-3 py-1.5 font-mono text-stone-100 focus:border-amber-500 focus:outline-none"
          />
          <p className="mt-1 text-[10px] text-stone-500">
            Saved stash valuations older than this many hours display a warning that prices may be outdated.
          </p>
        </div>
      </div>

      {currencyRates && (
        <div className="space-y-3 rounded-xl border border-stone-800 bg-stone-900/50 p-4 text-xs">
          <div className="flex flex-wrap items-center justify-between gap-2">
            <div>
              <div className="font-semibold text-stone-200">
                Economy Currency Exchange Rates (Exalted Base)
              </div>
              <div className="text-[10px] text-stone-500">
                Source: {currencyRates.source}
                {currencyRates.updatedAt
                  ? ` · Updated ${currencyRates.updatedAt.slice(0, 16).replace("T", " ")} UTC`
                  : ""}
              </div>
            </div>
            <button
              type="button"
              onClick={onRefreshRates}
              disabled={syncingRates}
              className="inline-flex items-center gap-1.5 rounded-lg border border-amber-500/40 bg-amber-950/40 px-2.5 py-1.5 text-[11px] font-medium text-amber-200 hover:bg-amber-900/50 disabled:opacity-50 cursor-pointer"
            >
              <RefreshCw className={`h-3 w-3 ${syncingRates ? "animate-spin" : ""}`} />
              <span>{syncingRates ? "Syncing..." : "Sync Live Rates"}</span>
            </button>
          </div>

          <div className="grid grid-cols-2 gap-3 sm:grid-cols-4">
            {(
              [
                { key: "divineToExalted", label: "1 Divine = Ex" },
                { key: "chaosToExalted", label: "1 Chaos = Ex" },
                { key: "vaalToExalted", label: "1 Vaal = Ex" },
                { key: "regalToExalted", label: "1 Regal = Ex" },
              ] as Array<{ key: keyof CurrencyRates; label: string }>
            ).map((field) => (
              <div key={field.key}>
                <label className="block text-[10px] text-stone-400">{field.label}</label>
                <input
                  type="number"
                  step="any"
                  defaultValue={currencyRates[field.key] as number}
                  key={`${field.key}-${currencyRates[field.key]}`}
                  onBlur={(e) => {
                    const num = Number(e.target.value);
                    if (Number.isFinite(num) && num > 0) {
                      onSaveManualRates({ [field.key]: num });
                    }
                  }}
                  className="mt-1 w-full rounded-lg border border-stone-700 bg-stone-950 px-2.5 py-1 font-mono text-stone-100 focus:border-amber-500 focus:outline-none"
                />
              </div>
            ))}
          </div>
        </div>
      )}

      <div className="rounded-xl border border-emerald-500/30 bg-emerald-950/20 p-4 text-xs text-emerald-100/90">
        <div className="flex items-center gap-2 font-semibold text-emerald-300">
          <ShieldCheck className="h-4 w-4" /> Zero-Ban Architecture Guarantees
        </div>
        <ul className="mt-2 list-disc space-y-1 pl-5 text-[11px] text-stone-300">
          <li>Zero memory reading, DLL injection, or DirectX/Vulkan hooks.</li>
          <li>Zero simulated keypresses, clicks, or low-level keyboard/mouse hooks.</li>
          <li>Zero screen capture, pixel reading, or OCR.</li>
          <li>No session cookies or scraping — strictly public official APIs with dynamic rate limiting.</li>
          <li>
            Verified continuously by <code className="text-emerald-300">zero_ban_audit.rs</code>.
          </li>
        </ul>
        <p className="mt-3 border-t border-emerald-500/20 pt-2 text-[10px] text-stone-400">
          This product isn&apos;t affiliated with or endorsed by Grinding Gear Games in any way.
        </p>
      </div>
    </div>
  );
}
