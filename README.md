# 天行集团一体化 OA 办公系统

> 混合架构：**Rust 主体** + **Java 流程子服务** + **Vue 3 前端**
> 当前状态：**v0.6**（372/0 smoke 全过 · 主线 + 安全加固 + MySQL 真机验证 · **需求 28 项细节全部补全**，见 [docs/需求28项补全说明.md](docs/需求28项补全说明.md)）

[![smoke](https://img.shields.io/badge/smoke-372%2F0-brightgreen)](#)
[![W11](https://img.shields.io/badge/W11-就绪-brightgreen)](docs/上线前清单.md)
[![docs](https://img.shields.io/badge/docs-35-blue)](docs/)

---

## ✨ 功能矩阵（W11 状态）

| 模块 | 状态 | 入口 |
|---|---|---|
| 🔐 认证 + RBAC（49 权限点 / 6 角色 / 数据范围）| ✅ | `/system/perms` |
| 🏢 组织（公司 / 部门拖拽 / 岗位 / 角色） | ✅ | `/org/*` |
| 👥 用户 CRUD + 审计自动留痕 | ✅ | `/org/users` |
| 📋 11 条预置 BPMN 流程（leave/expense/overtime/...） | ✅ | `/flow/apply` |
| 🎨 bpmn-js 设计器（候选人下拉 + fieldPerm UI + 预览） | ✅ | `/flow/designer` |
| 📝 动态表单管理 + 设计器（8 字段类型 / 多版本） | ✅ | `/flow/forms` → `/flow/form-designer` |
| ✅ 待办 / 同意 / 拒绝 / 转办 / 加签 / 退回 / 撤回 | ✅ | `/flow/todo` |
| 🤝 委托管理（按 process_key + 时间窗）| ✅ | `/flow/delegates` |
| 🔁 业务回写（leave/expense/overtime 专用 + 8 条通用）| ✅ | `/flow/my-*` |
| 📊 数据报表（4 KPI + 4 ECharts）| ✅ | `/flow/admin-dashboard` |
| 🖥️ 数据大屏（1920×1080 暗色 + SSE 5s 实时）| ✅ | `/bigscreen` |
| 🚦 详情页（流程图高亮 + 历史时间线）| ✅ | `/flow/instances/:id` |
| 🛡️ 字段权限 `<oa:fieldPerm readonly>` | ✅ | BPMN 内嵌 |
| ⏰ 超时 boundaryEvent + RemindDelegate | ✅ | leave 主管 24h |
| 📤 Outbox + 事件归档 + 业务路由分发 | ✅ | flow_event_log |
| 🔒 数据范围 data_scope 注入列表（本人/部门/含下级/公司/全部）| ✅ | `/users` 按角色过滤 |
| 🧾 业务回写 typed 专用表（11 条流程全覆盖）| ✅ | `/biz/{leaves,expenses,...,supplies}` |
| 🚪 登录失败锁定（5 次/30 分钟）+ 登录审计 | ✅ | `sys_log_login` |
| 📈 Prometheus 指标（Rust `/metrics` + Java actuator）| ✅ | `:8080/metrics` `:8081/api/actuator/prometheus` |
| 🛡️ 安全响应头（CSP/X-Frame）+ CORS 白名单 | ✅ | tower-http（config 驱动）|
| 🧪 Flowable 集成测试（部署/引擎/字段权限）| ✅ | `mvn test` 3 例 |
| 📦 资产管理（台账/流转状态机/时间线/统计/预警）| ✅ | `/asset/ledger`（需求 §3.8）|
| 👤 人事协同（员工档案/身份证脱敏/合同到期/培训/奖惩）| ✅ | `/hr/employees`（需求 §3.7）|
| 🧾 公文管理（发文/文号自动生成/签发·收文/督办）| ✅ | `/doc/documents`（需求 §3.5）|
| 🏢 行政办公（会议室冲突检测·办公用品低库存预警）| ✅ | `/office`（需求 §3.6）|
| 🔌 集成对接（开放API sha256签名/Webhook/多通道通知/SSO免登）| ✅ | `/integ`（需求 §3.10）|

> **需求 28 项细节补全已完成**（v0.6，详见 [docs/需求28项补全说明.md](docs/需求28项补全说明.md)）：基础参数/消息中心/个性化/岗位/数据范围/权限审计、流程引擎并行网关 + 19 个专属审批流程（行政/财务/业务/通用）+ 诺慧签电子签章、公文收文归档督办、印章台账、车辆管理、考勤、日程任务、合同续签、培训、奖惩、资产盘点/预警/统计、数据报表深化、SSO OAuth 免登、多渠道通知适配器、文件存储——均经 smoke 验证。第三方（OSS/短信/企微钉钉/诺慧签）按「可插拔适配器 + 自包含默认」落地，填凭据即切真实。
> 安全加固已落地：RBAC 写守卫（越权写 403）、token_version 吊销登出/refresh、登录限流（tower-governor）、服务间 X-Internal-Token 鉴权、集成 AppSecret 不回显 + 验签防重放。生产需注入 `OA__FLOW__SERVICE_TOKEN`（Rust）与 `OA_INTERNAL_TOKEN`（Java）为**同一值**，并改 `jwt.secret`。

---

## 🚀 一键启动

```bash
./scripts/oa-dev.sh start            # 起 Rust + Java + Vue 三服务
./scripts/oa-dev.sh smoke            # 端到端冒烟（372 项断言）
./scripts/oa-dev.sh status           # 端口 + 健康探测
./scripts/oa-dev.sh logs flow        # tail 日志
./scripts/oa-dev.sh stop             # 停
```

| 服务 | 端口 | 健康端点 |
|---|---|---|
| oa-server (Rust)        | `:8080` | `/api/v1/healthz` `/livez` `/readyz` |
| oa-flow-service (Java)  | `:8081` | `/api/internal/v1/flow-engine/healthz` |
| oa-web (Vite dev)       | `:5180` | `/` |

访问 <http://127.0.0.1:5180>，默认 **admin / Admin@123456**。

---

## 🛠 W11 上线工具链

```bash
./scripts/oa-perf.sh 50              # 并发压测（P50/P95/P99）
./scripts/oa-audit.sh                # 依赖安全审计（cargo + pnpm + mvn）
./scripts/sqlite2mysql.py oa-server/migrations oa-server/migrations-mysql
                                     # SQLite → MySQL 一键自动迁移
docker compose up -d                 # 单机部署
kubectl apply -f k8s/                # K8s 部署
./scripts/oa-deploy.sh init          # 远程服务器部署：本地构建→投送→起（首次全量）
./scripts/oa-deploy.sh deploy web    # 远程增量部署：只重建/投送/重启改动的服务
```

---

## 🗂 仓库结构

```
.
├── docs/                       34 篇文档（顶层手册 11 + 设计文档 23）+ openapi + .docx
│   ├── 用户手册.md / 管理员手册.md / FAQ.md     ← 终端用户
│   ├── 运维手册.md / 上线前清单.md / 接力文档.md ← 运维 / 交接
│   ├── 依赖审计报告.md / MySQL切换指南.md       ← 安全 / DBA
│   ├── openapi.yaml                            ← API 契约
│   └── 设计文档/                                ← 23 篇详设
├── scripts/
│   ├── oa-dev.sh                ★ 启停 + smoke
│   ├── oa-deploy.sh             ★ 远程部署（本地构建→投送，支持增量）
│   ├── oa-perf.sh               并发压测
│   ├── oa-audit.sh              依赖审计
│   └── sqlite2mysql.py          DB 迁移转换
├── k8s/                         5 个 K8s manifest + README
├── oa-server/                   Rust workspace（13 crate）
│   ├── crates/                  oa-{bin,common,infra,auth,system,org,flow-proxy,web} + 业务 oa-{asset,hr,doc,admin,integ}
│   ├── migrations/              SQLite migration（22 个，真源）
│   ├── migrations-mysql/        MySQL 自动生成版（22 个 + README.md）
│   ├── Dockerfile               multi-stage
│   └── config/default.toml
├── oa-flow-service/             Java Spring Boot 2.7 + Flowable 6.8.1
│   ├── src/main/java/com/tianxing/oa/flow/
│   │   ├── api/                 4 Controller（FlowEngineInternal / Definition / Instance / Task）
│   │   ├── service/             FlowDefinition/Instance/Task Service
│   │   ├── extension/           CandidateResolver / FieldPermResolver / RemindDelegate
│   │   ├── integration/         OrgClient / FlowEventPublisher
│   │   ├── security/            JwtAuthFilter + CurrentUser ThreadLocal
│   │   └── config/              BpmnAutoDeployer + GlobalExceptionHandler
│   ├── src/main/resources/processes/    11 个预置 BPMN
│   └── Dockerfile               multi-stage
├── oa-web/                      Vue 3 + Vite + Element Plus
│   ├── src/
│   │   ├── pages/portal/        Workbench / BigScreen
│   │   ├── pages/flow/          16 个 flow 页（待办/我发起/详情/设计器/委托/...）
│   │   ├── components/          BpmnViewer / BpmnModeler / DynamicForm
│   │   └── api/flow.ts          完整 TS 客户端
│   ├── nginx.conf               生产反代 + SSE 长连接
│   └── Dockerfile               multi-stage
├── docker-compose.yml           3 服务编排
├── .github/workflows/ci.yml     6 job CI 流水线
└── .gitleaks.toml               secret 扫描规则
```

---

## 📊 smoke 概览（372 项）

| 段 | 内容 | 数量 |
|---|---|---|
| §1-8 | 端口 / 健康 / Vite 反代 / 跨服务 | 14 |
| §9 | 用户 CRUD（含禁用/重置/审计）| 10 |
| §9.5-9.6 | 组织 / 权限点 / 角色授权 / 部门拖拽 | 18 |
| §9.7-9.8 | W4 流程引擎完全体（含委托/加签/退回 + Outbox）| 21 |
| §9.9-9.10 | W5 草稿 / Viewer / 11 条预置 BPMN / outbox 消费 | 19 |
| §9.11-9.12 | leave/expense 业务回写 + 超时 + 动态表单 | 13 |
| §9.13-9.14 | MyApproved + fieldPerm + Workbench 接真 | 10 |
| §9.15-9.16 | AdminDashboard + 天气/趋势 + 大屏支撑字段 | 14 |
| §9.17-9.18 | SSE 真推送 + overtime + 通用归档 + SSE 鉴权 | 9 |
| §9.19-9.20 | livez/readyz + 5 索引 + 11 个部署文件 | 26 |
| §9.21-9.22 | MySQL 迁移 + audit + CI + 运维 + gitleaks + OpenAPI | 23 |
| §9.23 | W12 培训文档（用户/管理员/FAQ/验收）| 11 |
| §10 | 操作审计自动留痕 | 1 |
| §10.1 | 系统模块：字典 / 参数 / 操作日志 CRUD + 越权 403 | 18 |
| §11 | data_scope / 登录审计 / Prometheus / typed 专用回写 | — |
| §12-16 | 5 业务模块 MVP（资产/人事/公文/行政/集成）| — |
| §17-18 | 安全加固：RBAC 写守卫 403 + 登录限流 429（tower-governor）| — |

> 各段数量为分组示意，合计以脚本实际输出为准（当前 **372/0**，见 `./scripts/oa-dev.sh smoke`）。

---

## 🛠 技术栈

| 层 | 选型 | 当前版本 |
|---|---|---|
| 后端主体 | Rust + axum + sqlx + tokio | edition 2021 |
| 流程子服务 | Java 11 + Spring Boot 2.7 + Flowable 6.8.1 | 容器 ≈459MB |
| 前端 | Vue 3 + Vite + Element Plus + Pinia + bpmn-js + ECharts + TypeScript | 5.x |
| 数据库 | SQLite (dev) → MySQL 8.0 (prod) | feature 双轨：`--features mysql` 编译切换，真机 8.0 已验证 smoke 245/245（系统模块新增项见 dev SQLite 全过）|
| 部署 | Docker (multi-stage) / K8s (HPA + Ingress) | dev / prod 都齐 |
| CI | GitHub Actions（6 job）| ✅ |

---

## 📚 文档地图

### 终端用户
- [用户手册](docs/用户手册.md) → 发起 / 待办 / 委托
- [FAQ](docs/FAQ.md) → 30+ 常见问题

### 管理员
- [管理员手册](docs/管理员手册.md) → 角色 / 设计器 / 表单 / 报表

### 开发 / 架构
- [设计文档/](docs/设计文档/) → 23 篇详设（00-21 + 30-33）
- [openapi.yaml](docs/openapi.yaml) → API 契约

### 运维 / 安全
- [运维手册](docs/运维手册.md) → 启停 / 回滚 / 故障速查
- [上线前清单](docs/上线前清单.md) → W11 验收
- [MySQL 切换指南](docs/MySQL切换指南.md)
- [依赖审计报告](docs/依赖审计报告.md)
- [远程部署指南](docs/远程部署指南.md) → oa-deploy.sh 本地构建+投送+增量部署

### 接力
- [接力文档](docs/接力文档.md) → 新会话开局速读

---

## 🎯 路线图

| 周次 | 目标 | 状态 |
|---|---|---|
| W1-W2 | 用户 CRUD + 审计 | ✅ |
| W3a-b | 组织 + RBAC + 权限点 | ✅ |
| W4 | 流程引擎完全体 + Outbox | ✅ |
| W5 | 设计器 + 动态表单 + 详情页 | ✅ |
| W6 | Top-10 BPMN + 业务回写 + fieldPerm | ✅ |
| W7-8 | 公文 / 行政 / 资产 / 人事 模块 | ✅ MVP（高级子项后续）|
| W9 | 数据报表 + 大屏 | ✅ |
| W10 | 集成 / 通知 / 附件 | ✅ MVP（真实第三方网关后续）|
| W11 | 容器化 + K8s + 健康检查 + 压测 + CI + 文档全套 | ✅ |
| W12 | 用户培训 + 验收 + 运维交接 | 文档就绪 |

---

## 🤝 开发约定

- 提交：Conventional Commits（`feat:` `fix:` `docs:` `test:` `ci:` …）
- 分支：trunk-based + 短期 feature 分支
- 代码：`cargo fmt` + `clippy -D warnings` + `pnpm lint` 全绿才合并
- 测试：所有 PR 必须 smoke 372/0 + cargo test + mvn test
- 安全：`.gitleaks.toml` pre-commit + 每周 audit

---

## 📜 License

Proprietary（天行集团内部使用）
