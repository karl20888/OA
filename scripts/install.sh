#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"

echo "== 安装前端依赖 =="
cd "$ROOT/oa-web" && pnpm install

echo "== 预拉 Rust 依赖（cargo fetch） =="
cd "$ROOT/oa-server" && cargo fetch

echo "== 预拉 Java 依赖（mvn dependency:go-offline） =="
cd "$ROOT/oa-flow-service" && mvn -B dependency:go-offline -DskipTests || true

echo "✅ 安装完成"
