# Dennoly: one small image with the server and the built web app.
#   docker build -f deploy/Dockerfile -t dennoly .

# ---- web app ----
FROM node:22-bookworm-slim AS web
RUN npm install -g pnpm@11.5.2
WORKDIR /src/web
COPY web/package.json web/pnpm-lock.yaml web/pnpm-workspace.yaml ./
RUN pnpm install --frozen-lockfile
COPY web/ ./
RUN pnpm build

# ---- server ----
FROM rust:1-bookworm AS server
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY crates ./crates
RUN cargo build --release -p dennoly-server

# ---- runtime ----
FROM debian:bookworm-slim
RUN apt-get update \
 && apt-get install -y --no-install-recommends ca-certificates tini tzdata \
 && rm -rf /var/lib/apt/lists/* \
 && useradd --system --uid 1000 --home /data dennoly \
 && mkdir -p /data && chown dennoly /data
COPY --from=server /src/target/release/dennoly /usr/local/bin/dennoly
COPY --from=web /src/web/build /app/web
# India by default; "today" decides what can be marked and paid. Override with TZ.
ENV TZ=Asia/Kolkata \
    DENNOLY_DATA_DIR=/data \
    DENNOLY_WEB_DIR=/app/web \
    DENNOLY_BIND=0.0.0.0:8890 \
    RUST_LOG=dennoly=info,tower_http=warn
USER dennoly
VOLUME /data
EXPOSE 8890
HEALTHCHECK --interval=30s --timeout=5s --start-period=10s --retries=3 CMD ["dennoly", "healthcheck"]
ENTRYPOINT ["/usr/bin/tini", "--"]
CMD ["dennoly"]
