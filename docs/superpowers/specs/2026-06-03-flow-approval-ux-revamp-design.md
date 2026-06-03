# 流程审批模块交付级打磨（spec#1）设计文档

- 日期：2026-06-03
- 范围：本文档为 **spec#1**，覆盖"工作台 + 审批详情/操作 + 列表与文案打磨 + 后端补缺"。
- 关联：**spec#2 = 流程设计器双模式重构**（向导 + 高级），体量大、相对独立，另起设计文档与计划，本文档末尾给出蓝图占位。
- 背景：用户实测后反馈流程审批整块"无法交付"。经浏览器实测 + 通读前端/Rust/Java 三层代码确认：**数据层基本是真接口、后端能力大体齐全**，问题集中在**交互层与文案层**（少绑事件、少传参、黑话未翻译、详情未接通、审批信息为零）。

---

## 1. 目标与非目标

### 目标（spec#1）
1. 工作台四个 KPI 数字卡可点击，分别进入对应列表页。
2. 工作台"快捷应用"卡替换为**跨模块"重要提醒"聚合卡**（合同到期/低库存/车辆年检/抄送未读），保留一个细的「发起流程」入口。
3. 为每条流程单提供**审批详情**：以**右侧抽屉**形态呈现概要/表单/流程图高亮/流转历史/审批意见，底部固定"同意·拒绝·转办"操作栏；接到"我的待办"和工作台待办；其余列表统一走它。
4. 审批操作升级：转办/加签用**选人组件**、退回用**节点下拉**，意见不再预填"同意"；消除现有 `ElMessageBox.prompt` 错位弹窗。
5. 列表与文案打磨：流程下拉筛选、真分页、姓名显示、清理中英混合文案。
6. **抄送（CC）补真实功能**：后端记录每实例抄送人名单 + 已读，"抄送给我"页与工作台"抄送未读"为真实数据。
7. 后端补缺：审批意见读取接口、用户 ID→姓名批量解析接口。

### 非目标（spec#1 不做，留给 spec#2 或后续）
- 流程设计器的术语中文化、选人/选角色组件、条件分支可视化编辑、向导模式（全部归 spec#2）。
- Flowable 引擎能力扩展（服务端高亮图渲染、task 级 delegateTask）。
- 业务模块（资产/HR/公文等）自身页面的改造，仅消费其现有 alerts/expiring 接口。

---

## 2. 现状关键事实（来自代码实测）

| 事实 | 位置 | 影响 |
|---|---|---|
| KPI 卡无 `@click` | `oa-web/src/pages/portal/Workbench.vue:23` | 第 3 点 |
| 快捷应用 6 按钮全跳 `/flow/apply` | `Workbench.vue:594` `goApply()` | 第 1 点 |
| 详情页已存在且功能完整 | `oa-web/src/pages/flow/Detail.vue` | 复用基础 |
| **我的待办未接详情**（标题假链接、无查看按钮） | `oa-web/src/pages/flow/Todo.vue:128` | 第 2 点核心 |
| 审批用 `ElMessageBox.prompt`（信息为零、转办填工号、退回手抄 activityId） | `Todo.vue:303-351`、`Detail.vue:388-443` | 第 2 点 |
| 全站受理人显示 `user-{id}` | Todo/Detail/Cc 等 | 第 2/4 点 |
| 审批意见只写不读（无 `getProcessInstanceComments`/无端点） | `FlowTaskService.java:153-304` | 后端缺口 |
| Cc 页名为"抄送给我"实查"我办过的" | `oa-web/src/pages/flow/Cc.vue:107-112` | 抄送是假的 |
| my-approved / my-records 无真分页（Top-10 / limit 200 硬截断） | `MyApproved.vue` / `MyRecords.vue` | 第 4 点 |
| 业务预警接口已存在 | `/hr/contracts/expiring`、`/asset/alerts`、`/admin/vehicles/alerts` | 重要提醒卡可落地 |
| 流程后端能力齐全 | `oa-flow-proxy/src/lib.rs:121-145` 全套任务/实例端点 | 抽屉可落地 |

---

## 3. 架构与分层（沿用既有三层）

前端 oa-web → Rust 网关 oa-server `/api/v1/*` →（流程相关）Java Flowable `/api/internal/v1/flow-engine/*`。
本 spec 的新增分布：
- **Java**：仅新增"读审批意见"一个只读端点。
- **Rust**：反代 comments；新增 org 批量取名端点；新增**抄送（CC）本地业务**（建表 + CRUD/已读，参照既有 `flow_delegates`/`flow_drafts` 的 Rust 本地模式，不进 Flowable）。
- **前端**：抽屉组件、选人组件、工作台改造、列表打磨。

---

## 4. 阶段 0 — 后端补地基

### 4.1 审批意见读取
- **Java**：`GET /api/internal/v1/flow-engine/instances/{id}/comments`
  - 实现：`taskService.getProcessInstanceComments(processInstanceId)`，映射为 `{taskId, type, userId, time, message}` 列表，按时间正序。
  - 文件：`api/InstanceController.java` + `service/FlowInstanceService.java`。
