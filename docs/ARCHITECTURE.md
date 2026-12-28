# SizeXone — Architecture

> **This describes the target design.** Built so far: `sizexone-core` (which also holds the insights and diff code), `sizexone-scan` (folder walk only), `sizexone-store`, `sizexone-cli` and `apps/desktop`. Different from the design for now: history is one compressed `.sxsnap` file per scan with no SQLite, IPC types are written by hand in `apps/desktop/src/api.ts`, and the UI uses plain CSS and React state. The elevated helper and duplicates don't exist yet.

## 1. System overview

```
┌──────────────────────── User's PC (Windows) ────────────────────────┐
│                                                                     │
│  ┌─────────── SizeXone Desktop (Tauri 2) ────────────┐              │
│  │  WebView UI (React + TS)                          │              │
│  │   • Insights home  • Orbit explorer  • Diff view  │              │
│  │            ▲  invoke() / Channel<ScanEvent>       │              │
│  │            ▼                                      │              │
│  │  Rust backend                                     │              │
│  │   core · scan · insights  (sizexone-* crates)     │              │
│  │   store (SQLite + snapshot files)                 │              │
│  └───────────────▲───────────────────────────────────┘              │
│                  │ named pipe (local IPC, ACL-restricted)           │
│  ┌───────────────┴────────────────┐                                 │
│  │ sizexone-helper.exe (elevated) │  raw MFT / USN access only      │
│  └────────────────────────────────┘                                 │
└─────────────────────────────────────────────────────────────────────┘
```

Nothing leaves the PC. The app has no account, no telemetry and no network calls.

## 2. Repository layout

```
sizexone/
├─ crates/                     # Rust workspace
│  ├─ sizexone-core/             # tree model, aggregation, queries, insights, diff (no OS deps)
│  ├─ sizexone-scan/             # scanners: walker (all), mft and usn (Windows, planned)
│  ├─ sizexone-store/            # snapshot codec, scan history, settings
│  ├─ sizexone-helper/           # small elevated binary (MFT/USN over a named pipe), planned
│  └─ sizexone-cli/              # `sizexone scan C:\ --json` (dev and power users)
├─ apps/
│  └─ desktop/                 # Tauri 2 app (src-tauri + React frontend)
├─ docs/                       # ROADMAP, ARCHITECTURE, UI-CONCEPT, SECURITY, adr/
└─ tools/                      # demo data, click-through tests, bench fixtures
```

Tooling: Cargo workspace + pnpm workspace. Generating the TypeScript IPC types from Rust (`specta`/`tauri-specta`) is planned.

## 3. Desktop app

### 3.1 Tree model (`sizexone-core`)

The tree is stored as **flat arrays** (struct-of-arrays) indexed by a `NodeId(u32)` rather than as heap-allocated objects, so millions of nodes stay cache-friendly and compact:

```rust
pub struct Tree {
    parent:      Vec<NodeId>,
    first_child: Vec<NodeId>,
    next_sibling:Vec<NodeId>,
    name:        Vec<NameRef>,   // offset+len into a string arena (UTF-16→UTF-8)
    size_logical:Vec<u64>,       // aggregated up the tree after the scan
    size_alloc:  Vec<u64>,       // size on disk (cluster-rounded, compression-aware)
    file_count:  Vec<u32>,
    modified:    Vec<u32>,       // minutes since epoch, compact
    kind:        Vec<NodeKind>,  // dir/file/symlink/hardlink/reparse
    ext:         Vec<ExtId>,     // interned extension for type breakdown
}
```

- About 50–60 bytes per node, plus the name arena.
- **Hard links** are counted once (deduplicated by NTFS file reference); **reparse points / junctions** are not followed by default.
- Queries return **views**, never the whole tree: `children(node, sort, limit) -> Vec<NodeSummary>` with an aggregated "other N items" bucket. The Orbit renderer asks for the top 300–2 000 segments it can actually show at once.

### 3.2 Scanners (`sizexone-scan`)

