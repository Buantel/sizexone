# ADR 0004 — Separate minimal elevated helper for MFT access

- **Status:** Accepted · 2026-12-20
- **Implementation:** not started; 0.1.0 only has the folder walk, which needs no admin rights

## Context
Reading `$MFT` and the USN journal requires opening the raw volume, which needs administrator rights. Running the whole app (including a webview) elevated would widen the attack surface and break drag-and-drop and Explorer integration.

## Decision
Ship `sizexone-helper.exe`: a small, separately signed Rust binary started on demand through UAC. It only enumerates volume metadata and streams records back over a named pipe restricted to the caller's session. The main app stays unelevated.

## Consequences
- ➕ Least privilege; easy to audit; the AV-vendor review focuses on one tiny binary.
- ➖ One UAC prompt per fast scan.
- ➖ Extra IPC code and a pipe protocol to version.
