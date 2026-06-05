# 部门树拖拽改良 —— 落点所见即所得 + 同级排序

- 日期：2026-06-05
- 模块：`oa-web`（前端 `pages/org/Depts.vue`、`api/org.ts`）+ `oa-server/crates/oa-org`（后端 move 接口）
- 状态：设计已与需求方确认，待转实现计划

## 1. 背景与问题

部门管理页（[Depts.vue](../../../oa-web/src/pages/org/Depts.vue)）已有拖拽移动部门的能力（W3b），但需求方反馈"**拖动不好用、不知道落点最后会落到哪**"。复查现状，痛点根因有三：

1. **缝隙被禁止**：`allowDrop` 只放行 `inner`（挂为子节点），拖到两行之间的缝隙（`prev`/`next`）一律 `return false`，于是拖到缝隙看到禁止图标，用户困惑。
2. **落点反馈弱**：只有 Element Plus 默认的淡指示线，**没有任何文字提示**，松手前无法确知"会成为谁的子部门 / 插到哪"。
3. **视觉杂乱、易误触**：`default-expand-all` 全展开，行右侧三个操作按钮常驻，整行可拖导致"想点按钮却拖动整行"。

## 2. 目标与非目标

### 目标
- 保留拖拽交互，把**落点反馈做到所见即所得**：松手结果与拖动时提示完全一致。
- 拖拽同时支持两类操作：**改变隶属关系**（成为某部门的子部门）与**调整同级顺序**（插队排序）。
- 顺手消除两处误操作来源：**拖动手柄** + **拖拽时隐藏行内按钮**。

### 非目标（本次不做，YAGNI）
- 不改"默认全展开"（需求方明确保留现状）。
- 不新增"移动到…"按钮式弹窗（方向选择阶段已排除）。
- 不做跨公司拖拽（树本就按单公司加载，不存在该场景）。
- 不重排"旧父层"的 `sort_no`（留下的序号空洞不影响排序正确性）。

## 3. 交互设计（已确认）

### 3.1 拖拽入口
- 每行**最左侧新增 `⋮⋮` 拖动手柄**，仅从手柄按下才能发起拖动；点击名字/空白区域不再误触发拖动。
- 拖动进行时，该行右侧「新增子部门 / 编辑 / 删除」按钮**临时隐藏**，避免遮挡落点与误点。

### 3.2 两种落点 + 全套反馈
| 落点 | 视觉 | 跟随气泡文案 |
|---|---|---|
| 落在**行正中**（inner） | 目标整行**蓝色高亮** | 「将成为〈X〉的子部门」 |
| 落在**行的上半/下半缝隙**（before/after） | 缝隙处**绿色加粗插入线** | 「插到〈X〉之前 / 之后，与它同级（成为第 N 个）」——文案随上半(之前)/下半(之后)实时切换 |
| **非法落点**（自己 / 自己的子孙下） | 气泡变**红**、显示禁止态 | 「不能挂到自己的子孙下」 |

- 三种反馈是"全套"力度：行高亮 + 插入线 + 跟随鼠标的文字气泡。
- 非法落点松手无效，树自动复原。

### 3.3 结果与提示
- 松手后的最终结果与气泡所述**完全一致**。
- 成功：顶部轻提示「已把〈市场部〉移到〈技术部〉下」/「已调整〈市场部〉的顺序」。
- 失败：`reload()` 拉取最新树，复原到拖拽前状态。

## 4. 技术方案

### 4.1 后端（`oa-org`）—— move 接口学会排序

**接口**：复用现有 `POST /api/v1/org/depts/:id/move`，权限仍为 `org.dept.move`，不新增路由/权限。

**请求体扩展**（[dto.rs](../../../oa-server/crates/oa-org/src/dto.rs) `DeptMoveReq`）：
```rust
pub struct DeptMoveReq {
    pub new_parent_id: Option<i64>,   // 既有：null = 移到根层
    pub before_id: Option<i64>,       // 新增：插到该兄弟之前；null = 追加到该层末尾
}
```
> 前端实际以 camelCase 发送（`newParentId` / `beforeId`），与既有 serde 约定一致。`beforeId` 缺省时行为与旧版完全兼容（仅改隶属、追加到末尾）。

**`move_dept` 事务内两步**（[repo.rs](../../../oa-server/crates/oa-org/src/repo.rs) 现有函数扩展）：
1. **改隶属**（原样保留）：自环/子孙校验 → `UPDATE parent_id, path` → 用 `path LIKE` 前缀替换级联更新所有子孙 `path`（已具备 SQLite/MySQL 方言屏蔽）。
2. **同级重排**（新增）：
   - 取**新父下**所有兄弟（`WHERE parent_id <=> new_parent_id AND deleted_at IS NULL`，含刚移入的本节点）按现 `sort_no, id` 排序，得到有序 id 列表。
   - 把本节点从列表中移除后，按 `before_id` 定位插入点（`before_id = null` → 末尾）。
   - 将该层 id 列表的 `sort_no` 整体重写为 `0,1,2,…`（逐条 `UPDATE org_dept SET sort_no=?, updated_at={NOW} WHERE id=?`，同公司同层数据量小，性能无忧）。
   - 全程在已开启的同一事务内完成。

