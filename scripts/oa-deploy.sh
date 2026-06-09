#!/usr/bin/env bash
# 天行 OA 远程部署脚本（本地构建 → save → 投送 → load → compose up）
#
# 为何这样设计：目标服务器通常连不上 Docker Hub（registry-1.docker.io DNS 超时），
# 无法在远端 `docker build`；故在本地（有外网）构建镜像，docker save 打包，
# rsync 投送，远端 docker load，再 `docker compose up -d --no-build` 拉起。
#
# 用法：
#   ./scripts/oa-deploy.sh check                    环境体检（本地 docker / ssh / 远端可达）
#   ./scripts/oa-deploy.sh setup-key                互拷 SSH 公钥，之后免密部署（推荐先做）
#   ./scripts/oa-deploy.sh init                     首次部署：推全量源码 + 生成远端 .env(强密钥) + 全量 deploy
#   ./scripts/oa-deploy.sh deploy [服务...]          ★增量部署：构建+投送+起+验证（不带服务名=全部）
#   ./scripts/oa-deploy.sh build  [服务...]          仅本地构建镜像
#   ./scripts/oa-deploy.sh ship   [服务...]          仅 save+投送+load（含同步 compose/Dockerfile/config，不动远端 .env）
#   ./scripts/oa-deploy.sh up                        仅远端 compose up -d --no-build
#   ./scripts/oa-deploy.sh verify                    远端健康 + 登录 + 跨服务流程代理验证
#   ./scripts/oa-deploy.sh status                    远端容器状态
#   ./scripts/oa-deploy.sh logs   [服务]             远端日志 tail -f
#   ./scripts/oa-deploy.sh restart[服务]             远端重启
#   ./scripts/oa-deploy.sh down   [--volumes]        远端停（--volumes 连数据卷一起删）
#
# 服务名（可用别名）：  server|rust  flow|java  web|vue
#
# ★增量部署示例（后续迭代开发主力用法）：
#   只改了 Rust 后端：     ./scripts/oa-deploy.sh deploy server
#   只改了前端：           ./scripts/oa-deploy.sh deploy web
#   改了后端+前端：        ./scripts/oa-deploy.sh deploy server web
#   本地 docker 层缓存令未变部分秒过；只 save/投送/load/重建被点名的服务，传输与停机最小化。
#
# 配置（环境变量覆盖；默认指向当前演示服务器）：
#   OA_DEPLOY_HOST=192.168.110.70   OA_DEPLOY_USER=tighnari   OA_DEPLOY_SSH_PORT=22
#   OA_DEPLOY_DIR=tianxing-oa（远端 home 下目录）  OA_DEPLOY_PROJECT=tianxing-oa（compose -p）
#   OA_WEB_PORT=8090（对外端口；8088 常被占）
#
# 鉴权（按序自动选择，密码绝不写进脚本）：
#   1) 若已配 SSH 免密（见 setup-key）→ 直接用 ssh key；
#   2) 否则若设了 SSHPASS 环境变量（或存在 scripts/.deploy.env 内 export SSHPASS=...）→ 用 sshpass；
#   3) 否则交互式提示输入密码。
set -uo pipefail

# ── 配置 ──
ROOT="${OA_ROOT:-$(cd "$(dirname "$0")/.." && pwd)}"
HOST="${OA_DEPLOY_HOST:-192.168.110.70}"
USER_="${OA_DEPLOY_USER:-tighnari}"
PORT="${OA_DEPLOY_SSH_PORT:-22}"
RDIR="${OA_DEPLOY_DIR:-tianxing-oa}"          # 远端相对 home
PROJECT="${OA_DEPLOY_PROJECT:-tianxing-oa}"
WEB_PORT="${OA_WEB_PORT:-8090}"
DB_BACKEND="${OA_DB_BACKEND:-sqlite}"         # sqlite | mysql：mysql 时 server 镜像带 --build-arg、远端起 mysql 服务
WORK="$ROOT/.deploy"                          # 本地工作区（已 gitignore）
mkdir -p "$WORK"

