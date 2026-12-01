# Feature mapping

Origin: **A** = PS5 Backport GUI (documented behaviour only), **B** = PSVIETHOA FPKG Builder (design reference), **C** = LibProsperoPKG (linked code), **N** = new for this project.

This table says what is *planned*. What is actually built and tested is recorded in [IMPLEMENTATION_ROADMAP.md](IMPLEMENTATION_ROADMAP.md).

| Feature | Origin | Approach | Dependencies |
|---|---|---|---|
| Folder scan, recursive discovery, drag and drop | A | Rust walk looking for `eboot.bin` / `sce_sys/param.json` | walkdir, Tauri |
| Title, IDs, version, SDK, required firmware, icon | A, B | Parse `param.json`; detect `param.sfo`; SDK from `eboot.bin` | serde_json |
| Game library, search, filter, multi-select | A | SQLite + React | rusqlite |
| Verified original backup, versions, manifest | N (A keeps only replaced files) | Copy, SHA-256, re-verify, read-only | sha2, fs4 |
| Working copy | N | Copy from verified backup | |
| SDK version patch | A (concept), idlesauce approach | Own Rust implementation on `PT_SCE_PROCPARAM` / `PT_SCE_MODULE_PARAM` | |
| Fake signing | A, C | `ProsperoFself.MakeFself` in the helper | .NET 10 |
| Fakelib set | A, BackPork | **User supplies the folder**; we copy it into the working copy | |
| `param.json` SDK / firmware lowering | B | Rewrite two fields in the working copy | |
| Backport report, changed-files ZIP | A | JSON + ZIP | zip |
| Modifications manager, compare | N | Diff working copy against backup manifest and journal | |
| Apply a modification folder | N | Overlay with snapshot and journal | |
| Restore all / selected / snapshot / export | A (partly), N | Atomic replace from backup or snapshot | |
| PS5 FPKG build | B, C | Stage, fake-sign, `ProsperoPackageBuilder.Build` | .NET 10 |
| PlayGo, UCP, DDS, metadata entries | C, B | Handled inside the chosen engine | |
| Second engine: user-installed `fpkg-cli` | B | Isolated process, Sony SDK and its compressor switched off | user's own download |
| Package validation | B, C | Acceptance gate, full extraction, SHA-256 comparison | |
| Package inspection | B, C | Engine `inspect` | |
| Package manager, rebuild, report export | N | SQLite records, no overwrite without confirmation | |
| Build queue | A, B | Job table, worker threads, per-title lock | |
| Logs, diagnostic ZIP | A, B | JSONL + SQLite, redacted export | tracing, zip |

## Left out on purpose

| Feature | Origin | Reason |
|---|---|---|
| Sony Publishing Tools / SDK toolkit engine | B | Proprietary Sony software; B ships it, we cannot license it |
| PS4 packaging (`orbis-pub-cmd`) | B | Out of scope, same licence problem |
| Import-table audit and per-title fixes, PS5 Pro fixes | A | Closed source; no public specification |
| Bundled fakelib / system libraries | A | Sony libraries, not redistributable |
| DLC emulator setup, skip-PSN mode | A | Unlocks content or bypasses online checks; not part of backporting your own game |
| Online metadata restore from Sony servers | B | Not requested; downloads Sony content |
| FTP, save resigning, ZSTD packs | B | Not requested |
| Delta update packages | B | Needs the Sony engine |
| `.exfat` / `.ffpfsc` / `.ffpkg` sources | B | Roadmap; extracted folders only for now |
