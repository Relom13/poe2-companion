// Module-level in-memory caches so switching tabs inside Build Guide renders
// already-resolved gem and item artwork instantaneously (0ms) without IPC delay.

export const gemIconMemoryCache: Record<string, string> = {};
export const itemIconMemoryCache: Record<string, string> = {};

export function mergeGemIconCache(entries: Record<string, string>): Record<string, string> {
  Object.assign(gemIconMemoryCache, entries);
  return { ...gemIconMemoryCache };
}

export function mergeItemIconCache(entries: Record<string, string>): Record<string, string> {
  Object.assign(itemIconMemoryCache, entries);
  return { ...itemIconMemoryCache };
}
