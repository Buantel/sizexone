# SizeXOne roadmap

SizeXOne is a local-first disk space analyzer. The desktop app is free and open source, works offline and never needs an account. Dates aren't promised; the order is.

## Where it stands (0.1.0, December 2026)

| Milestone | State | Still open |
|---|---|---|
| Foundation | Mostly done | CI, memory check against the target |
| Scanner | Partly done: parallel folder walk | MFT reader, USN refresh, benchmarks |
| Desktop app | Built: Home, Orbit, Diff, Cleanup Queue, search, themes | Wider testing |
| Insights | Partly done: history, diff, stale files, developer leftovers, file types | Duplicates |
| v1.0 | Started: unsigned installer | Code signing, updates, exports, onboarding |
| macOS and Linux | Not started | |

Measured on one PC: a folder walk of 2.1 million files took 48 s on the first run and 6 s with the drive cached. The app is 11 MB.

## Next

1. **Fast scan:** read the NTFS file table (MFT) through a small elevated helper, with the folder walk as fallback. Target: 1 million files in 5 s on NVMe.
2. **Duplicates:** group by size, then a partial hash, then a full BLAKE3 hash, in the background with an I/O throttle.
3. **v1.0:** code-signed installer, automatic updates, CSV/JSON/HTML exports, exclusions, NTFS compression.
4. **macOS and Linux:** APFS (`getattrlistbulk`) and Linux (`statx`) scanners with the same features.

## Targets

| Metric | Target |
|---|---|
| MFT scan, 1M files, NVMe | ≤ 5 s |
| Folder-walk scan, 1M files, NVMe | ≤ 30 s |
| Memory per file or folder | ≤ 64 bytes on average |
| UI frame time while scanning | ≤ 16 ms |
| Installer size | ≤ 15 MB |

## Not planned for the open-source app

Watching many computers from one dashboard is **SizeXOne Fleet**, a separate paid service from Buantel. The desktop app will never need it.
