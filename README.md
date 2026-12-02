# PS5PKG: PS5 backport and FPKG builder

A desktop app that backs up an extracted PS5 game dump, lowers the SDK version of its executables in a separate working copy, restores any of it, and builds a debug package. It does not change your game files. By default it adds one work folder, `_PS5PKG`, inside the game folder. The one action that removes game files is the cleanup you start yourself after a build.

Use it only with games and consoles you are entitled to use.

## Status on 2026-12-01

| Area | State |
|---|---|
| Scan, library, backup, working copy, modifications, restore, queue, logs | Implemented. Automated tests pass on macOS arm64 with made-up files |
| SDK-version backport | Patching executables is tested on made-up files only, never on a console |
| Packaging with your own `fpkg-cli` | Release 3.3.0 on macOS arm64. Made-up packages verified locally and on an SMB share. One full-size build passed the file comparison, and its owner reported that it installs and runs (one title, one console) |
| Packaging with the LibProsperoPkg helper | Does not work. It builds a file but cannot read it back, so verification fails |
| macOS arm64 app | Builds with a `.dmg` and a portable `.zip`. Ad-hoc signed, not notarized |
| Windows x64 | Built on GitHub with an installer (2026-12-01). Tests pass there, except the `fpkg-cli` adapter tests, which run on Unix only. Not yet run on a Windows PC, and `fpkg-cli` on Windows is untested |
| Linux, macOS Intel | Not built or tested. `build.yml` covers them but has never run |

Automated tests use only made-up files. The console result above says nothing about other games or firmware.

## What it does not do

- Decrypt anything. Encrypted or compressed executables need a decrypted copy in `decrypted/<same path>`. A dump decrypted elsewhere is patched in place.
- Include Sony software, system libraries or keys of its own. You supply any fakelib files.
- Make a game run. Many games need library replacements or code fixes beyond the SDK number.
- Read `.exfat`, `.ffpfsc` or `.ffpkg` images, or build update and DLC packages.

## Build the app

Needs Rust (stable), Node 24 and the [Tauri system requirements](https://tauri.app/start/prerequisites/).

```bash
npm ci
```

```bash
npx tauri build
```

The macOS app is written to `target/release/bundle/macos/PS5PKG.app`. For development, use `npx tauri dev`.

To also build the installer image (`CI=true` keeps Finder windows from opening):

```bash
CI=true npx tauri build --bundles app,dmg
```

The app is ad-hoc signed and not notarized, so another Mac will warn before opening a downloaded copy.

## Windows

Run the **windows** workflow in the repository's Actions tab, then download the `ps5pkg-windows-x64` artifact. It holds an installer (`PS5PKG_0.1.0_x64-setup.exe`) and the program on its own. Neither is signed, so Windows SmartScreen will warn. Artifacts expire after a while; run the workflow again for a new one. The first build downloads the packaging engine by itself, so the PC needs internet access once.

## The packaging engine (fpkg-cli)

This is the default packaging engine. On Windows and macOS the app downloads PSVIETHOA FPKG Builder 3.3.0 from its release page the first time a build needs it (about 220 MB, checked against the release's SHA-256) and keeps it in its data folder. You do not install or choose anything. The project does not include it. The rest of this section is for choosing your own copy in **Settings**, which takes priority.

1. Download [PSVIETHOA FPKG Builder](https://github.com/thanhsondev/PSVIETHOA-FPKG-Builder/releases) for your system and unpack it, following its install notes. This project does not download or include it.
2. On macOS, the release is not signed by an identified developer, so macOS stops the downloaded tool. Compare the download's SHA-256 with the one on the release page. If you then decide to trust it, remove the download mark from that folder yourself. This turns off macOS's download check for those files.

   ```bash
   xattr -dr com.apple.quarantine "/path/to/fpkg-cli-folder"
   ```

3. In **Settings**, choose the `fpkg-cli` file and save. The status panel should show a version.
4. In **FPKG Builder**, check the engine and build.

The app always runs it with `--no-sony-sdk --backend=builtin`, so it does not use the Sony tools that the download also contains. A package counts only after it is unpacked and compared with the staged files. The report lists these accepted differences:

- Files under `sce_sys/` that the tool rewrites, such as `param.json`, are not content-verified.
- An executable with the older SELF header comes out with the current 4-byte header. Every other byte must match.
- The tool leaves `fakelib/libSceAmpr.sprx` and `fakelib/libScePlayGo.sprx` out of packages. A game that needs one of them will not have it.

Its temporary folder goes on the local disk, because network shares cannot hold the links it creates. If your dump has raw ELF executables, the library helper is needed to fake-sign them first.

## Build the library helper

Optional. Only fake signing and the second packaging engine need it. Requires git and the .NET 10 SDK.

```bash
scripts/build-engine.sh
```

On Windows use `scripts/build-engine.ps1`. The result is `engine/dist/ps5pkg-engine.dll`. In the app, choose that file under **Settings → Library helper**. Development builds find it by themselves. The compiled helper contains the upstream library's key material, so keep it to yourself.

## Use

1. Press **Add game folder**, or drop folders on the window. Any folder with `eboot.bin` or `sce_sys/param.json` is found. This is a quick scan that reads only the metadata and the `eboot.bin` header, so about 100 games on a network share take seconds. Sizes and the full module list show as not measured until you press **Rescan** on a game, which lists every file and is slow on a network share.
2. In **Backport**, pick the target SDK, read the plan and press **Start backport**. A backup is made and verified first.
3. In **Modifications**, see every changed file with sizes, hashes, time and the operation that changed it. Compare or restore files, or copy a folder of changes over the working copy.
4. In **Restore Manager**, restore everything, selected files or an earlier snapshot. A preview comes first, and the state being replaced is saved.
5. In **FPKG Builder**, check the preflight list, then build.

For several games at once, tick them in **Game Library**, pick the target SDK and press **Backport + Build FPKG**. Each game gets one queued job that backs up, backports and builds. A game already at the target is built without a backport. If a game's backport fails, nothing is built for it and the other games carry on. The job uses the default engine and output folder, and it fails rather than replace an existing package.

Each game's backups, working copy and packages are kept in `_PS5PKG/` inside the game folder. Scans, backups and packages leave that folder out. It grows to several times the game's size, and copying the game folder to a console copies it too. You can switch to one library folder (`PS5-Backport/` in your home folder) in Settings.

## Delete everything but the package

After a verified build, **Delete all but PKG…** appears on the game in **Game Library** and in **Package Manager**. It permanently deletes the original game dump, the backups, the working copy and the snapshots. It keeps every `.pkg` file, moves the verified one to the top of the game folder, and removes the game from the library. A confirmation lists what goes and what stays. Nothing is deleted if the package checksum no longer matches, another game folder lies inside, or jobs for the game are waiting. Install the package on your console first: after this you would need to dump the game again.

For portable mode, put a file named `portable.txt` beside the executable. Settings are then kept in a `data/` folder there.

## Tests

```bash
cargo test --workspace
```

To include the helper tests, set `PS5PKG_ENGINE` to the built DLL. One round-trip test is ignored until a library version can read its own packages.

## Documents

[docs/](docs/) holds the repository analysis, architecture, feature mapping, backport and packaging workflows, dependencies and licences, and the roadmap.

## Licence

`engine/` is GPL-3.0-or-later because it links LibProsperoPKG. No licence has been chosen for the rest yet.
