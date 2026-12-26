# Migration: playstation_studio (Python) → PS5PKG (Rust)

The sibling Python app at `playstation_studio/` (PySide6 desktop) is being
merged into this Rust/Tauri workspace, module by module. The Python app is
preserved for reference until every piece is ported and shipped.

## Status

| Python module | Rust home | State |
|---|---|---|
| `dns_tools/local_dns_server.py` | `crates/selfhost-dns` | **Ported** — library + `local-dns-server` binary, drop-in CLI replacement. Same banner strings + record JSON schema. |
| `host_hub.py` (self-host crawler, bundle builder, elevated launcher) | TBD (`crates/selfhost-hub`) | Not started. |
| `remote_install.py` (PS4 remote install HTTP) | TBD (`crates/ps4-remote-install`) | Not started. |
| `autoloader/` (PS5 WebKit Autoloader script + launcher) | TBD (`crates/selfhost-autoloader`) | Launcher not started; the Python script itself is upstream from itsPLK and will stay bundled. |
| `exploit_dns_tab.py` (PySide6 UI) | TBD (Tauri frontend in `src/`) | Not started. React UI will replace the Qt tab. |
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
