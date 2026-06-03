#!/usr/bin/env bash
# 天行 OA 简易负载测试（无需 wrk/k6 依赖）
# - 串行预热 1 次拿 token
# - 并发 N 次 GET /api/v1/healthz 计 P50/P95/P99
# - 并发 N 次 POST /api/v1/auth/login 计 P50/P95/P99（含密码哈希校验）
#
# 用法：
#   ./scripts/oa-perf.sh [并发数 N=50]
#
# 目标（路线图 W11 验收）：
#   登录 500 并发 P95 < 1s（生产 MySQL 验证；本机 SQLite + 200ms 模拟 OK）

set -euo pipefail

N="${1:-50}"
RUST_PORT=8080
TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT

c_green() { printf "\033[32m%s\033[0m" "$1"; }
c_yel()   { printf "\033[33m%s\033[0m" "$1"; }
c_red()   { printf "\033[31m%s\033[0m" "$1"; }

if ! curl -fsS "http://127.0.0.1:$RUST_PORT/api/v1/healthz" >/dev/null 2>&1; then
  echo "$(c_red "❌") oa-server 未启动，先 ./scripts/oa-dev.sh start"
  exit 1
fi

echo "🔥 oa-perf.sh：并发 N=$N"

# 计算分位
percentile() {
  local p="$1" file="$2"
  python3 -c "
import sys
nums = sorted(float(x) for x in open('$file').read().splitlines() if x.strip())
if not nums: print('—'); sys.exit(0)
idx = max(0, min(len(nums)-1, int(len(nums) * $p / 100)))
print(f'{nums[idx]:.1f}')"
}

# 1) healthz 基准
echo ""
echo "── 场景 A：GET /api/v1/healthz × $N 并发 ──"
: > "$TMP/healthz.txt"
SEC0=$(date +%s.%N)
for i in $(seq 1 "$N"); do
  ( curl -s -o /dev/null -w '%{time_total}\n' "http://127.0.0.1:$RUST_PORT/api/v1/healthz" >> "$TMP/healthz.txt" ) &
done
wait
SEC1=$(date +%s.%N)
QPS=$(python3 -c "print(f'{$N / ($SEC1 - $SEC0):.0f}')")
P50=$(percentile 50 "$TMP/healthz.txt")
P95=$(percentile 95 "$TMP/healthz.txt")
P99=$(percentile 99 "$TMP/healthz.txt")
echo "  QPS≈$QPS, P50=${P50}s, P95=${P95}s, P99=${P99}s"

# 2) login 含密码 BCrypt 校验
echo ""
echo "── 场景 B：POST /api/v1/auth/login × $N 并发（admin） ──"
: > "$TMP/login.txt"
SEC0=$(date +%s.%N)
for i in $(seq 1 "$N"); do
  (
    curl -s -o /dev/null -w '%{time_total}\n' -X POST \
      -H 'Content-Type: application/json' \
      -d '{"username":"admin","password":"Admin@123456"}' \
      "http://127.0.0.1:$RUST_PORT/api/v1/auth/login" >> "$TMP/login.txt"
  ) &
done
wait
SEC1=$(date +%s.%N)
QPS=$(python3 -c "print(f'{$N / ($SEC1 - $SEC0):.0f}')")
P50=$(percentile 50 "$TMP/login.txt")
P95=$(percentile 95 "$TMP/login.txt")
P99=$(percentile 99 "$TMP/login.txt")
echo "  QPS≈$QPS, P50=${P50}s, P95=${P95}s, P99=${P99}s"
if python3 -c "import sys;sys.exit(0 if float('$P95') < 1.0 else 1)"; then
  echo "  $(c_green "✅") 登录 P95 < 1s（生产期望）"
else
  echo "  $(c_yel "⚠️") 登录 P95 ≥ 1s（dev BCrypt cost=10，生产前调参 / 加 PgPool）"
fi

# 3) readyz 细粒度
echo ""
echo "── 场景 C：GET /api/v1/readyz（细粒度依赖探测）──"
READYZ=$(curl -fsS "http://127.0.0.1:$RUST_PORT/api/v1/readyz")
echo "  $READYZ"
echo "$READYZ" | python3 -m json.tool 2>/dev/null || true

echo ""
echo "$(c_green "✅") 压测完成。如需更高并发：./scripts/oa-perf.sh 500"
