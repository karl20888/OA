# 天行 OA · ① 安全加固设计 + 实现计划（2026-05-31）

> 状态：设计已由用户批准（2026-05-31）。本轮先做 ① 安全整块，再做 ② MySQL 实切。
> 仓库非 git 仓库，本 doc 不入 git，仅作断点续传与追踪。
> 验证基线：每步 `cargo fmt` + `cargo clippy --all-targets -- -D warnings`（须退 0）+ `cargo test --workspace` + `oa-dev.sh smoke`（守 235/0，新增断言后基数同步上调）。

## 用户拍板的设计抉择
1. 节奏：① 安全做完 → 再 ② MySQL。
2. token 吊销：`sys_user.token_version` 列方案（登出/改密/禁用/离职 +1 → 旧 token 全失效）。
3. RBAC：细粒度 perm 码守卫（复用已 seed 的 org_permission / org_role_permission）。
4. MySQL（②，后做）：代码就绪 + 迁移转换复核，真机 apply 待用户提供 MySQL 实例。

## 现状关键事实（已核实）
- `org_permission(perm_code UNIQUE, perm_type, path/api)` + `org_role_permission(role_code, perm_code)` 已建表并 seed（migration 000400）；super_admin 由 `INSERT...SELECT perm_code FROM org_permission` 全量授权（**一次性**，新加 perm 码不会自动授）。
- `oa_org::repo::perms_of_user / data_scope_of_user / dept_ids_under` 已实现可用；service 层有同名包装。
- `AuthUser`（oa-auth/middleware.rs）= {user_id, username}，由 `Claims{uid,sub}` 构造，**不查 DB、无 perm/status/tv 校验**。
- `Claims{sub,uid,typ,iat,exp,jti(uuid-v7)}`；`sign_access/sign_refresh/verify`（oa-auth/jwt.rs）。
- `sys_user.status`（0禁用/1启用/2离职）已有；**无 token_version 列**。
- auth 路由仅 `/login` `/me`；`sign_refresh` 已签发 refresh_token 但**无 /refresh 路由消费**。
- 环境无 MySQL 镜像、3306 无监听 → ② 真机验证本机做不了。

## 实现顺序（先纯 Rust 闭环，最后碰需重编译重启的 Java）
1→2→5→3→6→4

### ①-1 越权写 → 细粒度 perm 守卫
- 新增 `oa_org::rbac::ensure_perm(pool, user_id, perm_code) -> AppResult<()>`：
  - 先查用户是否具 `super_admin` 角色 → 放行；
  - 否则 `SELECT EXISTS(... sys_user_role ⋈ org_role_permission WHERE user_id=? AND perm_code=?)` → 无则 `AppError::Forbidden`（3xxx/403）。
- 新迁移 `20260531xxxxxx_biz_perms.sql`（SQLite 真源 + 重跑转换脚本生成 MySQL）：为 org/system/asset/hr/doc/admin/integ 写操作补 perm 码，grant super_admin + 相应角色（manager/admin_clerk/hr/legal 等）。
- 给所有**写**端点（POST/PUT/DELETE）开头加 `ensure_perm`。读端点不动。
- biz crate（asset/hr/doc/admin/integ）Cargo.toml 加 `oa-org` 依赖（oa-org 不依赖 biz，无环）。
- 验证：smoke 235/0 不破（admin 全放行）；新增断言：employee 账号（zhangsan）写接口返 403。

### ①-2 token 吊销 + 登出 → token_version
- 迁移：`ALTER TABLE sys_user ADD COLUMN token_version INTEGER NOT NULL DEFAULT 0`。
- `Claims` 加 `tv: i64`；`sign_access/sign_refresh` 入参带 token_version。
- `AuthUser` extractor：verify 后查 `SELECT token_version, status FROM sys_user WHERE id=?`，`tv != db.tv || status != 1` → 401。需让 extractor 拿到 DbPool（Extension）。
- 新端点 `POST /auth/logout`：`UPDATE sys_user SET token_version = token_version + 1 WHERE id=?`。
- 改密（reset/change password）、禁用（status=0）、离职（status=2）处一并 `token_version += 1`。
- 验证：登出/禁用后旧 token 立即 401 + smoke 断言。

### ①-5 refresh 端点 + secret 守卫
- 新端点 `POST /auth/refresh`：校验 typ=refresh + tv + status → 签发新 access（+可选轮换 refresh）。
- 核实 `oa-bin guard_secrets` 覆盖 jwt.secret + flow.service_token。

