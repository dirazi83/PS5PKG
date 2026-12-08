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

## Deploy

1. Build the image on GitHub: run the **docker** workflow in the repository's
   Actions tab. It pushes `ghcr.io/dirazi83/ps5pkg:latest` (private, like the repo).
2. Let TrueNAS pull it: create a GitHub token (classic) with only the
   `read:packages` scope, then in TrueNAS add a Docker registry login for
   `ghcr.io` with your GitHub user name and that token.
3. Install it with [`../../docker-compose.yml`](../../docker-compose.yml)
   (Apps → Discover Apps → Custom App → Install via YAML). Change
   `/mnt/tank/games` to your games dataset.
4. Open `http://<nas-ip>:33303` and add the game folders by their container
   paths, e.g. `/games/007 First Light/PPSA11386-app0`.

## Packaging engine

The first build downloads PSVIETHOA FPKG Builder 3.3.0 (Linux x64, about
160 MB, checked against its published SHA-256) into `/data`, so the NAS needs
internet access once. Nothing to install. To use your own copy instead, mount
it and choose its `fpkg-cli` in Settings.

## Configuration (environment)

| Variable          | Default      | Purpose                          |
| ----------------- | ------------ | -------------------------------- |
| `PS5PKG_DATA_DIR` | `./data`     | Settings, DB, working copies     |
| `PS5PKG_DIST`     | `../dist`    | Built frontend directory         |
| `PORT`            | `33303`      | HTTP listen port                 |
