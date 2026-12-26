# Migration: playstation_studio (Python) → PS5PKG (Rust)

The sibling Python app at `playstation_studio/` (PySide6 desktop) is being
merged into this Rust/Tauri workspace, module by module. The Python app is
preserved for reference until every piece is ported and shipped.

## Status

| Python module | Rust home | State |
|---|---|---|
| `dns_tools/local_dns_server.py` | `crates/selfhost-dns` | **Ported** — library + `local-dns-server` binary, drop-in CLI replacement. Same banner strings + record JSON schema. |
| `host_hub.py` (self-host registry + bundle updater) | `crates/selfhost-hub` | **Ported (core)** — `SelfHostEntry`, `discover_hosts`, `check_bundle_update`, `download_and_extract`, `download_autoloader`. AppleScript/psexec elevation dropped (not needed once DNS + HTTP server run in-process). |
| `remote_install.py` (PS4 remote install HTTP) | `crates/ps4-remote-install` | **Ported** — axum folder server with Range + `/p/<hex>.pkg` alias + per-file byte progress, and clients for PS4 RPI, DPI v2, DPI v1. |
| `autoloader/` (PS5 WebKit Autoloader script + launcher) | `crates/selfhost-hub` | **Downloader ported** — `download_autoloader` fetches itsPLK v0.9.0; launcher/sidecar runtime still to be wired into Tauri. |
| `exploit_dns_tab.py` (PySide6 UI) | `src/pages/ExploitHost.tsx` | **Ported** — DNS spoofer and Exploit Host merged into one React page: live host registry, PC-IP-defaulted record editor, bundle update check, one-click start/stop, in-flight download progress. |
| `pkg_parser.py`, `pkg_renamer_tab.py` | Already in `crates/core` (`package.rs`) | **Superseded** by the existing Rust FPKG tooling. |

## Latest upstream state worth knowing (Dec 2026)

Found via online research:

- **itsPLK PS5 WebKit Autoloader** — latest release `v0.9.0` (7 Dec 2026).
  Current bundled copy in playstation_studio was `v0.3.0`. Pre-release
  `v0.9.1-pre-8736bec` also exists. v0.9.0 ships Wobkot + Relapse working
  fully offline and Payload Manager v0.6.6. README claims firmware support
  **3.00 – 13.60**.
- **Supported firmwares** (per autoloader release notes and SlopKit page):
  3.00, 3.10, 3.20, 4.00, 4.02, 4.03, 4.50, 4.51, 5.00, 5.02, 5.10, 5.50,
  6.00, 6.02, 6.50, 9.00-12.00 (SlopKit), 13.40, 13.60 (Relapse offsets).
- **Highest public PS5 exploit**: Relapse via Wobkot, 13.60.

When the Rust autoloader launcher lands, it will prompt to upgrade the
bundled copy from 0.3.0 → 0.9.0 and keep the offline-ready Wobkot payload.
