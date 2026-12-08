# syntax=docker/dockerfile:1

# ---------- 1. Rust server ----------
FROM rust:1-slim-trixie AS rust-builder
WORKDIR /build
COPY . .
RUN cargo build --release -p ps5pkg-server

# ---------- 2. Web frontend ----------
FROM node:24-slim AS web-builder
WORKDIR /build
COPY package.json package-lock.json ./
RUN npm ci
COPY index.html tsconfig.json vite.config.ts ./
COPY src/ src/
RUN npm run build

# ---------- 3. Runtime ----------
FROM debian:trixie-slim
RUN apt-get update \
 && apt-get install -y --no-install-recommends ca-certificates curl libicu76 libstdc++6 \
 && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY --from=rust-builder /build/target/release/ps5pkg-server /usr/local/bin/ps5pkg-server
COPY --from=web-builder /build/dist /app/dist
ENV PS5PKG_DIST=/app/dist \
    PS5PKG_DATA_DIR=/data \
    PORT=33303
VOLUME ["/data"]
EXPOSE 33303
HEALTHCHECK --interval=30s --timeout=5s --start-period=10s \
  CMD curl -fsS http://127.0.0.1:33303/api/health || exit 1
ENTRYPOINT ["ps5pkg-server"]
