# PS5PKG

[![CI](https://github.com/dirazi83/PS5PKG/actions/workflows/ci.yml/badge.svg)](https://github.com/dirazi83/PS5PKG/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/dirazi83/PS5PKG)](https://github.com/dirazi83/PS5PKG/releases/latest)
[![Licence: GPL-3.0-or-later](https://img.shields.io/badge/licence-GPL--3.0--or--later-blue)](LICENSE)

![Game Library](docs/screenshots/library.jpg)

**PS5 game dump backport and FPKG builder.** PS5PKG manages a library of extracted PS5 game dumps. It backs each one up and verifies it, lowers the SDK version of its executables in a separate working copy, and builds a verified fake package (FPKG) from the result or straight from the dump. It runs as a desktop app on macOS and Windows, or as a self-hosted web app on Linux, Docker or TrueNAS SCALE.

Your game files are only ever read. Every change happens in a working copy, and every package is unpacked and compared file by file before it counts. The one action that deletes game files is **Delete all but PKG**, which you start yourself, one game at a time, after a verified build.

> Use PS5PKG only with games you own and consoles you are entitled to modify.

---

## Contents

- [Features](#features)
- [Download](#download)
- [Quick start](#quick-start)
- [How it works](#how-it-works)
- [Screens](#screens)
- [The packaging engine](#the-packaging-engine)
- [Self-hosted web app (Docker and TrueNAS)](#self-hosted-web-app-docker-and-truenas)
- [Settings and data](#settings-and-data)
- [Network shares](#network-shares)
- [Limits](#limits)
- [Build from source](#build-from-source)
- [Project status](#project-status)
- [Credits](#credits)
- [Licence](#licence)

---

## Features

### Library
- **Add game folders** with the button or by dropping folders on the window. Any folder with `eboot.bin` or `sce_sys/param.json` is found, up to a configurable depth.
- **Quick scan.** Adding reads only the metadata and the `eboot.bin` header, using 8 threads, so about 100 games on a network share take seconds. **Rescan** a game to measure its size and list every module.
- Title, title ID, content ID, version, SDK, cover icon and status badges (backup, backport, package) for each game.
- Search, filter, sort and multi-select.

### Backup and restore
- **Verified backups.** Every file is hashed (SHA-256) while it is copied, then the copy is hashed again and compared. An interrupted backup resumes where it stopped.
- **Working copy.** Each game gets one working copy made from a verified backup. Every change is recorded.
- **Modifications.** See every changed file with its size, hashes, time and the operation that changed it. Compare files, restore single files, or copy a folder of your own changes over the working copy.
- **Restore Manager.** Restore everything, selected files or an earlier snapshot. A preview comes first, and the state being replaced is saved.
- **Recovery.** An operation cut short by a crash or power loss is detected and can be finished or rolled back.

### Backport
- Lowers the SDK version recorded in each executable to the target you pick (SDK 1 to 10), in the working copy only.
- A plan lists every module first, with what will change and what cannot, for example encrypted or compressed executables.
- Optional fakelib folder and fake signing of raw ELF files.
- A game already at or below the target is left as it is.

### Packages
- **Convert to PKG** builds a package straight from the dump as it is, with no backup and no backport. Use it for consoles that run the game without a backport. It works on one game or many.
- **Backup + Backport + Build** does the whole chain for one game in one click (target SDK 4).
- **Backport + Build FPKG** does the same for every ticked game, at the SDK you choose. Each game gets one queued job. If a game's backport fails, nothing is built for it and the other games carry on.
- **FPKG Builder** lets you choose the source (backported working copy, verified backup, or the game folder as it is), the output folder, the file name and the passcode, and shows a preflight checklist before anything runs.
- **Verified packages.** Every package is unpacked and compared with the files that went in. Only then is it marked verified. A JSON report is written beside each package.
- **Package Manager** lists every package with its checksum and report. It can verify a package again, inspect one, record whether it worked on your console, and export reports.

### Delete all but PKG
After a verified build, this permanently deletes the game dump, its backups, the working copy and the snapshots. It keeps every `.pkg` file and moves the verified one to the top of the game folder.
- The button stays disabled until the game has a verified package.
- It works one game at a time, and you confirm a list of exactly what goes and what stays.
- Nothing is deleted if the package checksum no longer matches, another game folder lies inside, or jobs for the game are waiting. Install and test the package first: after this you would have to dump the game again.

### Job queue
- Jobs run in the background, with progress and a log per job.
- **Pause** and **resume** the queue, **cancel** one job or **Cancel all**, **retry** failed jobs, and clear finished ones.
- Parallel jobs (1 to 4).

### Everything else
- **Dashboard** with library totals, recent activity and unfinished operations.
- **Logs** for every operation, searchable, with a per-game log file in the game's work folder.
- **Settings**, including **Reset all settings**.
- **Diagnostics export** for bug reports.
- **Portable mode** that keeps settings beside the program.
- No telemetry. The only network access is the one-time engine download.

---

## Download

Builds are attached to the [latest release](../../releases/latest).

| System | Files |
|---|---|
| macOS (Apple silicon) | `PS5PKG_<version>_aarch64.dmg`, or the portable `.zip` |
| Windows x64 | `PS5PKG_<version>_x64-setup.exe` installer, or the portable `.exe` |
| Linux, Docker, TrueNAS SCALE | The container image (see [Self-hosted web app](#self-hosted-web-app-docker-and-truenas)) |

Checksums are in `SHA256SUMS.txt` and `SHA256SUMS-windows.txt`. The apps are not signed by an identified developer:
- **macOS:** right-click the app and choose **Open** the first time.
- **Windows:** in the SmartScreen warning, choose **More info → Run anyway**.

---

## Quick start

1. Install and open PS5PKG.
2. Press **Add game folder** and choose a folder that holds your dumps, or one dump.
3. On a game card, choose one:
   - **Convert to PKG** to package the dump as it is.
   - **Backup + Backport + Build** to back it up, lower it to SDK 4 and package it.
4. Watch **Build Queue**. The first build downloads the packaging engine, once.
5. Find the package in **Package Manager**, or in the game's `_PS5PKG/Packages` folder.
6. Install and test it on your console. Then, if you want the space back, press **Delete all but PKG…**.

---

## How it works

```
game dump (read only)
   │
   ├─ Convert to PKG ───────────────────────────────┐
   │                                                │
   └─ Backup (hashed, verified)                     │
         └─ Working copy                            │
               └─ Backport (SDK patch, recorded)    │
                     └─ Build ──────────────────────┤
                                                    ▼
                         staging → fpkg-cli → unpack → compare → verified .pkg + report
```

Each game's backups, working copy, snapshots, packages and logs are kept in a `_PS5PKG` folder inside the game folder. Scans, backups and packages leave that folder out. It can grow to several times the game's size. In **Settings** you can move all work to one library folder instead.

---

## Screens

| Game page | FPKG Builder preflight |
|---|---|
| ![Game page](docs/screenshots/game.jpg) | ![FPKG Builder](docs/screenshots/builder.jpg) |
| **Dashboard** | **Build Queue** |
| ![Dashboard](docs/screenshots/dashboard.jpg) | ![Build Queue](docs/screenshots/queue.jpg) |

The screenshots use a demo library of made-up games, so the builder flags their placeholder executables.

| Screen | What it is for |
|---|---|
| Dashboard | Totals, recent jobs, unfinished operations |
| Game Library | All games, selection, one-click and bulk actions |
| Game page | One game's details, backups, history, modified files, packages and logs |
| Backport | Plan and start a backport |
| Modifications | Changed files, compare, restore, copy in a folder of changes |
| Backup Manager | Backups, verification, interrupted backups |
| Restore Manager | Restore files or snapshots, with a preview |
| FPKG Builder | Choose a source and options, preflight, build |
| Build Queue | Jobs, progress, cancel, retry, pause |
| Package Manager | Packages, reports, re-verify, console result, delete all but PKG |
| Logs | Every operation, searchable |
| Settings | Work folder, parallel jobs, engines, scan depth, reset |

---

## The packaging engine

PS5PKG packages with `fpkg-cli` from **PSVIETHOA FPKG Builder 3.3.0**. You don't need to install it:

- **Download:** the first build downloads the release for your system (Windows x64, macOS, Linux x64 or arm64) from its own GitHub release page.
- **Check:** the download is checked against the SHA-256 published for that release and is never run if it differs.
- **Storage:** it is kept in the app's data folder.
- **Your own copy:** you can choose your own copy under **Settings → fpkg-cli**, which then takes priority.

PS5PKG always runs it with `--no-sony-sdk --backend=builtin`, so the Sony tools that the release also contains are never used. The verification report lists the differences the engine is known to make:

- Files under `sce_sys/` that the engine rewrites, such as `param.json`, are not content-verified.
- An executable with the older SELF header comes out with the current 4-byte header. Every other byte must match.
- `fakelib/libSceAmpr.sprx` and `fakelib/libScePlayGo.sprx` are left out by the engine.

**Optional library helper.** Raw ELF executables need fake signing, which `fpkg-cli` cannot do. The optional helper, built on LibProsperoPkg, does it. To build it you need git and the .NET 10 SDK:

```bash
scripts/build-engine.sh        # Windows: scripts/build-engine.ps1
```

Then choose `engine/dist/ps5pkg-engine.dll` under **Settings → Library helper**. The compiled helper contains the upstream library's key material, so don't share it.

---

## Self-hosted web app (Docker and TrueNAS)

The same interface runs in a browser, served by a single Rust binary. Running it on the machine that holds your games avoids slow and unreliable network-share reads.

**docker-compose**

```yaml
services:
  ps5pkg:
    image: ghcr.io/dirazi83/ps5pkg:latest   # or: build: .
    pull_policy: always
    restart: unless-stopped
    ports:
      - "33303:33303"
    environment:
      PORT: "33303"
      PS5PKG_DATA_DIR: /data
    volumes:
      - ps5pkg-data:/data            # settings, database, engine
      - /mnt/tank/games:/games       # your dumps (writable: work folders and cleanup)
volumes:
  ps5pkg-data:
```

Open `http://<host>:33303`, then add games by their path inside the container, for example `/games/Some Game/PPSA00000-app`.

**TrueNAS SCALE**

Install it as a Custom App: Apps → Discover Apps → Custom App, then paste the YAML above. Change the games path to your dataset. If the image is private, add a registry login for `ghcr.io` under Apps → Configuration first. You can also build the image on the NAS from this repository (`docker build -t ps5pkg:latest .`) and set the app's image to `ps5pkg` with pull policy **Never**. [deploy/truenas/README.md](deploy/truenas/README.md) has the details.

| Variable | Default | Purpose |
|---|---|---|
| `PORT` | `8080` (image: `33303`) | HTTP port |
| `PS5PKG_DATA_DIR` | `./data` (image: `/data`) | Settings, database, engine |
| `PS5PKG_DIST` | `../dist` (image: `/app/dist`) | Built web interface |

In the browser there are no native file dialogs. Type or paste paths as the server sees them.

---

## Settings and data

| Setting | Default | Meaning |
|---|---|---|
| Keep work inside each game folder | On | Use `<game>/_PS5PKG`. Off: one library folder (`~/PS5-Backport`) |
| Parallel jobs | 1 | 1 to 4 |
| New backup before every backport | Off | Off reuses the latest verified backup |
| Packaging engine | fpkg-cli | Or the library helper |
| fpkg-cli / Library helper | Empty | Your own copies. Empty means the downloaded engine is used |
| Scan depth | 6 | How deep **Add game folder** looks |

App data (database, settings and the downloaded engine) is kept here:
- **macOS:** `~/Library/Application Support/local.ps5pkg.desktop`
- **Windows:** `%APPDATA%\local.ps5pkg.desktop`
- **Server:** `PS5PKG_DATA_DIR`

For **portable mode**, put an empty file named `portable.txt` beside the program. Everything is then kept in a `data` folder next to it. `PS5PKG_DATA_DIR` also works on the desktop.

---

## Network shares

PS5PKG works with dumps on SMB or NFS shares, with these safeguards:

- **Short reads:** every hash checks that it read exactly as many bytes as the file has, and retries a short or failed read up to three times.
- **Mismatches:** a file is reported as changed only after a second hash also disagrees. The error names the files.
- **Engine temporary files:** the engine's temporary folder stays on the local disk.

Large games over a share are still slow to back up. Running the web app on the NAS itself avoids the network entirely.

---

## Limits

- **No decryption:** encrypted or compressed executables need a decrypted copy in `decrypted/<same path>`. A dump decrypted elsewhere is patched in place.
- **No Sony software:** PS5PKG includes no Sony software, system libraries or keys. You supply any fakelib files.
- **No guarantee a game runs:** a backport changes the SDK number. Many games also need library replacements or code fixes.
- **No image formats:** `.exfat`, `.ffpfsc` and `.ffpkg` images are not read.
- **No update or DLC packages:** only base-game packages are built.
- **Verified is not tested:** a verified package proves the package holds your files. It does not prove a console will install or run it. Record console results in Package Manager.

---

## Build from source

You need Rust (stable), Node 24 and the [Tauri prerequisites](https://tauri.app/start/prerequisites/).

```bash
npm ci
```

```bash
npx tauri build                      # desktop app
```

```bash
CI=true npx tauri build --bundles app,dmg   # macOS app and disk image
```

```bash
cargo build --release -p ps5pkg-server && npm run build   # web server and interface
```

```bash
cargo test --workspace
```

For development, use `npx tauri dev`.

GitHub Actions workflows (run them from the Actions tab):

| Workflow | Output |
|---|---|
| `windows` | Windows installer and portable `.exe` |
| `docker` | Linux x64 container image on `ghcr.io` |
| `build` | Linux and macOS Intel builds (not yet run) |

Layout:

```
crates/core     all logic: scan, backup, workspace, backport, package, cleanup, queue
crates/server   web server (HTTP + server-sent events) for the browser build
src-tauri       desktop shell (thin commands over crates/core)
src             React + TypeScript + Tailwind interface, shared by both
engine          optional LibProsperoPkg helper (GPL-3.0-or-later)
deploy/truenas  TrueNAS notes
docs            architecture, workflows, dependencies and licences
```

---

## Project status

| Area | State |
|---|---|
| Library, backup, working copy, modifications, restore, queue, logs | Done. Automated tests with made-up files |
| Backport | Tested on made-up files |
| Packaging with fpkg-cli | Full-size builds verified on macOS. The owner reports packages installing and running on PS5 firmware 13.60 |
| Convert to PKG | Tested with made-up files |
| macOS (Apple silicon) | Built and used |
| Windows x64 | Built on GitHub, tests pass. Not yet tested on a Windows PC |
| Web app on TrueNAS SCALE | Running |
| Linux desktop, macOS Intel | Not built |
| LibProsperoPkg packaging engine | Builds packages it cannot read back, so they fail verification. Off by default |

---

## Credits

PS5PKG builds on the work of others:

- **[PSVIETHOA FPKG Builder](https://github.com/thanhsondev/PSVIETHOA-FPKG-Builder)** by thanhsondev. Its `fpkg-cli` is the packaging engine. PS5PKG downloads it from that project's own releases and does not redistribute it. That project has no licence file, so its terms are its author's.
- **[LibProsperoPKG](https://github.com/SvenGDK/LibProsperoPKG)** by SvenGDK. The optional library helper in `engine/` links it, for fake signing and the second packaging engine. GPL-3.0.
- **[ps5-ultrapack](https://github.com/knutwurst/ps5-ultrapack)** by knutwurst. Its handling of SELF segment flags informed how PS5PKG decides whether an executable can be modified. GPL-3.0.
- **[Tauri](https://tauri.app)**, **[React](https://react.dev)**, **[Vite](https://vitejs.dev)**, **[Tailwind CSS](https://tailwindcss.com)**, **[Axum](https://github.com/tokio-rs/axum)**, **[rusqlite](https://github.com/rusqlite/rusqlite)** and the other open-source crates and packages listed in [docs/DEPENDENCIES_AND_LICENSES.md](docs/DEPENDENCIES_AND_LICENSES.md).

PlayStation and PS5 are trademarks of Sony Interactive Entertainment. PS5PKG is not affiliated with or endorsed by Sony.

---

## Licence

PS5PKG is free software under the [GNU General Public License v3.0 or later](LICENSE). The packaging engine it downloads is a separate program with its own terms. See [docs/DEPENDENCIES_AND_LICENSES.md](docs/DEPENDENCIES_AND_LICENSES.md).
