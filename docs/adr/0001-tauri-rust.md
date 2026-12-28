# ADR 0001 — Tauri 2 + Rust for the desktop app

- **Status:** Accepted · 2026-12-20
- **Implementation:** in use since 0.1.0; the app is 11 MB

## Context
The scanner must parse millions of MFT records quickly with little memory, and the app should be small and cross-platform later. Options: Tauri + Rust, .NET (WinUI/Avalonia), Electron + Node, Wails + Go.

## Decision
Use **Tauri 2** with a **Rust** engine and a React/TypeScript UI.

## Consequences
- ➕ Native speed and memory control for the scanner; a 10–15 MB installer; the same Rust core powers the CLI and the helper.
- ➕ A web UI keeps the screens reusable in a browser later.
- ➖ The WebView2 runtime is required (built into Windows 11; bootstrapped on Windows 10).
- ➖ Rust takes longer to learn; drawing huge trees in the webview means streaming windows of the tree rather than shipping it whole.
