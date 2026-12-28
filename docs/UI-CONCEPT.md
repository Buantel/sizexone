# SizeXOne — UI Concept

> **Built in 0.1.0:** Home, Orbit, Diff, Cleanup Queue, search, both themes and the live scan counter. See the [screenshots in the README](../README.md#see-it).
>
> **Different from this concept, or not there yet:**
> - Home has no duplicates card, and file types are bars instead of a donut.
> - Orbit colors by type and age, not yet by change. It shows 5 levels, and the "smaller items" wedge can't be expanded.
> - Diff is a list without its own Orbit view or a minimum-size filter.
> - The queue only moves items to the Recycle Bin: no permanent delete, compression, grouping or risk badges.
> - The bar at the bottom isn't clickable, scanning shows counters instead of a growing Orbit, and there is no admin-scan choice.
> - Fonts are the Windows ones (Segoe UI, Cascadia Code). The accessibility checklist hasn't been audited.

## Direction: "Insights first, then Orbit"

TreeSize-style tools open on a **folder tree plus a grid** and leave the user to dig. SizeXOne is the opposite: it opens on **answers** and offers a **spatial, radial map** for exploring. There's no tree grid as the main view (a compact list exists inside the detail rail for people who want exact numbers).

Why this direction (compared with the alternatives we considered):
- **Spatial treemap only:** looks a lot like WinDirStat/SpaceSniffer and is hard to read for deep hierarchies.
- **Timeline only:** great for "what changed", but useless on the very first scan.
- **Insights + Orbit + Diff** covers the first scan (insights), exploring (Orbit) and repeat use (diff).

## Visual language

| Element | Choice |
|---|---|
| Mood | Calm, "geological strata" — deep slate background, warm mineral accents |
| Dark theme (default) | Background `#0F1419`, surface `#171E26`, text `#E6EDF3` |
| Light theme | Background `#F7F5F2` (warm paper), surface `#FFFFFF`, text `#1B232C` |
| Category colors | 8 hues checked for color-blind safety (video, images, audio, archives, apps, documents, code/dev, system), always paired with an icon and a label, never color alone |
| Type | Inter (UI), JetBrains Mono (paths and sizes), tabular numbers for all sizes |
| Shape | 12 px radius cards, soft depth, no heavy borders |
| Motion | 200–300 ms ease-out zoom on Orbit; respects "reduce motion" |

## Layout

```
┌───────────────────────────────────────────────────────────────────────┐
│ ◉ SizeXOne   [ C:  ▾ ]  [ Rescan ⟳ ]           Ctrl+K  ⌕   ☾   ⚙        │
├──────┬────────────────────────────────────────────────┬───────────────┤
│      │                                                │ DETAIL RAIL   │
│ ⌂    │                                                │               │
│ Home │              MAIN STAGE                        │ Selected item │
│      │   (Home cards  |  Orbit  |  Diff)              │ size, files,  │
│ ◎    │                                                │ modified      │
│ Orbit│                                                │ ───────────── │
│      │                                                │ Top children  │
│ ⇄    │                                                │ (compact list)│
│ Diff │                                                │ ───────────── │
│      │                                                │ Actions       │
│ ☰    │                                                │ [Open] [Bin]  │
│ Queue│                                                │ [Exclude]     │
├──────┴────────────────────────────────────────────────┴───────────────┤
│ ▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓░░░░  C:  412 GB used / 476 GB   · scanned 4 s ago   │
└───────────────────────────────────────────────────────────────────────┘
```

- **Left rail:** four destinations — Home, Orbit, Diff, Cleanup Queue.
- **Bottom "strata bar":** the whole volume as one stacked bar by category; always visible and clickable.
- **Cleanup Queue:** you *collect* items from any screen, then review and act once (like a shopping cart). This is safer than deleting item by item, and a feature TreeSize doesn't have.

## Screens

### 1. Home (Insights)
A responsive card grid; each card is one finding with one main action:

| Card | Example | Action |
|---|---|---|
| Reclaimable space | "~38.2 GB could be freed safely" | Review → opens the queue, pre-filled |
| Grew since last scan | "+6.1 GB · mostly `Downloads` and `AppData\Local\Docker`" | Open diff |
| Dev junk | "31 `node_modules` folders · 14.7 GB" | Add to queue |
| Duplicates | "2 340 duplicate files · 9.3 GB" (computed in the background) | Review groups |
| Large & old | "Files over 1 GB not touched in a year · 22 GB" | Review |
| File types | Donut + legend | Jump to the Orbit filtered by type |
| Biggest folders | Top 5 with inline bars | Open in Orbit |

### 2. Orbit (explorer)
- A **sunburst**: the center is the current folder, each ring is one level deeper (shows 4–6 levels), angle = size.
- Hover: tooltip with path, size and % of parent. Click: zoom in (animated). Center click / Backspace: zoom out. Breadcrumbs above.
- Color mode toggle: **by category** · **by age** (fresh → old) · **by change** (since last scan, green/red).
- Tiny segments are merged into an "other" wedge; double-click expands it.
- Keyboard: arrow keys move between rings and segments; Enter = zoom; `Q` = add to queue.

### 3. Diff
- Pick two scans (defaults: latest vs. previous). A ranked list of the biggest changes plus Orbit in "by change" mode.
- Filters: grew / shrank / new / deleted; minimum change size.

### 4. Cleanup Queue
- Grouped list (by insight source), total to reclaim, per-item risk badge (`safe` / `review` / `protected`).
- Action: **Move to Recycle Bin** (default), or delete permanently (needs a typed confirmation for more than 10 GB), or compress (NTFS).
- After the action: a summary with the space actually freed, logged in history.

## Onboarding (first run)
1. "Pick a drive" — drive cards with used/free.
2. "Fast scan needs admin rights once — why?" with an Allow (UAC) or "Scan without admin (slower)" choice.
3. Live scan: Orbit grows in real time while the counters tick up; the insight cards appear as each one is ready.

## Accessibility checklist
- Every chart has a list/table alternative (detail rail) and ARIA descriptions.
- Fully usable by keyboard; visible focus ring.
- WCAG AA contrast in both themes; patterns plus labels for category colors.
- Respects OS text scaling and reduced-motion settings.
