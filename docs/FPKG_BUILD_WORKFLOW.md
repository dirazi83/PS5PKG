# FPKG build workflow

> **Current state (2026-11-30).** The library helper cannot read back what it builds, so its builds fail at step 5 ([details](IMPLEMENTATION_ROADMAP.md#blocking-issue)). The second engine, a user-installed `fpkg-cli` 3.3.0, has built and verified made-up test packages, locally and on an SMB share, and one full-size package.

```
preflight → stage → fake-sign → build → validate → extract and compare → publish
```

## Inputs

Source (backported working copy, or the verified original backup), output folder, optional file name, passcode (default 32 zeros). Engine: one of the two below, chosen per build or by default in Settings.

| | Library helper (`ps5pkg-engine`) | User-installed `fpkg-cli` |
|---|---|---|
| Source | LibProsperoPKG, built locally | PSVIETHOA FPKG Builder release (unlicensed code; we only run it) |
| Build | JSON contract | `build --no-sony-sdk --backend=builtin --keep-ampr --keep-dump-leftovers --source= --output= --temp= --content-id= --passcode=` |
| Check | validator + extraction | `verify`, then `pkg-extract`, then `param.json` content ID |
| Fake signing | yes | no; the library helper signs in staging |
| Metadata | unchanged | rewrites `param.json` (DRM type, firmware, `versionFileUri`) |

`fpkg-cli` gets its temporary folder on the local disk (removed afterwards), because it creates links there and SMB shares cannot hold them. This is the one working file set kept outside the game folder.

The `fpkg-cli` contract was read from `CommandLine.cs` and `PackageCommands.cs` of version 3.3.0. Exit codes: 0 success, 1 bad arguments, 2 failed, 3 cancelled. Its text output is logged, not interpreted, apart from the banner, the library version and `WARNING:` lines. The passcode is passed on the command line, so other users of the computer can see it while a build runs.

## 1. Preflight

Stops the build when: the helper or the .NET runtime is missing; `eboot.bin` or `sce_sys/param.json` is missing; the content ID is malformed; any executable is an encrypted, compressed or unreadable SELF; disk space is short; or the target package exists and overwrite was not confirmed. A working copy with an unfinished operation cannot be packaged.

## 2. Staging

The chosen tree is copied to `Packages/.staging-<job>/`. Excluded: `decrypted/`, `*.bak`, `.DS_Store`, `Thumbs.db`, `._*`. The engine modifies the folder it is given, which is why it never sees the backup or the working copy.

## 3. Fake signing

Raw ELF modules in staging are converted with `ProsperoFself.MakeFself` before the build, so the staged bytes are exactly what should end up in the package.

## 4. Build

The engine writes a debug FIH image into an empty temporary folder. Its log lines are streamed to the job log. Cancelling kills the helper process.

## 5. Verification (all must pass)

1. The engine's package check passes and the content ID matches.
2. The package is fully extracted with the passcode into a temporary folder.
3. Every staged file outside `sce_sys/` is present with an identical SHA-256.
4. Files under `sce_sys/` that are stored as metadata entries, or that `fpkg-cli` rewrote, are listed in the report as **not content-verified**.
5. SHA-256 of the finished package is recorded.

Two differences are accepted from `fpkg-cli` only, because release 3.3.0 makes them on a real dump (seen 2026-11-30); both are listed in the report:

- An executable with the older SELF header `4F 15 3D 1D` comes out with `54 14 F5 EE`. The file must have the same length and every later byte must match.
- `fakelib/libSceAmpr.sprx` and `fakelib/libScePlayGo.sprx` are left out by its library. If a game needs one of them when installed as a package, it will not be there.

## 6. Publish

Only after verification is the package moved to the output folder with its `.pkg.json` report. On failure the temporary output and log are kept under `failed-<job>/` in the output folder; staging copies are removed.

## What "verified" means

The package parses, passes the engine's structural gate and unpacks to the same bytes. It is **not** proof that a console installs or runs it. The engine's checks and ours share one implementation, so a format error that the reader and writer both make would pass. Console status stays "not tested" until you record a result.

## PlayGo and UDS/UCP

The engine generates PlayGo entries and repairs stale UCP digests in staging. It does not reproduce a retail PlayGo chunk layout the way B's Sony pipeline does. Titles that depend on that layout may not install correctly.
