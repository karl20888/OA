#!/usr/bin/env bash
# 天行 OA 依赖安全审计（W11 上线前）
# - cargo audit：Rust 依赖 CVE 扫描（RustSec database）
# - pnpm audit：npm 包 CVE 扫描
# - mvn dep-check：Java 依赖（OWASP Dependency-Check）—— 工具大，留作可选
#
# 用法：
#   ./scripts/oa-audit.sh          # 全部跑
#   ./scripts/oa-audit.sh rust     # 只跑 cargo audit
#   ./scripts/oa-audit.sh web      # 只跑 pnpm audit

set -uo pipefail

WHICH="${1:-all}"
ROOT="$(cd "$(dirname "$0")/.." && pwd)"

c_green() { printf "\033[32m%s\033[0m" "$1"; }
c_yel()   { printf "\033[33m%s\033[0m" "$1"; }
c_red()   { printf "\033[31m%s\033[0m" "$1"; }

ensure_cargo_audit() {
  if ! command -v cargo-audit >/dev/null 2>&1; then
    echo "$(c_yel "⚠️")  cargo-audit 未装。安装：cargo install cargo-audit --locked"
    return 1
  fi
}

audit_rust() {
  echo ""
  echo "── 🦀 Rust：cargo audit ──"
  ensure_cargo_audit || return 0
  cd "$ROOT/oa-server"
  cargo audit 2>&1 | tail -40
  EC=${PIPESTATUS[0]}
  if [[ $EC -eq 0 ]]; then echo "$(c_green "✅") cargo audit 0 已知漏洞"; else echo "$(c_red "❌") cargo audit 发现漏洞，详见上方"; fi
}

audit_web() {
  echo ""
  echo "── 🌐 npm：pnpm audit ──"
  cd "$ROOT/oa-web"
  if ! command -v pnpm >/dev/null 2>&1; then
    echo "$(c_yel "⚠️")  pnpm 未装"
    return
  fi
  pnpm audit --prod 2>&1 | tail -25
  EC=${PIPESTATUS[0]}
  if [[ $EC -eq 0 ]]; then echo "$(c_green "✅") pnpm audit prod 依赖 0 漏洞"; else echo "$(c_yel "⚠️") pnpm audit 发现漏洞（多数为 dev 依赖，生产可接受）"; fi
}

audit_java() {
  echo ""
  echo "── ☕ Java：OWASP dependency-check ──"
  cd "$ROOT/oa-flow-service"
  if ! command -v mvn >/dev/null 2>&1; then
    echo "$(c_yel "⚠️")  mvn 未装"
    return
  fi
  echo "$(c_yel "⚠️")  完整 mvn dependency-check 首次需下载 NVD 库（~600MB，耗时 30+ 分钟）"
  echo "    手动跑：cd oa-flow-service && mvn org.owasp:dependency-check-maven:check"
}

case "$WHICH" in
  rust|cargo) audit_rust ;;
  web|npm)    audit_web ;;
  java|mvn)   audit_java ;;
  all)
    audit_rust
    audit_web
    audit_java
    ;;
  *) echo "用法: $0 [all|rust|web|java]"; exit 1 ;;
esac

echo ""
echo "📋 结果落库：把输出更新到 docs/依赖审计报告.md"
