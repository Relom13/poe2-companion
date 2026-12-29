import { useEffect, useState } from "react";
import { api } from "../../../core/bridge/tauriBridge";
import type { SkillSet } from "../../../core/types";
import { gemIconMemoryCache, mergeGemIconCache } from "../components/iconCache";

/**
 * Lazily fetches & disk-caches real gem icons from poe2db.tw in small parallel batches
 * so icons stream into the UI immediately instead of blocking on all gems at once.
 */
export function useGemIconStream(activeSkillSet: SkillSet | null): Record<string, string> {
  const [gemIcons, setGemIcons] = useState<Record<string, string>>(() => ({
    ...gemIconMemoryCache,
  }));

  useEffect(() => {
    if (!activeSkillSet) return;
    const uniqueNames = Array.from(
      new Set(activeSkillSet.groups.flatMap((g) => g.gems.map((gem) => gem.name)))
    ).filter((name) => name && !gemIconMemoryCache[name]);
    if (uniqueNames.length === 0) return;

    let cancelled = false;
    const BATCH_SIZE = 6;
    const batches: string[][] = [];
    for (let i = 0; i < uniqueNames.length; i += BATCH_SIZE) {
      batches.push(uniqueNames.slice(i, i + BATCH_SIZE));
    }

    (async () => {
      await Promise.all(
        batches.map(async (batch) => {
          try {
            const resolved = await api.resolveGemIcons(batch);
            if (!cancelled && Object.keys(resolved).length > 0) {
              setGemIcons(mergeGemIconCache(resolved));
            }
          } catch {
            // Silently fall back to themed vector icons when offline.
          }
        })
      );
    })();

    return () => {
      cancelled = true;
    };
  }, [activeSkillSet]);

  return gemIcons;
}
