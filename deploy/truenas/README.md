# PS5PKG as a TrueNAS SCALE app

PS5PKG is a self-hosted web app (a single Rust binary that also serves the UI),
so it runs as an ordinary Docker container on TrueNAS SCALE.

## Why run it on the TrueNAS box

Your games are already there. Running PS5PKG **on the NAS** instead of over an
SMB mount removes the network layer that drops reads (`os error 6` / `Device
not configured`) — the exact cause of the corrupted-copy failures. Backups and
backports then run at local array speed.

## What the 32 cores / 128 GB get you

The app processes **one game per job, jobs run in parallel**. In
Settings → set **Parallel jobs** to `8`–`16` (not 32 — the backup stage is
disk-bound and the packaging stage is CPU-bound, so 32 concurrent copies
thrash the array). Scan uses 8 threads internally. Nothing else needs tuning.

## Deploy (Custom App / docker-compose)

1. Build the image (once, on the NAS or a build host):
   ```sh
   docker build -t ps5pkg .
   ```
2. Run it, mounting two things:
   - a **data volume** for settings/database (`/data`), and
   - the **games dataset** read-only (`/games:ro`).
   See [`../../docker-compose.yml`](../../docker-compose.yml) for the exact shape.
3. In TrueNAS, either use **Apps → Launch Docker Image** with that compose
   mapping, or use **Dockge/Portainer** with the same compose file.
4. Open `http://<nas-ip>:33303` and add the game folders using their
   **container paths** (e.g. `/games/007 First Light/PPSA11386-app0`).

## Engine caveat (important)

Backup + backport are pure Rust and run on Linux. The **FPKG build step** needs
the `fpkg-cli` engine, and the project's automatic engine download currently
ships **Windows and macOS builds only** (no Linux binary). So on the NAS:

- **Backport-only pipeline works fully.**
- **To build the FPKG on the NAS**, you must supply your own Linux `fpkg-cli`
  binary, mount it into the container, and set its path in Settings.
- Otherwise: backport on the NAS, then build the FPKG on a Mac/Windows machine
  pointed at the same shared data.

## Configuration (environment)

| Variable          | Default      | Purpose                          |
| ----------------- | ------------ | -------------------------------- |
| `PS5PKG_DATA_DIR` | `./data`     | Settings, DB, working copies     |
| `PS5PKG_DIST`     | `../dist`    | Built frontend directory         |
| `PORT`            | `33303`      | HTTP listen port                 |