| Scanner | When | How |
|---|---|---|
| **MFT** | NTFS volume + admin | `sizexone-helper` opens `\\.\C:` and reads `$MFT` records in large sequential chunks; parses `$FILE_NAME`, `$STANDARD_INFORMATION`, `$DATA` (resident and non-resident sizes, compressed/sparse); rebuilds paths from parent references. Parsing runs on a thread pool. |
| **USN refresh** | After an MFT scan | Reads the USN change journal since the last stored USN and applies only the changes → a near-instant re-scan. |
| **Walker** | Non-admin, ReFS/FAT/exFAT, network shares | Parallel work-stealing walk (rayon) using `FindFirstFileExW` with `FIND_FIRST_EX_LARGE_FETCH` + `FindExInfoBasic`; for SMB shares, more concurrency to hide network latency. |
| *(M7)* macOS | APFS/HFS+ | `getattrlistbulk`, with APFS clone awareness |
| *(M7)* Linux | ext4/btrfs/xfs | `statx` + parallel `getdents64` |

Every scanner produces the same `ScanEvent` stream (`Progress`, `PartialTree`, `Error{path, code}`, `Done`) so the UI can show live results while the scan runs.

**Elevation model:** the main app runs as a normal user. For a fast scan it starts `sizexone-helper.exe` with a UAC prompt. The helper only reads volume metadata and streams records back over a named pipe whose ACL allows only the current user's session. It accepts no file paths and performs no writes.

### 3.3 Insights (`sizexone-insights`)

| Insight | Method |
|---|---|
| Largest files/folders | Heap over the tree arrays |
| File types | Aggregation by `ExtId` → category (video, images, archives, installers, code, …) |
| Duplicates | Group by size → hash the first and last 64 KB → full BLAKE3 hash only for candidates; runs in the background, can be cancelled, with an I/O throttle |
| Stale files | Not modified (or accessed, if available) for N days, weighted by size |
| Dev junk | A built-in rule pack (`node_modules`, `target`, `.gradle`, `__pycache__`, `bin/obj`, Docker/WSL vhdx, browser caches, Windows Update cache, `%TEMP%`); user-editable TOML rules |
| Diff | Compares two snapshots by path hash → grew / shrank / new / deleted, ranked by absolute change |

### 3.4 Storage (`sizexone-store`)

- `%LOCALAPPDATA%\com.buantel.sizexone\sizexone.db` (SQLite, WAL): scan index, settings, exclusions, history metadata, action log (for undo hints).
- `%LOCALAPPDATA%\com.buantel.sizexone\snapshots\{scan_id}.qsnap`: a **columnar snapshot** (the tree arrays plus the name arena), zstd-compressed, with a header containing a version, volume serial and last USN.
- Retention: keep the last 10 snapshots per root by default, then thin to weekly and monthly ones.

### 3.5 Frontend (`apps/desktop/src`)

- React 19 + TypeScript + Vite, Tailwind with design tokens from `packages/ui`, Zustand for UI state, TanStack Query for calls to the Rust backend.
- **Orbit renderer** (`packages/viz`): Canvas 2D first with WebGL (PixiJS or regl) as a later upgrade; segments are laid out in a Web Worker; zoom transitions are animated; hit-testing uses a polar index.
- IPC: `invoke('tree_children', {...})` for queries; `tauri::ipc::Channel<ScanEvent>` for streaming progress, throttled to about 20 Hz.

## 4. Cross-cutting concerns

- **Observability:** local rotating logs, plus crash reports only if the user turns them on (planned).
- **Updates:** Tauri updater with signed manifests (planned).
- **Testing:** unit tests per crate; **fixture volumes** (VHDX images generated by `tools/`) for scanner correctness; snapshot tests for insights; a click-through test of the built app (`tools/drive-app.mjs`).
- **CI/CD:** GitHub Actions on `windows-latest` for Rust and Tauri builds (`.github/workflows/ci.yml`); signing in a protected job is planned.

## 5. Key decisions (ADRs)

| ADR | Decision |
|---|---|
| [0001](adr/0001-tauri-rust.md) | Tauri 2 + Rust core instead of Electron / .NET |
| [0003](adr/0003-insights-first-orbit-ui.md) | Insights-first home + radial Orbit explorer as the UI direction |
| [0004](adr/0004-separate-elevated-helper.md) | Separate minimal elevated helper for MFT access |
