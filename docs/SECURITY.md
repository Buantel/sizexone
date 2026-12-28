# SizeXOne — Security & Privacy

> **What applies today (0.1.0):** only the desktop app exists. It runs as a normal user, has no account, telemetry or updater, and its UI can only call SizeXOne's own commands under a strict content policy. Cleanup only moves items to the Recycle Bin, on fixed local drives. The elevated helper, permanent delete, code signing and updates below are **planned**.
>
> How cleanup is guarded: the UI sends item ids and never paths, and the backend checks each item again right before moving it, with links resolved. Blocked are drive roots, Windows, Program Files, `ProgramData\Microsoft`, boot and page files, SizeXOne's own data, the main profile folders themselves (their contents are allowed), and any folder that contains one of these. If Windows can't recycle an item it should ask before erasing it; that case is not tested yet.
>
> Scan history holds folder names and names of files of 1 MB or more, unencrypted, in `%LOCALAPPDATA%\com.buantel.sizexone\snapshots`.

## Threat model (summary)

| Asset | Threat | Control |
|---|---|---|
| User files | Accidental or malicious deletion through the app | Recycle Bin by default; protected-paths list; typed confirmation for big permanent deletes |
| Elevated helper | Misused for privilege escalation | Separate minimal binary; read-only volume access; accepts no paths or commands beyond "enumerate volume X"; named pipe restricted to the calling user's session SID; signed; client signature checked |
| Update channel | Malicious update | Tauri updater with signed manifests (minisign); Authenticode on binaries; HTTPS only |
| Supply chain | Compromised dependency | `cargo deny`, `cargo audit`, `pnpm audit`, lockfiles, Dependabot, pinned GitHub Actions by SHA |

## Desktop

- Runs as a standard user; elevation is only requested for a fast scan and only for `sizexone-helper.exe`.
- Tauri: a strict capability allowlist (only the commands the UI needs), a CSP with no remote scripts, no `shell` plugin.
- Protected paths (never offered for deletion, even when selected): `%WINDIR%`, `Program Files*`, `ProgramData\Microsoft`, the pagefile/hibernation file, `System Volume Information`, the recovery partition, the SizeXOne folder itself.
- Telemetry and crash reports are **off by default**; turning them on shows exactly what's sent.

## Reporting

Please report vulnerabilities privately through GitHub: open the repository's **Security** tab and choose **Report a vulnerability**. We aim to acknowledge within 2 business days. Please don't open public issues for security problems.

Supported versions: the latest release only, until v1.0.
