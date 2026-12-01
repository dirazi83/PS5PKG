# Repository analysis

Checked on 2026-11-30. Repositories were cloned and read; nothing from them is copied into this project.

## A. kerrdec97/PS5-Backport-GUI

Latest build: `testing-0.3.5-test6` (2026-11-29). **Closed source.** The repository holds only documentation, a screenshot and release binaries. Its licence is proprietary: no redistribution, no derivative works, no reverse engineering. We did not download or inspect the binaries. Everything below comes from `README.md`, `CHANGELOG.md`, `docs/*.md`, `PRIVACY.md` and `THIRD_PARTY_NOTICES.txt`.

| Topic | Documented behaviour |
|---|---|
| Platforms | Windows 10/11 x64, Linux x86_64 (AppImage, tar.gz), macOS arm64 and x86_64 (11+) |
| Game detection | A folder with `eboot.bin` at its root; scan depth 6 by default |
| Metadata | Title, PPSA ID, version, SDK, required firmware from `sce_sys/param.json`; folder name as fallback |
| Target SDK | SDK 4 is the baseline for FW 4.xx. SDK 5–13 are marked experimental. A target above the game's own SDK is refused unless explicitly allowed |
| Backport steps | Rewrite SDK version of every executable, fake-sign, add a "fakelib" provider set |
| Automatic fixes | Audits imports against firmware tables (FW 4.03–13.60) and applies per-title fix families. Proprietary; not reproducible from public information |
| Originals | Zip of only the replaced files; SHA-256 manifest per run; nothing overwritten |
| Apply to folder | Optional; journalled, rolls back on failure, restore from menu |
| Batch | Sequential, per-game status, retry failed, cancel |
| Errors reported | Target SDK too high, signer cannot rewrite a format, still-encrypted executables, destination folder problems, interrupted apply |
| Compatibility reporting | Result levels from "Build completed" to "Hardware launch tested". No percentage is published |
| CLI | None documented |
| Extras | AMPR/PlayGo library swap, DLC emulator setup, offline (skip PSN) mode, PS5 Pro fixes, console log capture, log export |

Open-source work it credits, which we studied instead:

| Project | Licence | Role |
|---|---|---|
| BestPig/BackPork | GPL-3.0 | Console payload that mounts a game's `fakelib/` over the system library path |
| idlesauce `ps5_elf_sdk_downgrade.py` (gist) | none stated | The SDK-version patching approach and version constants |
| Nazky/Auto-Backpork | none stated | Python pipeline around the above |
| drakmor/make_fself | GPL-3.0 | Fake signing |
| drakmor/backport-helper | GPL-3.0 | Console-side hook library |

## B. thanhsondev/PSVIETHOA-FPKG-Builder

Version 3.3.0 (commit `223f7f2`, 2026-11-29). C# / .NET 10, Avalonia 11 UI, xUnit tests. **No licence file for the application code**, so all rights are reserved by its authors.

### Layout

| Project | Contents |
|---|---|
| `src/PsViethoa.FpkgBuilder.Core` | All engines and services (about 34k lines) |
| `src/PsViethoa.FpkgBuilder.App` | Avalonia MVVM UI (about 23k lines) |
| `src/PsViethoa.FpkgBuilder.Cli` | `fpkg-cli` |
| `tests/PsViethoa.FpkgBuilder.Tests` | xUnit tests with synthetic fixtures; some need the real toolkits and Wine |
| `libs/` | Prebuilt third-party binaries |
| `scripts/publish-*.sh` | Packaging per platform |

### Which component does what (all under `Core/Services` unless noted)

