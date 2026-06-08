# 天行 OA:三服务 polyglot monorepo

混合架构单仓:Rust 主体 `oa-server` 做认证/RBAC/组织/业务回写并作为唯一网关对前端暴露 `/api/v1`;Java 子服务 `oa-flow-service` 跑 Flowable 流程引擎(前端不直连);Vue 3 前端 `oa-web` 经 Vite 反代调用 Rust。三者共用同一 JWT secret,Rust 通过 `oa-flow-proxy` 反代到 Java 内部端点并原样透传 `Authorization` 头。当前 v0.5 W11,smoke 273/0 全过(Cargo workspace 内部版本号仍为 0.1.0,README 对外品牌口径为 v0.5)。注意:路线图 W7/W8/W10 业务模块(公文 oa-doc/行政 oa-admin/人事 oa-hr/资产 oa-asset/集成 oa-integ 5 个 crate)**已落地 MVP**(2026-05-29):各含建表迁移+CRUD/检索+特色逻辑(资产流转状态机/合同到期提醒+身份证脱敏/公文文号自动生成+督办/会议室冲突检测+用品低库存/开放API sha256签名+SSO免登)+前端页+smoke 断言;高级子项(流程审批化、扫码盘点、二维码PDF、富文本OCR、考勤、真实企微钉钉OAuth/短信网关)作后续。

## 目录地图

仓库根:`/home/karl/Working/TianXing/OA`

| 目录/文件 | 职责 |
|---|---|
| `oa-server/` | Rust workspace(13 crate),认证/RBAC/组织/业务回写 + 5 业务模块(asset/hr/doc/admin/integ) + 网关,唯一对前端暴露 `/api/v1` |
| `oa-flow-service/` | Java Spring Boot 2.7 + Flowable 6.8 流程引擎,仅内网,前端不直连 |
| `oa-web/` | Vue 3 + Vite 前端,经 Vite/Nginx 反代调 Rust |
| `docs/` | 34 篇文档(顶层手册 11:用户/管理员/运维/FAQ/上线前清单/MySQL切换/依赖审计/接力/路线图/验收/远程部署指南 + 设计文档 23 篇) + `openapi.yaml` 契约;另有一份 `.docx` 需求明细 |
| `k8s/` | 5 个 K8s manifest + README(HPA + Ingress) |
| `scripts/` | 开发/运维脚本,`oa-dev.sh` 开发入口、`oa-deploy.sh` 远程部署入口 |
| `docker-compose.yml` | 三服务编排;`.github/workflows/ci.yml` 唯一 CI workflow |

## 开发入口:scripts/oa-dev.sh

**一切启停/冒烟都走它**,不要手动逐个起服务。日志在 `/tmp/oa-logs/`,所有子进程已清代理(`env -u *_proxy`)。

```bash
./scripts/oa-dev.sh start      # 按需构建后后台起 Rust→Java→Vue,等健康检查并打印 status
./scripts/oa-dev.sh stop       # pkill + fuser -k 兜底端口 8080/8081/5180(并清旧端口 5173)
./scripts/oa-dev.sh restart    # stop → start
./scripts/oa-dev.sh status     # 端口监听 + 三服务健康探测
./scripts/oa-dev.sh check      # 环境体检(工具链/端口/代理/目录)
./scripts/oa-dev.sh smoke      # 端到端冒烟 273 项断言,任一失败非 0 退出
./scripts/oa-dev.sh logs [server|flow|web|all]   # tail -f(别名 rust/java/vue)
./scripts/oa-dev.sh clean      # 交互确认后删 target/node_modules/dist/.vite/日志
```

- `start`/`restart` 支持 `--rebuild`(总是构建)/`--no-rebuild`(从不);默认 `auto`,按 mtime 判定源码是否新于产物。端口已占用则跳过该服务。
- 默认账号 **admin / Admin@123456**,前端入口 http://127.0.0.1:5180
- 其它脚本:`./scripts/oa-perf.sh 50`(并发压测 P50/P95/P99)、`./scripts/oa-audit.sh`(依赖审计 cargo+pnpm,mvn dep-check 留作可选)、`./scripts/sqlite2mysql.py oa-server/migrations oa-server/migrations-mysql`(迁移转换,见下文)。

## 远程部署入口:scripts/oa-deploy.sh

部署到远程服务器走它(详见 `docs/远程部署指南.md`)。因目标机常连不上 Docker Hub,故**本地构建镜像 → `docker save` → rsync 投送 → 远端 `docker load` → `docker compose -p tianxing-oa up -d --no-build`**;服务器只需 Docker+Compose,无需 Rust/Java/Node 工具链。