### ①-3 限流 → tower-governor
- 加 `tower_governor` 依赖；`/auth/login` per-IP（5 次/60s）+ 全局兜底层；超限 429。
- 验证：独立断言（避免误伤主 smoke 序列）。

### ①-6 oa-integ 安全收口
- AppSecret：创建返回明文一次、DB 存 sha256、list 不回显。
- `resolve_sso`：内部端点 + `X-Internal-Token`，不认前端自报 external_id。
- 开放 API 验签：timestamp 新鲜度(±5min) + nonce 防重放。

### ①-4 Java 内部端点鉴权（最后做，需重 mvn+重启）
- JwtAuthFilter：解析失败/无 token → 非 healthz 返 401（不再 chain.doFilter 放行）。
- 服务间 `X-Internal-Token`（共享 secret）：Java 内部端点校验 + Rust flow-proxy 透传带上 + Rust `/internal/*` 同样加校验层。
- 验证：直连 8081 无 token→401；经 Rust 网关链路仍 235/0。

## 进度（断点续传，2026-05-31）

### ①-1 已完成的地基
- ✅ `oa-org/src/repo.rs` 末尾新增 `pub async fn ensure_perm(pool, user_id, perm_code) -> AppResult<()>`：super_admin 角色 EXISTS 查询直接放行；否则 `sys_user_role ⋈ org_role_permission` EXISTS，无则 `AppError::Forbidden`。用 `i64`+`!=0`（MySQL 安全）。
- ✅ `oa-org/src/lib.rs` 加 `pub use repo::ensure_perm;`（外部用 `oa_org::ensure_perm`）。
- ✅ 新迁移 `migrations/20260531120000_biz_perms.sql`：22 个业务写 perm 码（asset.* / hr.* / doc.* / office.* / integ.*，id 4001-4043，perm_type=3）+ 授权（super_admin/org_admin 全量、hr→hr.*、admin_clerk→asset+office+doc、system_admin→integ.*）。**org/system 写权限码沿用 000400 已有的 `org.user.create` 等，无需新增。**
- ⏳ 待验证：`cargo build -p oa-org`（结果在 /tmp/build_org.out 的 BUILD_ORG_EXIT）；`./scripts/sqlite2mysql.py` 重生成 MySQL 迁移。

### ①-1 待办（下个会话接力）
1. 各业务 crate `Cargo.toml` 加 `oa-org = { workspace = true }`（asset/hr/doc/admin/integ；oa-org 不依赖它们，无环）。确认 workspace.dependencies 有 oa-org 条目。
2. 在各**写**端点（POST/PUT/DELETE）handler 开头加 `oa_org::ensure_perm(&<pool>, user.user_id, "<perm>").await?;`，perm 码对照迁移：
   - org handler：复用 `org.company.create/update/delete`、`org.dept.create/update/move/delete`、`org.role.create/update/delete/grant`、`org.user.create/update/delete/reset_pwd/enable`。
   - system handler：`system.config.edit`、`system.dict.edit` 等。
   - asset：category 写→`asset.category.write`；create/update/delete/transfer→对应码。
   - hr：employee create/update/delete、contract/training/reward→对应码。
   - doc：outgoing write/issue、incoming write/complete。
   - office(admin)：room/meeting/supply.write。
   - integ：app.write/notify.send/webhook.write。
   - 注意各 handler 当前多为 `_u: AuthUser` 忽略了 user，需改成 `u: AuthUser` 并取 `u.user_id`；pool 来源各 crate 不同（State/Extension），按现有签名取。
3. `cargo fmt` + `cargo clippy --all-targets -- -D warnings` + `cargo build` 全绿。
4. smoke：admin=super_admin 全放行，应仍 235/0；**新增断言**：用 employee 账号（zhangsan，需确认 seed 密码）调一个写接口（如 POST /asset）应返回 403/code3001。新增断言后同步 smoke 基数（README/CLAUDE/oa-dev.sh:1156）。

## 风险/注意
- 环境间歇性吞工具输出 → 多用「写文件+后台跑+读文件」，每步验证到位再进下一步。
- 迁移改 SQLite 真源后须 `./scripts/sqlite2mysql.py` 重生成 MySQL 目录。
- smoke 断言基数（235）每次新增断言后须同步改 README/CLAUDE/oa-dev.sh:1156 自引用断言。
- AuthUser 每请求多一次 DB 查询（token_version/status）；OA 体量可接受，后续可加缓存。