| Operation | Classes / tools |
|---|---|
| Request validation | `BuildPreparer`, `ContentIdHelper`, `VersionHelper`, `DiskSpaceAdvisor` |
| Build orchestration | `BuildEngine` (wraps `LibProsperoPkg.dll`), `ProgressTracker`, `PhaseCatalog`, `SleepInhibitor` |
| Sony SDK pipeline | `SonySdkBuilder`, `SonySdkRunner` (runs `prospero-pub-cmd.exe img_create`, via Wine off Windows), `SonySdkToolchain`, `SonySdkProject` (GP5 generation), `SonySdkConverter` |
| Update packages | `SonySdkPatchReference`, `SonySdkReferenceProbe` (`img_create --ref_pkg_path`) |
| PKG inspection / extraction | `PackageInspector`, `PackageReader` |
| Verification | `PackageVerifier` (FIH header, signed byte, outer PFS mode, `ProsperoPackageArchive` quick/full checks) |
| Metadata | `MetadataReader`, `ParamJsonPatch`, `MetadataRestore` (downloads `*_sc.pkg` from Sony's servers) |
| PlayGo | `SonySdkPlayGo`, `SonySdkPlayGoSource`, `PlayGoCleanup` |
| UDS/UCP | `SonySdkUds`, `UcpInspector` |
| Image sources | `ExFat/` (exFAT, UFS2, PFS readers; Dokan and `hdiutil` mounting) |
| Source protection | `SourceMirror`, `OutputConflict`, `SourceUntouchedTests` |
| Queue | `App/ViewModels/QueueViewModel.cs` (UI layer) |
| PS4 | `Ps4/` with `LibOrbisPkg.dll` and `orbis-pub-cmd.exe` |
| Outside our scope | `Ftp/`, `Saves/`, `Zstd/`, DLC emulator tools |

### CLI contract (`src/PsViethoa.FpkgBuilder.Cli/CommandLine.cs`)

`fpkg-cli build|inspect|verify|pkg-info|pkg-list|pkg-extract|info …`; exit codes `0` success, `1` invalid arguments, `2` failed, `3` cancelled; output is localised human-readable text (`--lang`), not machine-readable. The default build backend is the Sony SDK; `--no-sony-sdk` selects the built-in engine.

### Bundled binaries and what they mean for us

| File | What it is | Can we ship it? |
|---|---|---|
| `libs/sony-sdk/**`, `libs/libScePubTools.dll` | Sony PS5 Publishing Tools 2.79 | **No.** Sony proprietary |
| `libs/orbis-pub/**` | Patched Sony PS4 publishing tool | **No** |
| `libs/LibProsperoPkg.dll` | Binary build of the PS5 package library | No licence ships with this copy; use the GPL source instead |
| `libs/LibOrbisPkg/` | LGPL-3.0, source included | PS4 only, not needed |
| `libs/ampr/*.sprx` | GPL-3.0 console libraries | Not needed |

## C. SvenGDK/LibProsperoPKG (the engine behind B)

GPL-3.0-or-later, source available, `net10.0`, no NuGet dependencies. Pinned at `748eabf1b7d17819528cabf367d8e27109d8fce3` (2026-09-12). It compiles on macOS arm64 (checked 2026-11-30, 0 errors).

Used here: `ProsperoPackageBuilder.Build`, `ProsperoFself.MakeFself`, `ProsperoPkgValidator.Validate`, `ProsperoPackageExtractor.Extract`.

Behaviour that shaped our design:

- `Build` **writes into its source folder** (generates `param.json`, fake-signs in place and restores afterwards, repairs UCP digests). We only ever give it a staging copy.
- The output name is derived from content ID and version, so we build into an empty temporary folder and move the result ourselves.
- It embeds debug key material and a `right.sprx` module of unclear origin. We do not vendor or redistribute the library; each user builds it locally.
- Its own documentation says console acceptance depends on console mode and firmware.

It is newer and further ahead than the `drakmor/LibProsperoPKG` fork (2026-08-28).

Found when running it (2026-11-30): it calls `SHA3_256` directly, which .NET does not provide on macOS; and its package reader cannot open the packages its builder writes. See the roadmap's blocking issue.

## Conclusions

1. A has no usable code. We reimplement the **publicly known** SDK-version patch and leave out its proprietary import audit and per-title fixes.
2. B cannot be copied (no licence), and its default engine needs leaked Sony tools. Its design choices (staging copy, verify before success, never overwrite) are good practice and we follow them independently.
3. C is the one properly licensed package engine. It runs as an isolated helper process.