```bash
./scripts/oa-deploy.sh check                 # 体检(本地docker/远端可达/鉴权/目录)
./scripts/oa-deploy.sh setup-key             # 互拷 SSH 公钥,之后免密(推荐先做)
./scripts/oa-deploy.sh init                  # 首次:推全量源码+远端生成强密钥 .env+全量部署
./scripts/oa-deploy.sh deploy [server|flow|web ...]   # ★增量:只传改动的服务,不带=全部
./scripts/oa-deploy.sh verify|status|logs|restart|down   # 验证/运维
```

- ★**增量部署**:`deploy web` 仅重建/投送/重启 oa-web(本地层缓存秒过、仅传~21MB),另两服务 Running 不动。
- 配置环境变量覆盖:`OA_DEPLOY_HOST`(默认 192.168.110.70)/`OA_DEPLOY_USER`(tighnari)/`OA_WEB_PORT`(8090);compose 端口已参数化 `${OA_WEB_PORT:-8088}`。
- 鉴权不写死(gitleaks 安全):优先 SSH 免密 → 否则 `SSHPASS`/`scripts/.deploy.env`(gitignore) → 否则交互提示。
- 隔离纪律:独立项目名 `tianxing-oa`+独立端口,绝不动共享机上他人容器、不跑全局 prune。
- **当前实例**:http://192.168.110.70:8090/ (admin/Admin@123456,**MySQL 8.0** 生产库,有真实数据)。⚠ **远端跑 MySQL,部署 oa-server 必须带 `OA_DB_BACKEND=mysql`**(默认 sqlite 版连 `mysql://` 会崩);已在 `scripts/.deploy.env`(gitignore)固化该开关 + 本机配了部署专用免密 key(`~/.ssh/id_oa_deploy`),故直接 `./scripts/oa-deploy.sh deploy` 即可(免密 + 自动 MySQL 后端)。跨版本上线若 oa-server 报 `migration ... has been modified`(迁移文本漂移)或需建新表,sqlx 会自动跑增量迁移;**升级前务必先 mysqldump 备份**,漂移的 checksum 经确认 schema 无害后可 `UPDATE _sqlx_migrations SET checksum=0x<本地文件sha384> WHERE version=...` 对齐放行。

## 各模块技术栈 / 端口 / 命令

| 模块 | 技术栈 | dev 端口 | 健康端点 | 手动构建 |
|---|---|---|---|---|
| oa-server | Rust 2021(rustc ≥1.85;Docker 构建镜像用 1.93)+ axum 0.7 + sqlx 0.7 + tokio | 8080 | `/api/v1/healthz`、`/livez`、`/readyz` | `cd oa-server && cargo build --bin oa-server` |
| oa-flow-service | Java 11 + Spring Boot 2.7.18 + Flowable 6.8.1 | 8081 | `/api/internal/v1/flow-engine/healthz` | `cd oa-flow-service && mvn -B -DskipTests package` |
| oa-web | Vue 3.4 + Vite 5 + Element Plus + Pinia + bpmn-js + TS | 5180 | `/`(`<div id="app">`) | `cd oa-web && pnpm install && pnpm dev`(dev 脚本 = `vite --host`;oa-dev.sh 启动时显式带 `--port 5180 --strictPort`) |

- Java 注意:`server.servlet.context-path=/api` + Controller `@RequestMapping("/internal/v1/flow-engine")`,故全路径前缀是 `/api/internal/v1/flow-engine`(healthz 含 `/api`,**不是笔误**)。dev 用 H2 内存库 `jdbc:h2:mem:flowable`,prod 才切 MySQL。Maven 产物固定 `oa-flow-service.jar`。
- 前端构建 `pnpm build` = `vue-tsc --noEmit && vite build`;preview 4173;prod nginx 容器 80(compose 暴露 `${OA_WEB_PORT:-8088}:80`,默认 8088、远程部署用 8090)。lint:`pnpm lint`(eslint `.vue,.ts,.js,.tsx`)。Docker 构建镜像用 `node:22-alpine` + pnpm 钉 `10.28.2`(依赖需 Node≥22.5 的 `node:sqlite`)。
- 测试:`cargo test --workspace --all-features`、`mvn test`、`oa-dev.sh smoke`(273/0)。
- 容器/编排:`docker compose up -d`(oa-server/oa-flow-service 仅内网,oa-web 暴露 `${OA_WEB_PORT:-8088}`)、`kubectl apply -f k8s/`;远程服务器部署见 `scripts/oa-deploy.sh`(详见 `docs/远程部署指南.md`)。

## Rust 约定(oa-server)