# 载入可选的本地凭据文件（gitignore）：可在其中 export SSHPASS=...
[ -f "$ROOT/scripts/.deploy.env" ] && source "$ROOT/scripts/.deploy.env"

# 服务表：别名 → "镜像标签|构建上下文|compose服务名"
declare -A SVC=(
  [server]="tianxing/oa-server:dev|$ROOT/oa-server|oa-server"
  [flow]="tianxing/oa-flow-service:dev|$ROOT/oa-flow-service|oa-flow-service"
  [web]="tianxing/oa-web:dev|$ROOT/oa-web|oa-web"
)
alias_of(){ case "$1" in rust) echo server;; java) echo flow;; vue) echo web;; server|flow|web) echo "$1";; *) echo "";; esac; }

C_G='\033[0;32m'; C_R='\033[0;31m'; C_Y='\033[0;33m'; C_B='\033[0;34m'; C_0='\033[0m'
info(){ echo -e "${C_B}▶${C_0} $*"; }
ok(){   echo -e "${C_G}✔${C_0} $*"; }
warn(){ echo -e "${C_Y}!${C_0} $*"; }
die(){  echo -e "${C_R}✗${C_0} $*" >&2; exit 1; }

# ── SSH/RSYNC 鉴权封装（清代理，LAN 直连）──
NOPROXY=(env -u http_proxy -u https_proxy -u HTTP_PROXY -u HTTPS_PROXY -u all_proxy -u ALL_PROXY)
SSH_OPTS=(-o StrictHostKeyChecking=accept-new -o ConnectTimeout=10 -p "$PORT")
AUTH=""   # key | sshpass | ask
_detect_auth(){
  [ -n "$AUTH" ] && return 0
  if "${NOPROXY[@]}" ssh "${SSH_OPTS[@]}" -o BatchMode=yes -o PreferredAuthentications=publickey \
       "$USER_@$HOST" true 2>/dev/null; then AUTH=key; return 0; fi
  if [ -z "${SSHPASS:-}" ]; then
    if command -v sshpass >/dev/null 2>&1; then
      read -rs -p "SSH 密码（$USER_@$HOST）: " SSHPASS; echo; export SSHPASS
    else die "需要 sshpass 或 SSH 免密。装 sshpass 或先跑 setup-key。"; fi
  fi
  command -v sshpass >/dev/null 2>&1 || die "设置了 SSHPASS 但未装 sshpass"
  AUTH=sshpass
}
RSH(){ # 远端执行：RSH '命令...'  或  RSH 'bash -s' <<'EOF'
  _detect_auth
  if [ "$AUTH" = key ]; then "${NOPROXY[@]}" ssh "${SSH_OPTS[@]}" "$USER_@$HOST" "$@";
  else "${NOPROXY[@]}" sshpass -e ssh "${SSH_OPTS[@]}" -o PubkeyAuthentication=no "$USER_@$HOST" "$@"; fi
}
RSYNC(){ # RSYNC <本地> <远端相对home路径>
  _detect_auth
  local rsh
  if [ "$AUTH" = key ]; then rsh="ssh -p $PORT -o StrictHostKeyChecking=accept-new";
  else rsh="sshpass -e ssh -p $PORT -o StrictHostKeyChecking=accept-new -o PubkeyAuthentication=no"; fi
  "${NOPROXY[@]}" rsync -az "$@" -e "$rsh"
}

