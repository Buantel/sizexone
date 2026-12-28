# SizeXOne

> **See what's eating your disk — in seconds. On one PC, or across all of them.**

SizeXOne is a fast, local-first disk space analyzer for Windows (macOS and Linux planned). It scans a multi-million-file drive in seconds, opens on clear answers instead of a wall of folders, and lets you safely reclaim space. It's free and open source, for home and work use. **SizeXOne Fleet**, a separate paid service from Buantel for watching disk usage across many computers, is planned.

> **Status: 0.1.0, an early pre-release for Windows.** It scans, shows and cleans up real drives. The program isn't code-signed yet. See [what's not built yet](#not-built-yet) and the [roadmap](docs/ROADMAP.md).

## See it

**Home** opens on answers: what you can likely reclaim, what changed, and what's biggest.

![Home screen with reclaimable space, changes since the last scan and the biggest folders](docs/screenshots/home.png)

**Orbit** maps a folder as rings, one per level. Click a ring to zoom in and the center to go back up.

![Orbit ring chart colored by file type, with a details panel on the right](docs/screenshots/orbit.png)

**Diff** shows what grew, appeared or was deleted between two scans.

![List of changes between two scans with sizes](docs/screenshots/diff.png)

**Cleanup Queue** collects items from any screen, so you can review them before anything moves to the Recycle Bin.

![Cleanup queue with five items and a Move to Recycle Bin button](docs/screenshots/queue.png)

| Orbit colored by age | Light theme |
|---|---|
| ![Orbit ring chart colored by how old files are](docs/screenshots/orbit-age.png) | ![Home screen in the light theme](docs/screenshots/home-light.png) |

*Screenshots of the real app on generated demo files.*

---

## Download

Get it from [Releases](https://github.com/buantel/sizexone/releases):

- **`SizeXOne_0.1.0_x64-setup.exe`** installs for your user account, without admin rights, and adds a Start menu entry and an uninstaller.
- **`SizeXOne_0.1.0_x64-portable.exe`** runs without installing.

Windows may warn about an unknown publisher because the files aren't signed. Compare them with `SHA256SUMS.txt` if you want to be sure they're the originals.

## What works today

- **Scan any drive or folder** without admin rights. A 2.1-million-file drive took 48 s the first time and 6 s when repeated. Sizes are space used on disk, so files that live only in OneDrive don't count.
- **Home** shows likely reclaimable space (build output, `node_modules`, old temporary files), what changed since the last scan, large files untouched for a year, and the biggest folders, files and types.
- **Orbit** is a zoomable ring chart, colored by file type or age, with a details panel. It also works from the keyboard.
- **Diff** compares any two of the last 10 scans of the same location.
- **Cleanup queue** collects items and moves them to the Recycle Bin after you confirm. Windows, installed programs and your main profile folders are blocked, and nothing is deleted permanently.
- **Search** with `Ctrl+K`, and light and dark themes.
- **Private.** No account and no telemetry. Scan results stay on your computer.

## Not built yet

- The fast scan that reads the NTFS file table directly (needs admin rights)
- Duplicate finder, exports, NTFS compression, exclusions
- Code signing and automatic updates
- macOS and Linux

**Known limits:** files with several hard links are counted once per link, and folders Windows won't let you read are missing from the totals (the status bar shows how many).

## How it's built

| Layer | Tech |
|---|---|
| Desktop shell | [Tauri 2](https://tauri.app) |
| Scanner and engine | Rust (`sizexone-core`, `sizexone-scan`, `sizexone-store`) |
| UI | React 19 + TypeScript + Vite, Canvas/WebGL visualizations |
| Local storage | Compressed snapshot files (zstd) |

Details: [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).

## Repository layout

```
crates/          Rust: core (tree, insights, diff), scan, store (history), cli
apps/desktop/    the Tauri app: React screens in src/, Rust backend in src-tauri/
docs/            roadmap, architecture, UI concept, security, decisions
tools/           demo-data and click-through test scripts
```

## Build and run

**You need:** Windows 10/11, [Rust](https://rustup.rs) (stable, MSVC), Visual Studio Build Tools with the C++ workload, Node.js 22+ and pnpm 11.

```powershell
pnpm install
```

```powershell
pnpm build:desktop
```

The app is then at `target\release\sizexone.exe`. Add a folder to open straight into a scan: `sizexone.exe D:\Photos`.

| Command | What it does |
|---|---|
| `pnpm build:installer` | Build the installer into `target\release\bundle\nsis` |
| `pnpm dev:desktop` | Run with live reload |
| `pnpm test` | Rust and UI tests |
| `cargo run --release -p sizexone-cli -- scan C:\ --json` | Scan without a window |
| `node tools/demo-data.mjs <new folder>` | Create demo files (reserves about 7 GB) |
| `node tools/drive-app.mjs <demo folder> <work folder> <screenshot folder>` | Click through the built app and check it. Moves one demo folder to the Recycle Bin. |

## Documentation

- [Roadmap](docs/ROADMAP.md)
- [Architecture](docs/ARCHITECTURE.md)
- [UI concept](docs/UI-CONCEPT.md)
- [Security and privacy](docs/SECURITY.md)
- [Architecture decision records](docs/adr/)
- [Changelog](CHANGELOG.md)
- [Contributing](CONTRIBUTING.md)

## License

SizeXOne is licensed under either of

- [Apache License, Version 2.0](LICENSE-APACHE)
- [MIT license](LICENSE-MIT)

at your option. Contributions are accepted under the same terms; see [CONTRIBUTING.md](CONTRIBUTING.md).

The licenses cover the code, not the name. "SizeXOne" and its logo are trademarks of Buantel Consulting; see [TRADEMARKS.md](TRADEMARKS.md) before you publish a modified version.