- **错误处理**(全在 `crates/oa-common/src/error.rs`):统一枚举 `AppError`(thiserror)+ `pub type AppResult<T>`。业务代码一律返回 `AppResult<T>`,handler 直接 `?`。`From<sqlx::Error>` 已实现(RowNotFound→NotFound、唯一键冲突→Business、其余→Db),sqlx 错误可直接冒泡。
- **crate 分层规约**:库 crate 用 `AppError`/`thiserror`;应用启动与基础设施(`oa-bin/main.rs`、`oa-infra/{config,db}.rs`)用 `anyhow`,经 `AppError::Anyhow` 兜底。
- **HTTP 状态约定(易踩)**:`Unauthorized`→401、`Forbidden`→403、`Internal/Db/Anyhow`→500;但 `NotFound/BadRequest/Business/External` 一律返回 **HTTP 200 + 业务 code**。响应体统一 `{code, message, data, timestamp}`,前端按 body 里 `code`(`code===0` 才成功)分发。业务码:1xxx 校验 / 2xxx 认证 / 3xxx 权限 / 4xxx 业务 / 5xxx 系统 / 6xxx 集成 / 9xxx 限流(NotFound 取 4040,Business 取 4001)。
- **crate 职责**(workspace resolver=2,13 成员,版本走 `[workspace.package]`/`[workspace.dependencies]`;业务模块 `oa-asset`/`oa-hr`/`oa-doc`/`oa-admin`/`oa-integ` 各自挂 `/api/v1/{asset,hr,doc,office,integ}`):
  - `oa-common` 通用基础(错误/`ApiResponse`/分页/时间,零业务,被所有 crate 依赖)
  - `oa-infra` 基础设施(`AppConfig` 读 toml、`DbPool` 连接池、外部客户端)
  - `oa-auth` 认证(JWT/argon2/登录/`AuthUser` 中间件)
  - `oa-system` 系统基础(sys_user CRUD、字典/参数/日志/消息、审计中间件、seed)
  - `oa-org` 组织/岗位/角色/RBAC/数据范围/委托
  - `oa-flow-proxy` Java Flowable 反向网关(`FlowClient` reqwest 封装 + 暴露 `/api/v1/flow/*`,鉴权并透传 Authorization,含草稿)
  - `oa-web` axum 路由总装到 `/api/v1`(SSE flow_events、outbox_consumer、biz_leave、admin_stats、health)
  - `oa-bin` 唯一二进制 `oa-server`,组装 infra+system+web 启动
- **配置**(`config/default.toml`):`[server]`/`[database]`(默认 sqlite)/`[jwt]`(access 12h、refresh 168h)/`[flow]`(base_url 8081)。环境变量前缀 `OA`,分层与前缀分隔符都是双下划线 `__`(代码 `Environment::with_prefix("OA").separator("__")` 未单设 prefix_separator,故前缀分隔符回退为 `__`),即真实格式为 `OA__SERVER__PORT`、`OA__JWT__SECRET`、`OA__DATABASE__URL`、`OA__FLOW__BASE_URL`(**注意 OA 之后是两个下划线**)。**生产必改 `jwt.secret`**。
- **提交前必跑 `cargo fmt`**(CI 用 `--check`,格式不对直接红,见 CI 红线)。

## Java 约定(oa-flow-service)

- Spring Boot 2.7 + Flowable;`api/`(4 Controller:FlowEngineInternal/Task/Definition/Instance)/`service/`/`extension/`/`integration/`/`security/`/`config/`/`dto/`/`exception/`/`listener/`。
- 预置 BPMN 在 `src/main/resources/processes/`(11 个)。
- 安全:与 Rust 共用 JWT secret,接收 Rust 透传的 `Authorization` 头(jjwt 校验)。仅作为内网子服务,**不对公网/前端直接开放**。

## 前端约定(oa-web/src)

- `api/client.ts`:axios 实例 baseURL=`/api/v1`、timeout 15s;请求拦截注入 `localStorage['oa.token']` 为 Bearer;响应拦截在有 `code` 字段时 `code===0` 取 `data`、否则 ElMessage 报错并 reject;401 清 token 跳 `/login`。业务模块(`auth.ts`/`flow.ts`/`org.ts`/`users.ts`)全部 `import http from './client'` 复用同一实例,请求路径相对 `/api/v1`。
- `router/index.ts`:单文件,全部懒加载 `() => import()`;`meta:{title,icon,public?,hideInMenu?}`;登录页 `public:true`,全局 `beforeEach` 鉴权。布局 `layouts/MainLayout.vue`。
- `pages/` 按域分子目录(`login/portal/org/system/flow/`,flow 约 16 页;顶层另有 `NotFound.vue`);`components/`(BpmnViewer/BpmnModeler/DynamicForm,另含 AppHeader/AppSidebar/AppTabBar/PageStub);`stores/`(Pinia:app/auth/tabs);`config/menu.ts`。
- `vite.config.ts`:端口 5180,`/api` 代理到 `http://127.0.0.1:8080`,`@`→`src`,Element Plus 经 unplugin 自动按需导入。TypeScript 严格。
- 包管理用 **pnpm**,锁文件 `pnpm-lock.yaml` 必须与 `package.json` 同步(CI `--frozen-lockfile`)。