- **Rust**：`GET /api/v1/flow/instances/:id/comments` 反代（透传 Authorization + X-Internal-Token），`oa-flow-proxy/src/lib.rs` 加路由。
- **前端**：`flow.ts` 加 `instanceComments(id)`；审批抽屉与详情页消费。

### 4.2 用户 ID → 姓名批量解析
- **Rust（org）**：`GET /api/v1/org/users/names?ids=1,2,3` → `[{id, username, nickname, realName}]`（一次 SQL `WHERE id IN (...)`）。
  - 文件：`oa-org/src/handler.rs` + `repo.rs`（已有按 IN 查询的样板）。
- **前端**：`api/org.ts` 加 `userNames(ids)`；新增轻量 `composables/useUserNames.ts`（带进程内缓存，避免重复请求），输出 `nameOf(id)`。
- **替换点**：Todo / Detail / Cc / Started / MyApproved / 历史时间线 / 抽屉 中所有 `user-{id}` 渲染处统一改用 `nameOf(id)`，缺失回退显示原 ID。

### 4.3 抄送（CC）真实化 —— Rust 本地业务
- **建表**（SQLite 真源 + 重跑 `sqlite2mysql.py` 生成 MySQL；注意触发 [迁移内嵌需重编 oa-infra]）：
  ```
  flow_cc(
    id TEXT PK, instance_id TEXT, process_key TEXT, title TEXT,
    cc_user_id INTEGER, from_user_id INTEGER,
    read_at TEXT NULL, created_at TEXT DEFAULT (CURRENT_TIMESTAMP)
  )  -- 索引: (cc_user_id, read_at), (instance_id)
  ```
- **写入时机（MVP）**：发起实例时，申请人可在表单页选择"抄送给谁"（`ccUserIds`）。Rust `POST /flow/instances` 在转发 Java 之前/之后，把 `ccUserIds` 落 `flow_cc`（与 Flowable 解耦，引擎无需感知）。
  - 兼容：`ccUserIds` 为空则不写，行为同今。
- **端点（Rust 本地，仿 delegates）**：
  - `GET  /api/v1/flow/cc?status=unread|all` → 我收到的抄送（`cc_user_id = me`）
  - `POST /api/v1/flow/cc/:id/read` → 标记已读
  - `GET  /api/v1/flow/cc/unread-count` → 工作台红点用
- **前端**：`Cc.vue` 改为消费真实抄送（行可进详情抽屉、点击即标已读）；`flow.ts` 加 `ccList/ccRead/ccUnreadCount`。

> 决策记录：用户选择"补真实抄送"。最小实现 = 发起时指定抄送人；后续若需"流程节点自动抄送"再扩展（非本 spec）。

---

## 5. 阶段 1 — 工作台高价值快赢

### 5.1 KPI 卡可点（第 3 点）
- `kpis` 每项加 `to`：我的待办`/flow/todo`、我发起的`/flow/started`、我已审批`/flow/my-approved`、已部署流程`/flow/definitions`。
- 模板 `.kpi` 加 `@click="router.push(k.to)"` + `cursor:pointer` + hover 态。
- 顺带：移除写死的"实时/今日 + 永远向上箭头"假环比，或改为真实/弱化处理（避免误导）。

### 5.2 "重要提醒"聚合卡（第 1 点）
- **新组件** `components/workbench/ImportantAlerts.vue`：并行拉取
  - `GET /hr/contracts/expiring`（合同到期）
  - `GET /asset/alerts`（资产到期/低库存）
  - `GET /admin/vehicles/alerts`（车辆年检）
  - `GET /flow/cc/unread-count`（抄送未读，来自 4.3）
- 统一成 `{level, icon, text, sub, to}` 列表，按紧急度排序，空态友好；每条点击 `router.push(to)` 直达对应模块。
- 替换 `Workbench.vue` 中"快捷应用"区块；在卡头或附近保留一个细的「发起流程」按钮 → `/flow/apply`（满足"只留快捷入口"）。
- 权限：按 `auth.hasPerm` 过滤无权模块的行，避免越权拉取报错。
- 保底：任一子接口失败只隐藏该类，不拖垮整卡。

---

## 6. 阶段 2 — 审批详情抽屉 + 操作组件化（第 2 点核心）

### 6.1 公共审批抽屉组件 `components/flow/ApprovalDrawer.vue`
- 入参：`instanceId`（或 `taskId`），`mode`（可审批 / 只读）。
- 内容（复用 Detail.vue 现有区块拆出的子组件）：
  1. 概要（状态/业务键/版本/发起人姓名/时间/耗时）
  2. 表单数据（只读，`DynamicForm` readonly 渲染 `variables`，按 formKey 取 schema）
  3. 流程图高亮（`BpmnViewer` + active/finished 节点）
  4. 流转历史时间线（姓名显示）
  5. **审批意见**（来自 4.1，时间线/列表）
  6. 底部固定操作栏（同意/拒绝/转办[/加签/退回]，按 `auth.hasPerm` 门控）
- 数据：`getInstance` + `instanceHistory` + `instanceComments` + `getDefinition(processKey)` 并发拉取（Detail.vue 已有同款逻辑，抽公共 composable `useInstanceDetail(id)`）。

