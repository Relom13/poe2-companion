# PoE 2 Companion

A lightweight, modular, **Zero-Ban** desktop and overlay companion for **Path of Exile 2**, built with **Tauri v2 (Rust + React 19 + TypeScript + Tailwind CSS)**.

> **Legal Notice:** This product isn't affiliated with or endorsed by Grinding Gear Games in any way.

---

## Zero-Ban Design (Strict GGG ToS Compliance)

This companion treats the PoE 2 client as a completely isolated black box:

- **Zero memory or process access** (`OpenProcess`, `ReadProcessMemory`, DLL injection, DirectX/Vulkan hooks are strictly forbidden).
- **Zero simulated keyboard or mouse input** (no `SendInput`, no synthetic `Ctrl+C`, no chat macros, no `WH_KEYBOARD_LL` / `WH_MOUSE_LL` hooks).
- **Zero screen capture, pixel reading, or OCR.**
- **Zero `POESESSID` or web scraping.** Only the official public PoE 2 Trade API (`/api/trade2/*`) and public market snapshots (`poe2scout`) are used, with an honest `User-Agent`, dynamic `X-Rate-Limit-*` header parsing, disk caching, and an automatic circuit breaker.
- **Passive clipboard inspection:** Hover over an item in PoE 2 and press native **`Ctrl+Alt+C`** (recommended, includes Prefix/Suffix & Tiers) or **`Ctrl+C`**. Local analysis is 100% offline and instant. Online price checks only run when you explicitly click **Search Official Trade**.
- **Automated enforcement:** `src-tauri/tests/zero_ban_audit.rs` scans `Cargo.toml`, `Cargo.lock`, and all Rust source files to fail tests if any forbidden crate or Win32 symbol ever enters the repository.

---

## Dual Display Modes

1. **Desktop Mode (Second Monitor):** Full dashboard with Price Checker, Stash Valuator, Crafting Assistant, Build Guide, persistent Item History, and Settings.
2. **Overlay Mode (In-Game Popup):** Frameless, transparent, always-on-top card toggled via the OS global hotkey (`Alt+Q` by default, configurable in Settings). Displays compact pricing, base/corruption/craft cards, and an interactive Stash Pick List without stealing focus when an item is copied.

---

## Implemented Modules

### 1. Price Checker
- **Offline PoE 2 English Item Parser:** Supports both `Ctrl+C` and `Ctrl+Alt+C` advanced descriptions (prefixes, suffixes, tiers, fractured/desecrated/corrupted flags, quality, sockets, defences, DPS).
- **Smart Archetype & Filter Planner:** Automatically detects item archetypes, builds weighted Trade2 queries, and scores returned listings locally by roll similarity.
- **Live Currency Rates & Economy Snapshot:** Periodically syncs public Exalted/Divine/Chaos/Omen/Essence/Rune rates from `poe2scout` (never hitting GGG Trade API in the background) with manual override support.
- **Base & Corruption Advisors:** Flags high-value crafting bases (e.g., high `ilvl` / fractured / extra sockets) and corrupted unique jackpots.

### 2. Stash Valuator
- **Public Stash Valuation:** Evaluates public stash tabs with table and stash-grid views, offline triage, and live market pricing.
- **Bidirectional Price Sync:** Manual price checks from the Price Checker or Overlay automatically sync back into matching Stash Valuator entries.
- **Persistent Snapshots & Overlay Pick List:** Saves stash valuation state locally across restarts and sends prioritized sell lists directly to the Overlay.

### 3. Crafting Assistant
- **Mod Pool & `ilvl` Breakpoints:** Offline mod pool covering 17 PoE 2 equipment & jewel classes with prefix/suffix weights, tier ranges, and missing `ilvl` breakpoint alerts.
- **Live-Priced Recommendations & Route Planner:** Plans step-by-step crafting routes using PoE 2 currency, Essences, Greater/Perfect Orbs, Ritual Omens, and Desecrated Bones, priced against live market data.
- **Interactive Crafting Simulator & Monte Carlo:** Test individual crafting actions step-by-step or run Monte Carlo simulations to estimate expected attempts, success rate, and cost distribution.
- **Endgame Polish & Craft vs. Buy:** Recommends Catalysts, Runes/Soul Cores, and Vaal Orb risk/reward, and compares expected craft cost against live Trade2 finished-item listings.
- **Overlay Crafting Card:** Compact in-game crafting guidance right inside the Overlay popup.

### 4. Persistent Item History
- Automatically saves up to 25 recently copied items to disk (`item_history.json`) so your inspection history persists across restarts, with one-click re-inspection or jump to Crafting.

---

## Roadmap

- **Phase 1 (Completed):** Core Tauri v2 dual-window app, automated Zero-Ban audit, passive clipboard listener, PoE 2 English item parser, dynamic Trade2 API client with rate-limiter & disk cache, Price Checker, Stash Valuator, and persistent Item History.
- **Phase 2 (Completed):** Full PoE 2 Crafting Assistant (17-class mod pool, `ilvl` breakpoints, Route Planner, Interactive Simulator, Monte Carlo, Endgame Polish, Craft vs. Buy, and Overlay Crafting Card).
- **Phase 3 (Next):** **Build & Leveling Guide** — Offline Path of Building 2 (`PoB2`) build code decoder (`URL-safe Base64 -> Zlib -> XML`) for leveling trees, notable passives, and gem setups in Dashboard + Overlay, plus optional shared read-only `Client.txt` zone tracking.

---

## Development

### Prerequisites
- Node.js 20+ and npm
- Rust stable (`rustup`)
- Microsoft Visual C++ Build Tools (Windows)

### Commands

```powershell
# Install frontend dependencies
npm install

# Run the automated Zero-Ban audit
cargo test --manifest-path src-tauri/Cargo.toml --test zero_ban_audit

# Run all Rust unit tests (parser, history, rate-limiter, valuation, crafting, audit)
cargo test --manifest-path src-tauri/Cargo.toml

# Typecheck and build the frontend
npx tsc --noEmit
npm run build

# Run the companion in dev mode
npm run tauri dev
```
