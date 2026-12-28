# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

Entries are tagged **[desktop]**, **[core]** or **[cli]**.

## [Unreleased]

### Added
- Open-source release under MIT OR Apache-2.0, with a trademark policy, contribution guide (DCO), code of conduct and security policy.
- Public roadmap (`docs/ROADMAP.md`).

## [0.1.0] - 2026-12-22

### Changed
- README shows every screen of the app; all documents now say what is built and what is still planned.
- Renamed the product from the working name "Quarry" to **SizeXOne**; crates, paths and protocol names now use the `sizexone` prefix.

### Added
- **[desktop]** Windows installer and a portable version. Neither is code-signed yet.
- **[desktop]** First working Windows app: Home, Orbit, Diff, Cleanup Queue, search, light and dark themes.
- **[core]** Parallel folder scan without admin rights, scan history (last 10 per location), cleanup suggestions, and protection for system and profile folders.
- **[core]** `sizexone-cli scan <folder> [--json]`.
- Demo-data generator and a click-through test of the built app.
- Architecture of the desktop app (`docs/ARCHITECTURE.md`).
- UI concept: insights-first home, Orbit radial explorer, scan diffs (`docs/UI-CONCEPT.md`).
- Security and privacy model (`docs/SECURITY.md`).
- Architecture decision records.
- README, CONTRIBUTING and this changelog.

<!--
Template for future releases:

## [0.1.0] - YYYY-MM-DD
### Added
### Changed
### Deprecated
### Removed
### Fixed
### Security
-->

[Unreleased]: https://github.com/buantel/sizexone/compare/v0.1.0...main
[0.1.0]: https://github.com/buantel/sizexone/releases/tag/v0.1.0