### 6.2 操作交互升级
- **选人组件** `components/flow/UserPicker.vue`：搜索/下拉选用户（调 `users` 列表 + 姓名解析），用于**转办**、**加签**，取代手敲数字工号。
- **退回节点下拉**：从 `instanceHistory` 的已走节点生成 `{activityId, activityName}` 选项，取代手抄 activityId。
- **意见输入**：不再预填"同意"；拒绝仍必填原因。
- 行为统一收敛进一个 `composables/useTaskActions.ts`（approve/reject/transfer/countersign/returnTo），**Todo.vue 与 Detail.vue/抽屉 共用同一套**，消除当前两份重复逻辑。

### 6.3 接线
- `Todo.vue`：标题/「查看详情」按钮 → 打开抽屉（mode=可审批）；行内"同意/拒绝/转办"也走 `useTaskActions`（可选择保留快捷直批，但默认引导进抽屉看详情）。
- 工作台"我的待办"小组件：同样接抽屉；标题链接修为打开抽屉而非 `router.push('/flow/todo')`。
- `Started/Cc/MyApproved/MyRecords`：「查看」统一打开抽屉（mode=只读）；保留 `/flow/instances/:id` 整页路由作为"详情直达/可分享链接"。

---

## 7. 阶段 3 — 列表与文案打磨（第 4 点零碎项）

- **流程下拉筛选**：Todo/Started 的 processKey 手敲框 → 用 `flowApi.listDefinitions` 的下拉（显示中文名，值为 key）。
- **真分页**：`MyApproved.vue` / `MyRecords.vue` 接后端分页（去掉 Top-10/limit 200 硬截断，补 `el-pagination`）；如后端聚合端点未分页则补 `page/size`。
- **文案清理**：去除面向用户的中英混合/内部标识，如 `其他业务记录` 副标题的 `(biz_generic_record)`、列名"表单 vars 摘要"→"表单摘要"等；表单摘要从 `k=v` 字符串改为 `el-descriptions`/标签美化。
- **Cc.vue**：改为消费真实抄送（见 4.3），标题与语义对齐。
- 其余实测到的小问题（实例 ID 截断不可复制、空态文案口径偏"发起"等）随手修（见 [顺手修小问题不必先问]）。

---

## 8. 测试与验收

- **smoke**：`scripts/oa-dev.sh smoke` 现基线（双轨各 359/0，见 [①安全+②MySQL 进度]，CLAUDE.md 的 273 已过时）。新增断言：
  - comments 端点返回结构；org/users/names 批量取名；flow_cc 列表/未读数；KPI 卡 `to` 存在；重要提醒卡接口连通。
  - 计数变更需同步 README 自引用断言（smoke 断言 README 含计数字符串，较脆）。
- **前端**：`pnpm build`（vue-tsc 严格类型）必过；`pnpm lint` 通过。
- **Rust**：`cargo fmt` + `cargo build` + `cargo test` + `cargo clippy -D warnings`（见 CLAUDE.md CI 红线）。
- **浏览器回归**：用既有 Playwright 流程（完整 chromium，非 headless_shell）截图核对抽屉/工作台/列表，确认无错位、无中英混合残留。
- **MySQL 双轨**：新表 `flow_cc` 改 SQLite 真源后必跑 `sqlite2mysql.py` 重生成；新增迁移后 `touch oa-infra` 重编（见 [迁移内嵌需重编oa-infra]）；注意 TEXT 字面 DEFAULT 包成表达式（见 [①安全+②MySQL 进度] 的 1101 坑）。

---

## 9. 风险与权衡

- **姓名解析的 N+1**：用批量端点 + 前端缓存规避；列表渲染先占位 ID、解析后回填。
- **抄送写入时机**：MVP 仅"发起时指定"，不覆盖"节点自动抄送"；先满足真实可用，复杂规则留后。
- **抽屉 vs 整页复用**：抽屉与整页 Detail 复用同一批子组件与 composable，避免三套逻辑漂移（当前已有 Todo/Detail 两套重复，必须收敛）。
- **业务预警接口形态未深读**：阶段 1 落地前需确认 `expiring/alerts` 返回字段，组件做字段适配层。
- **权限**：工作台聚合卡按 `hasPerm` 过滤，避免对无权模块发起请求触发 403 噪声。

---

## 10. spec#2 蓝图占位（流程设计器双模式，另起设计）

- **4a 高级模式**：术语全中文化、分类下拉、processKey 校验、节点类型翻译、审批人**选人/选角色组件**（自动生成 `${candidate.*}` 表达式）、**条件分支表单编辑**（网关/连线条件可视化）、隐藏 XML 导入导出与命名空间黑话、关键操作二次确认。
- **4b 向导模式**：分步向导（基本信息 → 逐级加审批节点[选审批人/加条件] → 生成 BPMN 并部署），普通用户默认入口，可切高级模式。
- 依赖：本 spec 的"选人组件""姓名解析"可被 spec#2 直接复用。
- spec#2 启动前单独走一轮 brainstorming（向导步骤建模、生成 BPMN 的映射规则、条件 DSL 的表单化等需细化）。
