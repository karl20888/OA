# ❓ 天行 OA · 常见问题（FAQ）

## A. 登录 / 账号

### A1. 忘记密码？

联系 HR / IT 在「用户管理」帮您重置。重置密码会立即生效，下次登录用新密码。

### A2. 登录后立即跳回登录页？

可能原因：
1. token 已过期（默认 12 小时） → 重新登录
2. 浏览器 localStorage 被清 → 用 Chrome 看 DevTools → Application → Local Storage → 看 `oa.token` 是否存在
3. 后端 secret 已轮换 → 联系运维

### A3. 提示「账号已禁用」？

被管理员临时禁用（业务码 4001）。联系 HR / 管理员启用。

## B. 流程发起 / 审批

### B1. 流程目录里某流程是灰色「未部署」？

管理员还没发布。请联系流程管理员：
1. 进「流程设计器」加载该流程
2. 「发布到 Flowable」生成 active 版本

### B2. 发起后没人审批？

检查：
1. 实例详情看「当前任务」的 assignee 是否为空
2. 如果 assignee 为空 → BPMN 候选人表达式可能写错，比如 `${candidate.role('xxx')}` 中的 `xxx` 角色没人
3. **Rust 端有 super_admin 兜底**：如果解析为空会返回 super_admin，所以一般 admin 能看到

### B3. 我同意时弹「字段 [days] 在当前节点为只读」？

设计器在这个节点配了 `<oa:fieldPerm field="days" mode="readonly"/>`，主管不能改申请人填的天数。

**正确做法**：同意时不要传 `variables.days`，直接点"同意"。

### B4. 退回后流程在哪？

退回操作把流程状态回滚到目标节点（如 `approval_supervisor`），原节点任务被取消。
申请人在「我发起的」看到状态变成 running，下一步会重新走主管节点。

### B5. 加签和转办的区别？

- **转办**：当前任务的 assignee 换成另一个人（一人 → 一人）
- **加签**：在当前任务上追加 participant 关系（一人 → 多人协办）

## C. 委托

### C1. 委托后受托人没收到任务？

检查：
1. 委托时间区间是否包含当前时刻（设计器 `withDelegate=true` 才生效）
2. 委托 `status=1`（启用中）
3. processKey 限制：如果设了 `processKey=leave`，其他流程不会替换

### C2. 一个人能同时收到多份委托？

可以。多份委托按 `id DESC` 排序，最新创建的优先（业务上一般不建议重叠）。

## D. 设计器

### D1. 保存草稿后没生效？

草稿存到 `flow_definition_draft`，**不会自动部署**。点"发布到 Flowable"才会生效，并自动版本 +1。

### D2. 候选人预览显示"未命中"？

`${candidate.role('xxx')}` 的 xxx 角色没有用户。
**修正**：组织管理 → 用户管理 → 给至少一个用户分配该角色。

### D3. 改完 BPMN 后老实例怎么办？

Flowable 默认让老实例跑老版本，新实例跑新版本。所以**修流程对老实例无害**。

如果想让老实例升级到新版本，需要单独迁移（Flowable `ProcessMigrationService`，W12 计划）。

## E. 数据 / 报表 / 大屏

### E1. 数据报表的数字偏少？

报表数据来自 `flow_event_log`（Outbox 归档表）。
- Java 端发完事件后，2 秒内 push 到 Rust outbox 表
- Rust outbox_consumer 每 2 秒扫描并归档
- 所以**事件入库延迟约 2-4 秒**

实例本身可用 `/flow/instances/search` 查实时状态。

### E2. 大屏 SSE 显示"断开"红色？

可能原因：
1. token 过期 → 关大屏重新打开
2. 后端 oa-server 重启 → 自动重连
3. Nginx 代理关了 `proxy_buffering` 吗？参考 `oa-web/nginx.conf`

### E3. Top 申请人没我的名字？

只统计 `flow.started` 事件，所以需要您发起过流程（不是审批通过）。

## F. 系统 / 部署

### F1. 我用 sqlite 测了一切正常，生产能直接切 MySQL 吗？

**不能**。必须按 `docs/MySQL切换指南.md` 操作：
1. 跑 `scripts/sqlite2mysql.py` 生成 `migrations-mysql/`
2. 改 sqlx feature
3. 改 Java JDBC
4. 跑 smoke

### F2. K8s 部署后 oa-flow-service 一直 CrashLoopBackOff？

常见：
1. JVM OOM → 调大 `limits.memory` 到 2Gi+
2. Flowable 找不到 schema → `flowable.database-schema-update: true`（首次）
3. 数据库连不上 → 看 envFrom 的 OA_DATABASE__URL

### F3. 大屏 EventSource 401？

SSE 端点需要 `?token=<jwt>`。前端 BigScreen.vue 自动注入。如果手动测试用 `curl` 也要带：
```bash
TOKEN=$(./scripts/oa-dev.sh smoke ... | grep token)
curl -N "http://127.0.0.1:8080/api/v1/admin/stats/stream?token=$TOKEN"
```

## G. 开发 / 二次开发

### G1. 如何加一个新流程？

1. 设计器画 BPMN → 保存草稿 → 发布
2. （可选）表单设计器画对应表单
3. （可选）业务回写：改 `outbox_consumer::dispatch_business` 加 match 分支

### G2. 如何加新业务回写表？

1. migration 加 `biz_<process>_record` 表
2. `outbox_consumer::dispatch_business` 加 process_key 分支
3. `biz_leave.rs` 加查询 API
4. 前端加 `My<Process>.vue` 页

### G3. 如何加新数据报表维度？

1. `admin_stats::build_stats` 加 SQL 查询
2. 前端 `AdminDashboard.vue` 加图表
3. 大屏 `BigScreen.vue` 同步加（如果想上大屏）

## H. 性能 / 限制

### H1. 单实例支持多少并发？

dev SQLite + BCrypt cost=10：
- /healthz：~5000 QPS
- /auth/login：~50 QPS（BCrypt 慢）
- /flow/tasks/todo：~1000 QPS

生产 MySQL + cost=12：
- /auth/login：~100 QPS
- /flow/tasks/todo：~3000 QPS

### H2. 单流程最多多少节点？

Flowable 无硬限制；推荐单流程 < 20 节点（更复杂用子流程）。

### H3. 单个 BPMN XML 多大？

Nginx 默认上传上限 8MB（`oa-web/nginx.conf` 可调）。一般流程 < 50KB 足够。
