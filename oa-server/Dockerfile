# syntax=docker/dockerfile:1.6
# ── Rust 主体多阶段构建 ──
# 阶段 1：构建（Rust 1.78+ + sqlx offline）
# 阶段 2：运行（debian-slim，~80 MB）

FROM rust:1.93-slim-bookworm AS builder

# 系统依赖：rustls / sqlite3 编译需要
RUN apt-get update && apt-get install -y --no-install-recommends \
        pkg-config libssl-dev ca-certificates curl \
    && rm -rf /var/lib/apt/lists/*

# crates.io 国内直连不稳（static.crates.io 常超时/被墙），改用 USTC 稀疏镜像源
RUN mkdir -p $CARGO_HOME && printf '%s\n' \
    '[source.crates-io]' \
    'replace-with = "ustc"' \
    '' \
    '[source.ustc]' \
    'registry = "sparse+https://mirrors.ustc.edu.cn/crates.io-index/"' \
    '' \
    '[net]' \
    'retry = 5' \
    > $CARGO_HOME/config.toml

WORKDIR /build

# 复制 workspace 元数据先（缓存层）
COPY Cargo.toml Cargo.lock ./
COPY crates ./crates
COPY config ./config
COPY migrations ./migrations
# MySQL 版的 sqlx::migrate! 编译期嵌入此目录，故两套迁移都需在构建上下文内。
COPY migrations-mysql ./migrations-mysql

# 后端选择：默认 sqlite；构建 MySQL 版镜像用 --build-arg DB_BACKEND=mysql。
ARG DB_BACKEND=sqlite
# 编译 release（启用 sqlx offline）
ENV SQLX_OFFLINE=true
RUN if [ "$DB_BACKEND" = "mysql" ]; then \
        echo "▶ 构建 MySQL 后端" && \
        cargo build --release --no-default-features --features mysql --bin oa-server; \
    else \
        echo "▶ 构建 SQLite 后端（默认）" && \
        cargo build --release --bin oa-server; \
    fi

# ── 运行镜像 ──
FROM debian:bookworm-slim AS runtime

RUN apt-get update && apt-get install -y --no-install-recommends \
        ca-certificates libssl3 curl \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --create-home --uid 1001 oa

WORKDIR /app
COPY --from=builder /build/target/release/oa-server /app/oa-server
COPY --from=builder /build/config                  /app/config
COPY --from=builder /build/migrations              /app/migrations

# 数据持久化目录
RUN mkdir -p /app/data && chown -R oa:oa /app
USER oa

EXPOSE 8080

# K8s readinessProbe 用
HEALTHCHECK --interval=15s --timeout=3s --start-period=20s --retries=3 \
    CMD curl -fsS http://127.0.0.1:8080/api/v1/readyz || exit 1

ENV RUST_LOG=info
CMD ["/app/oa-server"]