## CI 红线(.github/workflows/ci.yml,提交前自检)

push main/dev、PR→main 触发,全局 `SQLX_OFFLINE=true`,6 个 job(rust-build / rust-audit / java-build / web-build / smoke / docker)。会让 CI 失败的硬卡点:

- `cargo fmt --all -- --check` —— 格式不对即红。**提交前务必 `cargo fmt`**。
- `cargo build --release --bin oa-server` + `cargo test --workspace --all-features` —— 失败即红。
- `cargo audit --deny warnings` —— 依赖有漏洞 advisory(含 warning)即红,无兜底。
- `mvn -B -DskipTests=false package`(temurin 11,跑测试)—— 测试失败即红。
- 前端 `pnpm install --frozen-lockfile` → `pnpm audit --prod` → `pnpm build` —— 锁文件不同步 / 生产依赖有漏洞 / `vue-tsc` 类型错,任一即红。
- `smoke`(依赖前面 build,起服务跑 `oa-dev.sh start` + `smoke`)—— 273 项任一失败即红;smoke 还断言 README 含字符串 `273/0`(注:此自引用断言较脆,改断言数时需同步 README 与本行)。
- `docker` —— 仅 main 分支 build 三镜像(push 暂注释,待配 Harbor secrets)。

软卡但属约定红线:`cargo clippy --all-targets -- -D warnings` 当前带 `|| true` 不卡,但目标是 `-D warnings`(README 写"clippy 全绿才合并"),上线前会去掉兜底。

提交规范 Conventional Commits;trunk-based + 短期 feature 分支;gitleaks pre-commit(规则在 `.gitleaks.toml`)。

## 数据库:SQLite→MySQL 双轨

- dev=SQLite(`oa-server/data/oa-dev.sqlite`),prod=MySQL 8.0(compose 与 `default.toml` 预留)。Java 子服务 dev 用 H2 内存库,与此独立。
- **双份迁移目录**,文件名严格一一对应(各 22 个 `.sql`,时间戳命名 `20260527xxxxxx_*.sql` / `20260531xxxxxx_*.sql`,仅 up、无 down):
  - `oa-server/migrations/`(SQLite,**真源**,手写)
  - `oa-server/migrations-mysql/`(MySQL,由 `scripts/sqlite2mysql.py` 正则转换生成,额外含一个非迁移的 `README.md`)
- **改迁移只改 SQLite 目录,再重跑转换脚本覆盖 MySQL 目录**:`./scripts/sqlite2mysql.py oa-server/migrations oa-server/migrations-mysql`。
- **feature 双轨编译切换**(已落地,**非改源码**):`crates/oa-infra/src/db.rs` 用 `#[cfg(feature = "mysql")]` / `#[cfg(not(feature = "mysql"))]` 两套 `backend` 实现,各自挂 `MySqlPool`+`migrate!("../../migrations-mysql")` 与 `SqlitePool`+`migrate!("../../migrations")`;sqlx 的 backend feature 集中在 `oa-infra/Cargo.toml`(默认 `sqlite`)。默认构建走 SQLite 不变;切 MySQL 只需 `cargo build --no-default-features --features mysql` 再 `export OA__DATABASE__URL=mysql://...`(无需再动 db.rs/Cargo.toml 源码)。判据用 `feature = "mysql"`(有 mysql 就走 mysql),而非 `not(feature = "sqlite")`——因工作区成员 crate 多声明 `default = ["sqlite"]`,`--features mysql` 编译时 sibling 的 sqlite 仍会被 cargo 特性合一打开,用 not(sqlite) 会误落 SQLite 分支;dev/SQLite 构建从不开 mysql,行为不变。**真机 MySQL 8.0 已端到端验证 smoke 245/245 通过。**
- 转换脚本是纯正则文本替换(不解析 SQL),上线前必须人工 review。已知坑:`TEXT` 列的 `DEFAULT (CURRENT_TIMESTAMP)` 在 MySQL 需 8.0.13+;建表未带 `ENGINE=InnoDB CHARSET=utf8mb4`(仅尾注释提示);`TEXT` 无长度做索引在 MySQL 可能要前缀长度,建议改 `VARCHAR(N)`;金额/天数用 `REAL`,精度敏感处宜改 `DECIMAL`;索引 `DESC` 仅 MySQL 8.0+ 支持;无 down 迁移不可回滚,幂等靠 `IF NOT EXISTS` / `INSERT IGNORE`,但部分 seed 带显式 `id` 值,重复执行会主键冲突(依赖迁移只跑一次)。
