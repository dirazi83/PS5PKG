# Backport workflow

```
verify backup → working copy → plan → snapshot → patch → verify → report
```

## 1. Preconditions

A backup of the source passes full SHA-256 verification, and the working copy is based on it. With the "new backup before every backport" setting on, a fresh backup is made first; if the working copy is based on an older one, the backport stops and asks you to reset the working copy.

## 2. Plan (read only)

Candidates are `eboot.bin` and files ending `.elf`, `.self`, `.prx`, `.sprx`, outside `sce_sys/` and any folder starting with `fakelib` or named `decrypted`.

| File is | Action |
|---|---|
| Raw 64-bit ELF with an SDK param segment | Patch |
| SELF with plaintext, uncompressed segments, with either SELF header (`54 14 F5 EE` or the older `4F 15 3D 1D`) | Patch in place; the header is kept |
| Encrypted or compressed SELF, with a raw ELF at `decrypted/<same path>` | Replace with that ELF, then patch |
| Encrypted or compressed SELF otherwise | **Blocked.** This tool does not decrypt anything |
| ELF without a param segment (or an empty module param) | Skip, reported |
| Not an executable | Skip, reported |

Protection is decided by the stored-segment flags alone: an entry that holds program bytes
and is marked encrypted (`0x2`) or compressed (`0x8`) makes the module blocked. The
signature authority field is never consulted. A dump decrypted by another tool keeps
Sony's original signature and authority while storing plain segments, and those modules
patch exactly like fake-signed ones.

## 3. The patch

In program headers of type `0x61000001` (process param) or `0x61000002` (module param), the structure's magic is checked (`0x4942524F` or `0x3C13F4BF`) and two little-endian words are rewritten: the PS4 version at `+0x10` and the PS5 SDK version at `+0x14`.

| Target | PS5 value | PS4 value |
|---|---|---|
| 1 | `0x01000050` | `0x07590001` |
| 2 | `0x02000009` | `0x08050001` |
| 3 | `0x03000027` | `0x08540001` |
| 4 | `0x04000031` | `0x09040001` |
| 5 | `0x05000033` | `0x09590001` |
| 6 | `0x06000038` | `0x10090001` |
| 7 | `0x07000038` | `0x10590001` |
| 8 | `0x08000041` | `0x11090001` |
| 9 | `0x09000040` | `0x11590001` |
| 10 | `0x10000040` | `0x12090001` |

These are the values published by idlesauce's script. Targets above 10 are not offered because we have no verified constants for them.

A file is never raised: a module whose SDK is already at or below the target is left alone. A target above the game's own SDK is refused.

In a fake SELF the bytes are changed inside the plaintext segment. The SELF's stored digest then no longer matches the embedded module. Whether a console cares has **not** been tested here, and the report says so on every such file.

## 4. Supporting changes

- `sce_sys/param.json`: `sdkVersion` and `requiredSystemSoftwareVersion` are lowered to the target when higher. Other fields and key order are kept. The plan lists these changes. If every executable is already at or below the target, this can be the only change (some dumps arrive with lowered executables and an untouched `param.json`). It is refused when any executable is blocked.
- Optional **fakelib folder**: copied to `fakelib/` in the working copy. You provide the files. Loading them on the console needs a tool such as BackPork.
- Optional **fake-sign raw ELF files** (needs the engine helper). Packaging signs raw ELFs anyway, so this matters only when you copy loose files to the console.

## 5. Safety

Before the first write a snapshot of the working copy is taken and a `pending` journal entry saved. Each file is patched in a temporary copy and renamed into place. If any step fails, the entry stays marked failed and the snapshot restores the previous state. Blocked files stop the run unless you tick "continue with blocked files"; the result is then **partial** and the game is not marked backported.

## 6. Verification and report

Every patched file is re-read and must report the target SDK. `Backport/<operation>/backport-report.json` lists each file with action, old and new SDK, hashes before and after, and any note. `backport-files.zip` holds the changed files with their relative paths.

## What "success" means

The files were rewritten as described. It says **nothing** about whether the game runs. Games often need replacement libraries or code fixes that this tool does not provide. Console status stays "not tested" until you record a result.
