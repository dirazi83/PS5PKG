# Architecture

```
React + TypeScript + Tailwind  (src/)
        │ Tauri invoke / events
Tauri 2 commands               (src-tauri/)     thin: argument passing, dialogs, events
        │
ps5pkg-core                    (crates/core/)   all logic; no UI or Tauri dependency
        │ JSON over stdin/stdout
ps5pkg-engine                  (engine/)        .NET helper linking LibProsperoPkg (GPL-3.0)
```

## Why this shape

- **Logic lives in a plain library crate.** `cargo test -p ps5pkg-core` covers the safety rules without a window or a webview.
- **The package engine is a separate process.** It is C#, GPL-3.0 and writes into its source folder. A process boundary isolates all three facts. It can be killed to cancel a build.
- **Every mutating operation is a queued job.** One path gives progress, logs, history, cancel, retry and the per-game lock. Reads (scan, preview, compare) are direct commands.
- **Tokio** is used through Tauri's runtime (`spawn_blocking`). The core is synchronous file I/O on worker threads; async file APIs would add nothing.
- **SQLite via `rusqlite`** (bundled). The database holds the library, jobs, logs and package records. Backups and working copies are described by JSON manifests beside the files, so they survive a lost database.

## Core modules

| Module | Responsibility |
|---|---|
| `fsutil` | Safe relative paths, tree walk (symlinks refused), hashing, atomic copy, free space |
| `scanner` | Game discovery and metadata (`param.json`, `param.sfo`, icon, executables) |
| `elf` | ELF / fake-SELF parsing and SDK version read/patch |
| `backup` | Versioned original backups, verification, resume |
| `workspace` | Working copy, operation journal, diff, snapshots, restore |
| `backport` | Plan, apply, verify, report, export ZIP |
| `engine` | Helper process contract |
| `package` | Staging, build, verification, output management |
| `db` | SQLite store |
| `app` | Settings, library, job queue: locks, pause, cancel, retry |
| `diagnostics` | Log export ZIP with home paths redacted |

## On-disk layout

Default (`work_in_game_folder`): `<game folder>/_PS5PKG/` holds the folders below directly. `fsutil::walk` and game discovery skip it, so it never becomes part of the game. Added at the owner's request on 2026-11-30; it relaxes the brief's "never write to the source folder" to "never change game files". With the option off:

```
<library root>/Games/<TITLE_ID>/
  Original/backup-001/files/…              read-only after verification
  Original/backup-001/backup-manifest.json
  Original/.partial-backup-002/            unfinished backup, resumable
  Working/files/…                          the only place modifications happen
  Working/state.json                       baseline backup, operation journal
  Snapshots/snap-…/                        delta against the baseline
  Backport/<operation>/                    report and changed-files ZIP
  Packages/<name>.pkg, <name>.pkg.json
  Logs/operations.log                      JSON lines
```

This differs from the layout in the brief in two ways. Backups are numbered folders so a new version never touches an old one, and game files sit in a `files/` subfolder so a game file cannot collide with a manifest.

## Safety rules and where they are enforced

| Rule | Enforcement |
|---|---|
| Game files never modified | Source files are only opened for reading. The one thing written inside a game folder is `_PS5PKG/`; a central library may not contain or sit inside a game |
| Backup before first modification | `workspace::create` and `backport` require a backup that passes full verification |
| Immutable original | Files set read-only; no code path writes into `backup-NNN` after the rename |
| Modify only the working copy | `backport`, `restore` and overlay take a `Workspace`, not a path |
| Everything recorded | A `pending` journal entry is written before any change and completed after |
| Interrupted work detected | `.partial-*` folders and `pending` journal entries are reported when a game is opened |
| No silent overwrite | Atomic helpers refuse existing destinations unless replacement is the point of the operation |
| No automatic deletion | Only our own temporary staging folders are removed automatically |
| Network shares | Plain `fsync` where `F_FULLFSYNC` is unsupported; missing file locks and read-only bits are tolerated |
| Untrusted metadata | Title IDs are validated before becoming folder names; manifest paths are checked for traversal |
| One writer per game | In-process set of busy titles plus an OS file lock per game folder |

## Engine contract

`engine.rs` presents both engines as `info`, `build`, `verify`, `inspect` and `fake_sign` (helper only). The `fpkg-cli` command line is in [FPKG_BUILD_WORKFLOW.md](FPKG_BUILD_WORKFLOW.md). The library helper's contract:

`ps5pkg-engine <command>` reads one JSON object on stdin and writes JSON lines on stdout.

```
{"type":"log","message":"…"}
{"type":"result","ok":true,"data":{…}}
{"type":"result","ok":false,"error":"…"}
```

Exit codes: `0` ok, `1` bad request, `2` failed. Commands: `info`, `fakesign`, `build`, `inspect`, `verify`, and `sha3` (diagnostic).

## Status vocabulary

Five separate facts, never merged: *code implemented*, *build tested*, *package verified*, *console tested*, *console compatibility confirmed*. The last two only change when the user records a console result.
