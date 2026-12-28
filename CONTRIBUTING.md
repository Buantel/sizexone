# Contributing to SizeXOne

## Workflow
1. Open or pick an issue; for anything larger than a bug fix, discuss the approach first. Decisions that are hard to reverse get an ADR in `docs/adr/`.
2. Branch from `main`: `feat/…`, `fix/…`, `docs/…`.
3. Use [Conventional Commits](https://www.conventionalcommits.org/) (`feat(scan): add USN refresh`). Scopes: `core`, `scan`, `insights`, `store`, `helper`, `cli`, `desktop`, `ui`, `viz`, `docs`.
4. Add an entry under **[Unreleased]** in `CHANGELOG.md` for any change a user can see.
5. Sign off every commit (see below).
6. Open a PR. CI runs the tests on Windows, but please run `cargo clippy --workspace --all-targets -- -D warnings` and `pnpm test` first, and `pnpm build:desktop` (which also type-checks the UI). For UI or cleanup changes, also run the click-through test in `tools/drive-app.mjs`.

## Sign-off (Developer Certificate of Origin)

By contributing you certify the [Developer Certificate of Origin 1.1](https://developercertificate.org/): you wrote the change, or have the right to submit it, under the project's licenses. Add a `Signed-off-by` line to each commit with `git commit -s`, using your real name and an email you can be reached at. Pull requests with unsigned commits can't be merged.

## License of contributions

Unless you say otherwise, any contribution you submit is licensed under MIT OR Apache-2.0, the same as the project, without extra terms.

## Code standards
- **Rust:** `cargo clippy` must be clean. No `unwrap()` outside tests. `unsafe` only for Windows calls in `sizexone-scan` and the desktop `system.rs`, each block with a `// SAFETY:` comment.
- **TypeScript:** strict mode. The types in `apps/desktop/src/api.ts` mirror the Rust ones by hand for now, so change both together. Generating them is planned.
- **Performance:** changes to the scanner or tree must include before and after timings from `sizexone-cli scan` in the PR. Repeat runs are much faster because Windows caches the drive, so compare like with like.
- **Safety:** any code path that deletes or moves user files needs tests for protected paths and Recycle Bin behavior.

## Screenshots
Take them with `tools/drive-app.mjs` on generated demo files, never on your own folders.

## Security
Please do not open public issues for vulnerabilities; see [docs/SECURITY.md](docs/SECURITY.md#reporting).