> 注：`new_parent_id` 的 NULL 比较在 SQLite/MySQL 上均需用 `IS` 语义；实现时用"有值走 `= ?`、无值走 `IS NULL`"两分支拼 SQL，避免 `<=>` 仅 MySQL 支持的方言差异（与现有 dialect 屏蔽风格一致）。

### 4.2 前端（`Depts.vue` + `org.ts`）

- **`org.ts`**：`moveDept` 签名升级为 `moveDept(id, { newParentId, beforeId })`，POST body 带上 `beforeId`。
- **`allowDrop`**：放行 `inner` / `prev` / `next` 三种；保留"目标不能是自己或自己的子孙"校验（复用现有 `isDescendant`）。
  > 术语提醒：Element Plus 中 `allow-drop(_, _, type)` 的 type 是 `prev` / `inner` / `next`，而 `node-drop(_, _, dropType)` 的 dropType 是 `before` / `inner` / `after`——`prev↔before`、`next↔after` 一一对应，非笔误。
- **`onDrop`**：按 Element Plus 的 `dropType` 换算 `newParentId` + `beforeId`：
  | dropType | newParentId | beforeId |
  |---|---|---|
  | `inner` | `dropNode.id` | `null`（追加到该部门末尾） |
  | `before` | `dropNode.parentId`（null=根） | `dropNode.id` |
  | `after` | `dropNode.parentId` | dropNode 的**下一个兄弟** id；dropNode 为末尾则 `null` |
  - 换算所需的"父/兄弟"关系从内存树数据中查得（前端持有完整 `tree`）。
- **落点反馈层**：在拖拽过程（`node-drag-over` 等事件 / `allowDrop` 阶段）实时维护落点态，自定义渲染蓝色行高亮、绿色插入线、跟随鼠标的文字气泡（含非法红色态）。气泡文案据落点类型实时计算（"将成为子部门 / 插到 X 之后第 N 个 / 非法原因"）。
- **拖动手柄**：行模板左侧加 `⋮⋮` 图标；拖动进行时给树根加 `dragging` 状态类，CSS 隐藏 `.tr-actions`。
- 更新页面顶部 W3b 旧 `tip` 文案为新交互说明（拖动手柄 + 两种落点）。

### 4.3 数据流（一次拖拽）
```
从 ⋮⋮ 手柄拖起
  → allowDrop 实时判定合法性 + 自绘落点反馈（高亮/插入线/气泡）
  → 松手 onDrop 按 dropType 换算 { newParentId, beforeId }
  → POST /api/v1/org/depts/:id/move
  → 后端事务：①改 parent_id + 级联 path ②重排新父层 sort_no
  → 前端 reload() 拉取最新树
  → 隶属/顺序落定，顶部轻提示
```

## 5. 测试与验证

- **后端 `cargo test`**：为 `move_dept` 补单测——
  - 同级前插 / 后插 / 追加末尾，`sort_no` 重写为连续序列且顺序正确；
  - 跨父移动后在新父层正确定序；
  - 非法落点（自己 / 子孙下）返回 `Business` 错误且数据不变；
  - `path` 级联对子孙正确。
- **smoke（`oa-dev.sh smoke`）**：新增断言——带 `beforeId` 的 move 成功且 `deptTree` 顺序符合预期；在现有基线计数上 +N，并同步更新 README 与 CI 自引用断言（CI 会校验 README 内的计数字符串）。
- **手动**：起服务在浏览器实拖，逐一核对气泡文案与最终落点一致、非法落点复原；双轨（SQLite 默认 / `--features mysql`）均跑通。
- **提交前**：`cargo fmt`（CI `--check` 红线）+ `pnpm lint`。

## 6. 影响面与风险

- **兼容性**：`beforeId` 为可选字段，旧前端/旧调用不传时行为不变；无破坏性变更。
- **数据**：仅写 `org_dept` 的 `parent_id`/`path`/`sort_no`/`updated_*`，无 schema 变更、无迁移。
- **方言**：`sort_no` 重排用逐条 `UPDATE`，无方言风险；`NOW`/`path` 级联沿用既有 dialect 屏蔽。
- **风险点**：`after` 落点换算"下一个兄弟"需正确处理"末尾"边界（→ `beforeId=null`）；并发拖拽下以"整层重写"保证收敛（最后一次提交为准，前端 reload 校正）。
