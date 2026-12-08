# Dependencies and licences

Exact resolved versions are pinned in `Cargo.lock`, `package-lock.json` and `engine/LIBPROSPEROPKG_COMMIT`.

## Rust (crates.io)

| Crate | Licence | Use |
|---|---|---|
| tauri, tauri-build, tauri-plugin-dialog, tauri-plugin-opener | MIT / Apache-2.0 | Desktop shell |
| serde, serde_json | MIT / Apache-2.0 | Manifests, IPC |
| rusqlite (bundled SQLite) | MIT; SQLite public domain | Database |
| sha2 | MIT / Apache-2.0 | Integrity |
| walkdir | MIT / Unlicense | Tree walking |
| zip | MIT | Exports |
| chrono | MIT / Apache-2.0 | Timestamps |
| anyhow | MIT / Apache-2.0 | Errors |
| tracing, tracing-subscriber | MIT | Structured logging |
| fs4 | MIT / Apache-2.0 | Free-space query |
| base64 | MIT / Apache-2.0 | Icon transfer |
| libc (Unix) | MIT / Apache-2.0 | Plain `fsync` for network shares |
| tempfile (tests) | MIT / Apache-2.0 | Fixtures |

Tauri is held at 2.12: on 2026-11-30, 2.13 and `tauri-plugin-dialog` required conflicting GTK versions.

## JavaScript (npm)

React, React DOM, `@tauri-apps/api` and plugins, Vite, TypeScript, Tailwind CSS. All MIT or Apache-2.0.

## Package engine

| Component | Licence | How it is used |
|---|---|---|
| SvenGDK/LibProsperoPKG @ `748eabf` | GPL-3.0-or-later; derived parts from LibOrbisPkg and ooz (GPL-3.0) | Fetched and compiled locally by `scripts/build-engine.sh` |
| `engine/` helper in this repository | GPL-3.0-or-later (it links the library) | Separate process |
| .NET 10 SDK and runtime | MIT | Build and run the helper |

Points to know:

- `engine/Sha3Fallback.cs` is added to the library at build time, without editing upstream files, because .NET offers no SHA3-256 on macOS or Windows 10. The operating system's implementation is used where it exists. The fallback self-tests against FIPS 202 vectors and matched Python `hashlib` on 14 sizes from 0 bytes to 1 MiB.

- The library embeds debug signing key material and a `right.sprx` module whose origin its documentation does not state. **Do not redistribute a compiled helper** without settling that. This repository contains neither.
- The desktop app talks to the helper over stdin/stdout and links none of it. A licence for the rest of this repository has **not been chosen**; that is the owner's decision. Choosing GPL-3.0-or-later is the simplest consistent option.

## The fpkg-cli packaging engine

PSVIETHOA FPKG Builder is not bundled or redistributed. On first use the app downloads the pinned 3.3.0 release for the current system from the project's own GitHub releases, checks its published SHA-256, and keeps it in the app's data folder. Its application code has no licence file. The app runs its `fpkg-cli` (downloaded, or your own copy chosen in Settings) as a separate program, always with `--no-sony-sdk --backend=builtin`. The release you download also contains Sony publishing tools; whether you may have them is your responsibility.

## Never included

Sony SDK or Publishing Tools, Sony system libraries (including fakelib sets), console keys beyond what the pinned library carries, game content, binaries or code from PS5-Backport-GUI, source code from PSVIETHOA-FPKG-Builder or Auto-Backpork.

## Reference consulted

`crates/core/src/elf.rs` decides whether a SELF can be modified from its segment flags, following the behaviour of `knutwurst/ps5-ultrapack` (`backend/self_file.py`, GPL-3.0), as recorded in [HANDOFF.md](HANDOFF.md). Whether any code was adapted has not been reviewed; settle that before choosing a licence for this repository.

## Independent reimplementation

The SDK patch in `crates/core/src/elf.rs` is written from the publicly documented file-format facts (segment types, structure magics, field offsets, version constants) first published by idlesauce.

## Your responsibility

Use this only with games and consoles you are entitled to use, and follow the law where you live.
