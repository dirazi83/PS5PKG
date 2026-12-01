# Implementation roadmap and status

Status columns are independent: **Impl** = code written, **Tested** = automated or manual test passed on this build, **Pkg** = package verification exercised, **Console** = tried on hardware.

Updated 2026-12-01.

| Phase | Scope | Impl | Tested | Pkg | Console |
|---|---|---|---|---|---|
| 1 Foundation | Tauri shell, dashboard, folder selection, scanner, metadata | Yes | Yes (1) | n/a | n/a |
| 2 Backup | Backup, manifest, verification, resume, working copy, manager | Yes | Yes | n/a | n/a |
| 3 Backport | SDK detection, target selection, patch, report, tracking | Yes | Yes, synthetic files | n/a | **No** |
| 4 Restore | Full, selected, snapshot, recover, export | Yes | Yes | n/a | n/a |
| 5 FPKG | Two engines, preflight, build, queue, verification | Yes | Partly (2) | Helper **fails**; `fpkg-cli` verifies | Owner report, 1 title |
| 6 Advanced | Batch actions, interrupted-work recovery, diagnostics export | Yes | Yes (3) | n/a | n/a |
| 7 Release | Platform builds, installers, user guide | Partly (4) | macOS arm64 only | n/a | n/a |

1. Screens were checked in a browser against the real core through a temporary bridge; the Dashboard also in the packaged app. The owner has since added a game and run jobs in the packaged app. Drag and drop and "show in file manager" have **not** been confirmed.
2. Helper: fake signing, building and structure validation run, but reading the package back fails. `fpkg-cli` adapter: 4 tests against a stand-in script, plus synthetic packages built and verified with release 3.3.0, locally and on an SMB share. One 4.9 GB build: all 289 comparable files matched (two accepted differences, see the workflow); 3 `sce_sys` files not content-verified; the owner reports it installs and runs.
3. Batch actions were not clicked through; performance on large games was not measured.
4. README written. macOS arm64 `.app`, `.dmg` and portable `.zip` built, ad-hoc signed, not notarized. CI workflow never run. Nothing built for other systems.

## Blocking issue

LibProsperoPKG `748eabf` (and `c28be59`) builds packages that its own reader cannot open:
`Failed to decode the nwonly data-first inner image via naps_pkg_layout.dat`. Seen on synthetic inputs from a few KB to 40 MB, compressible or not (`c28be59` was tried only below 1 MB). One mixed 24 MB input also failed to build with `NAPS u2c delta value 603 exceeds the single-byte field`.

Workaround added 2026-11-30: a second engine that drives a user-installed `fpkg-cli`. It works with release 3.3.0 on made-up files. The blocking issue now affects only the library helper.

Other options, not tried: an older commit (`9084c0e`, `be79990`); a fix upstream.

## Later

- `.exfat` / `.ffpfsc` / `.ffpkg` sources
- Parallel hashing for very large games
- Developer ID signing and notarisation
- Warn when a module keeps a Sony signature authority: it patches, but may not start from a package
- List a build that failed verification so it can be re-checked without rebuilding
- Faster library status for large libraries (manifests are re-read on each refresh)
- Real-device and large-game testing