# ── 解析服务参数 → 规范名列表（无参=全部）──
resolve_svcs(){
  local out=() a n
  if [ $# -eq 0 ]; then echo "server flow web"; return; fi
  for a in "$@"; do n="$(alias_of "$a")"; [ -z "$n" ] && die "未知服务：$a（用 server|flow|web）"; out+=("$n"); done
  echo "${out[@]}"
}

# ── 子命令 ──
cmd_check(){
  info "本地 docker"; docker version >/dev/null 2>&1 && ok "docker 可用" || die "本地无 docker"
  command -v rsync >/dev/null 2>&1 && ok "rsync 可用" || die "缺 rsync"
  info "远端可达 + docker";
  _detect_auth
  RSH 'echo ok && docker version >/dev/null 2>&1 && echo "remote-docker-ok"' | grep -q remote-docker-ok \
    && ok "远端 $USER_@$HOST docker 可用（鉴权=$AUTH）" || die "远端不可达或无 docker"
  RSH "test -d ~/$RDIR && echo exists" | grep -q exists \
    && ok "远端目录 ~/$RDIR 已存在" || warn "远端 ~/$RDIR 不存在 —— 请先跑：$0 init"
}

cmd_setup_key(){
  command -v ssh-keygen >/dev/null 2>&1 || die "缺 ssh-keygen"
  [ -f ~/.ssh/id_ed25519.pub ] || [ -f ~/.ssh/id_rsa.pub ] || { info "生成 SSH 密钥"; ssh-keygen -t ed25519 -N "" -f ~/.ssh/id_ed25519; }
  local pub; pub=$(cat ~/.ssh/id_ed25519.pub 2>/dev/null || cat ~/.ssh/id_rsa.pub)
  info "拷贝公钥到 $USER_@$HOST（需输一次密码）"
  AUTH=sshpass; [ -z "${SSHPASS:-}" ] && { read -rs -p "SSH 密码: " SSHPASS; echo; export SSHPASS; }
  "${NOPROXY[@]}" sshpass -e ssh "${SSH_OPTS[@]}" -o PubkeyAuthentication=no "$USER_@$HOST" \
    "mkdir -p ~/.ssh && chmod 700 ~/.ssh && grep -qF '$pub' ~/.ssh/authorized_keys 2>/dev/null || echo '$pub' >> ~/.ssh/authorized_keys && chmod 600 ~/.ssh/authorized_keys" \
    && ok "公钥已安装，之后免密部署" || die "安装公钥失败"
}

cmd_build(){
  local svcs; svcs=$(resolve_svcs "$@")
  for s in $svcs; do IFS='|' read -r tag ctx _ <<<"${SVC[$s]}"
    local bargs=()
    if [ "$s" = server ] && [ "$DB_BACKEND" = mysql ]; then
      bargs=(--build-arg DB_BACKEND=mysql); info "构建 $s → $tag（MySQL 后端）"
    else info "构建 $s → $tag"; fi
    docker build ${bargs[@]+"${bargs[@]}"} -t "$tag" "$ctx" || die "构建 $s 失败"; ok "$s 构建完成"
  done
}

# 同步 compose/Dockerfile/config 到远端（不覆盖远端 .env，不传 target/node_modules 等）
_sync_code(){
  info "同步源码/配置到 ~/$RDIR（保留远端 .env）"
  RSYNC --delete \
    --exclude='target/' --exclude='node_modules/' --exclude='dist/' --exclude='.vite/' \
    --exclude='.git/' --exclude='*.log' --exclude='oa-server/data/' --exclude='.deploy/' \
    --exclude='.env' --exclude='backups/' --exclude='.omc/' \
    "$ROOT/" "$USER_@$HOST:$RDIR/"
}

cmd_ship(){
  local svcs; svcs=$(resolve_svcs "$@")
  local tags=() tar="$WORK/oa-images.tar"
  for s in $svcs; do IFS='|' read -r tag _ _ <<<"${SVC[$s]}"; tags+=("$tag"); done
  _sync_code
  info "打包镜像：${tags[*]}"
  docker save "${tags[@]}" -o "$tar" || die "docker save 失败"
  local sz; sz=$(du -h "$tar" | cut -f1); info "投送 $sz → 远端"
  RSYNC --info=progress2 "$tar" "$USER_@$HOST:$RDIR/oa-images.tar"
  info "远端 docker load"
  RSH "cd ~/$RDIR && docker load -i oa-images.tar && rm -f oa-images.tar" || die "远端 load 失败"
  rm -f "$tar"; ok "镜像投送完成"
}

# 确保远端 .env（首次生成强随机 JWT secret + 端口；已存在则不动）
_ensure_remote_env(){
  RSH "cd ~/$RDIR && if [ ! -f .env ]; then umask 077; \
      if command -v openssl >/dev/null 2>&1; then S=\$(openssl rand -hex 48); else S=\$(tr -dc 'a-f0-9' </dev/urandom|head -c 96); fi; \
      printf 'OA_JWT_SECRET=%s\nOA_WEB_PORT=$WEB_PORT\n' \"\$S\" > .env; chmod 600 .env; echo CREATED; \
    else echo EXISTS; fi" | tail -1
}

# MySQL 模式：确保远端 .env 含 MYSQL 密码 + OA_DATABASE_URL（缺则生成强随机密码追加，不动既有 JWT）
_ensure_remote_mysql_env(){
  RSH "cd ~/$RDIR && touch .env && chmod 600 .env && \
    if ! grep -q '^MYSQL_PASSWORD=' .env; then \
      if command -v openssl >/dev/null 2>&1; then RP=\$(openssl rand -hex 16); AP=\$(openssl rand -hex 16); \
      else RP=\$(tr -dc 'a-f0-9' </dev/urandom|head -c 32); AP=\$(tr -dc 'a-f0-9' </dev/urandom|head -c 32); fi; \
      printf 'MYSQL_ROOT_PASSWORD=%s\nMYSQL_PASSWORD=%s\nOA_DATABASE_URL=mysql://oa:%s@mysql:3306/oa_main\n' \"\$RP\" \"\$AP\" \"\$AP\" >> .env; \
      echo MYSQL_ENV_CREATED; \
    else echo MYSQL_ENV_EXISTS; fi" | tail -1
}

# 确保远端有 mysql:8.0 镜像；无则本地 save → 投送 → load（远端常无外网）
_ensure_remote_mysql_image(){
  if RSH "docker image inspect mysql:8.0 >/dev/null 2>&1 && echo HAS" | grep -q HAS; then
    ok "远端已有 mysql:8.0 镜像（免投送）"
  else
    info "远端无 mysql:8.0，本地 save 投送（~150MB）"
    docker image inspect mysql:8.0 >/dev/null 2>&1 || { info "本地 pull mysql:8.0"; "${NOPROXY[@]}" docker pull mysql:8.0 || die "拉 mysql:8.0 失败"; }
    local mtar="$WORK/mysql-img.tar"
    docker save mysql:8.0 -o "$mtar" || die "save mysql 失败"
    RSYNC --info=progress2 "$mtar" "$USER_@$HOST:$RDIR/mysql-img.tar"
    RSH "cd ~/$RDIR && docker load -i mysql-img.tar && rm -f mysql-img.tar" || die "远端 load mysql 失败"
    rm -f "$mtar"; ok "mysql:8.0 投送完成"
  fi
}

cmd_up(){
  info "远端 compose up -d --no-build（项目 $PROJECT）"
  RSH "cd ~/$RDIR && OA_WEB_PORT=$WEB_PORT docker compose -p $PROJECT up -d --no-build" || die "up 失败"
  ok "已拉起"
}

cmd_verify(){
  local base="http://$HOST:$WEB_PORT"
  info "等 readyz 全绿（最多 90s）"
  local i r
  for i in $(seq 1 30); do
    r=$(RSH "curl -s -m 3 http://127.0.0.1:$WEB_PORT/api/v1/readyz" 2>/dev/null)
    echo "$r" | grep -q '"status":"ok"' && break; sleep 3
  done
  echo "$r" | grep -q '"status":"ok"' && ok "readyz: $r" || { warn "readyz 未全绿: $r"; }
  info "容器状态"; RSH "cd ~/$RDIR && docker compose -p $PROJECT ps --format 'table {{.Name}}\t{{.Status}}'"
  info "登录 + 跨服务流程代理"
  local tok
  tok=$(RSH "curl -s -m 8 -X POST http://127.0.0.1:$WEB_PORT/api/v1/auth/login -H 'Content-Type: application/json' -d '{\"username\":\"admin\",\"password\":\"Admin@123456\"}' | grep -oE '\"accessToken\":\"[^\"]+\"' | sed -E 's/.*:\"([^\"]+)\"/\1/'")
  [ -n "$tok" ] && ok "登录成功 token(len=${#tok})" || warn "登录失败"
  local fd; fd=$(RSH "curl -s -m 8 -H 'Authorization: Bearer $tok' http://127.0.0.1:$WEB_PORT/api/v1/flow/definitions | head -c 40")
  echo "$fd" | grep -q '"code":0' && ok "流程代理 Rust→Java 通（两边密钥一致）" || warn "流程代理异常: $fd"
  echo; ok "访问地址：$base/  （admin / Admin@123456）"
}

cmd_deploy(){ # 主命令：增量
  local svcs; svcs=$(resolve_svcs "$@")
  info "部署服务：$svcs（DB 后端=$DB_BACKEND）"
  cmd_build $svcs
  _ensure_remote_env >/dev/null
  if [ "$DB_BACKEND" = mysql ]; then
    _ensure_remote_mysql_image
    info "远端 .env mysql 配置：$(_ensure_remote_mysql_env)"
  fi
  cmd_ship $svcs
  cmd_up
  # 仅重建 server（未带 web）时，oa-web nginx / oa-flow 仍缓存旧 oa-server 容器 IP → 重启刷新解析，避免 502
  if echo " $svcs " | grep -q " server " && ! echo " $svcs " | grep -q " web "; then
    info "刷新 oa-web/oa-flow 对 oa-server 新 IP 的解析（避免 nginx 502）"
    RSH "cd ~/$RDIR && docker compose -p $PROJECT restart oa-web oa-flow-service" >/dev/null 2>&1 || true
  fi
  cmd_verify
}

cmd_init(){
  info "首次部署：建远端目录 + 推全量源码 + 生成 .env + 全量部署"
  RSH "mkdir -p ~/$RDIR"
  _sync_code
  local st; st=$(_ensure_remote_env); info ".env: $st"
  cmd_deploy
}

cmd_status(){ RSH "cd ~/$RDIR && docker compose -p $PROJECT ps"; }
cmd_logs(){ local n=""; [ $# -gt 0 ] && { n=$(alias_of "$1"); n="${SVC[$n]##*|}"; }; RSH "cd ~/$RDIR && docker compose -p $PROJECT logs -f --tail=120 $n"; }
cmd_restart(){ local n=""; [ $# -gt 0 ] && { n=$(alias_of "$1"); n="${SVC[$n]##*|}"; }; RSH "cd ~/$RDIR && OA_WEB_PORT=$WEB_PORT docker compose -p $PROJECT restart $n"; ok "已重启 ${n:-全部}"; }
cmd_down(){ local v=""; [ "${1:-}" = "--volumes" ] && v="-v"; RSH "cd ~/$RDIR && docker compose -p $PROJECT down $v"; ok "已停 ${v:+(含数据卷)}"; }

# ── 分发 ──
SUB="${1:-}"; shift || true
case "$SUB" in
  check)     cmd_check ;;
  setup-key) cmd_setup_key ;;
  init)      cmd_init "$@" ;;
  deploy)    cmd_deploy "$@" ;;
  build)     cmd_build "$@" ;;
  ship)      cmd_ship "$@" ;;
  up)        cmd_up ;;
  verify)    cmd_verify ;;
  status)    cmd_status ;;
  logs)      cmd_logs "$@" ;;
  restart)   cmd_restart "$@" ;;
  down)      cmd_down "$@" ;;
  ""|-h|--help|help) sed -n '2,60p' "$0" | sed 's/^# \{0,1\}//' ;;
  *) die "未知子命令：$SUB（试 $0 --help）" ;;
esac
