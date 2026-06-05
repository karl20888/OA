# 部门树拖拽改良 Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 让部门树拖拽落点所见即所得，并支持"改隶属 + 同级排序"，顺手加拖动手柄、拖拽时隐藏行内按钮。

**Architecture:** 后端把最易错的"同级重排"抽成纯函数 `reorder_siblings` 单测（TDD），`move_dept` 在原有事务内多查一次同级、调纯函数算新序、批量重写 `sort_no`；接口 `DeptMoveReq` 加可选 `beforeId`，向后兼容。前端 `el-tree` 放行 `prev/next` 落点，用 `allow-drop` 回调当"实时落点探针"驱动跟随气泡，`node-drop` 后用"moved 节点的下一个兄弟"反推 `beforeId`（与视觉落点一致），并叠加行高亮/插入线/手柄等视觉。

**Tech Stack:** Rust（axum 0.7 / sqlx 0.7）、Vue 3 + Element Plus el-tree + TS、bash smoke。

> **对 spec 3.2 的一处细化**：落点气泡只显示"成为子部门 / 插到〈X〉之前 / 插到〈X〉之后"方位词，**不显示序号"第 N 个"**——拖拽过程中的实时序号会 off-by-one，反而违背"所见即所得"。方位词已足够明确。

> **关于"拖动手柄"的工程权衡**：Element Plus `el-tree` 的 `draggable` 是整行可拖，无法原生限定"仅从手柄按下才可拖"。本计划加 `⋮⋮` 手柄作为**明确的视觉拖拽入口**（`cursor: grab`），并通过"拖拽时隐藏行内按钮 + 给按钮区 `@mousedown.stop`"来消除"想点按钮却拖动整行"的误触，满足需求方"别误触"的真实意图。

---

## 文件结构

| 文件 | 职责 | 改动 |
|---|---|---|
| `oa-server/crates/oa-org/src/repo.rs` | 纯函数 `reorder_siblings` + 单测；`move_dept` 事务内重排 | 修改 |
| `oa-server/crates/oa-org/src/dto.rs` | `DeptMoveReq` 加 `before_id` | 修改 |
| `oa-server/crates/oa-org/src/service.rs` | `move_dept` 透传 `before_id` | 修改 |
| `oa-server/crates/oa-org/src/handler.rs` | `move_dept` handler 传 `before_id` | 修改 |
| `scripts/oa-dev.sh` | 9.6 节加 `beforeId` 排序断言；计数 | 修改 |
| `README.md` | 同步 smoke 计数自引用断言 | 修改 |
| `oa-web/src/api/org.ts` | `moveDept` 签名升级为对象入参 | 修改 |
| `oa-web/src/pages/org/Depts.vue` | 放行 prev/next、反推 beforeId、落点气泡、手柄、隐藏按钮、CSS、tip 文案 | 修改 |

---

## Task 1: 后端纯函数 `reorder_siblings`（TDD）

**Files:**
- Modify: `oa-server/crates/oa-org/src/repo.rs`（纯函数加在 `// ───── Dept move (path cascade) ─────` 注释上方，约 776 行附近；测试加进文件末尾已有的 `#[cfg(test)] mod tests`，约 1169 行）

- [ ] **Step 1: 写失败的测试**

在 `repo.rs` 末尾的 `mod tests`（`use super::build_in_placeholders;` 所在模块）里，追加 `use super::reorder_siblings;` 并加入：

```rust
    #[test]
    fn reorder_move_to_end_when_before_none() {
        // before_id=None → 追加到末尾
        assert_eq!(reorder_siblings(&[1, 2, 3], 2, None), vec![1, 3, 2]);
    }

    #[test]
    fn reorder_insert_before_target() {
        // 把 1 插到 3 之前
        assert_eq!(reorder_siblings(&[1, 2, 3], 1, Some(3)), vec![2, 1, 3]);
    }

    #[test]
    fn reorder_insert_to_front() {
        // 把 3 插到 1 之前 → 排头
        assert_eq!(reorder_siblings(&[1, 2, 3], 3, Some(1)), vec![3, 1, 2]);
    }

    #[test]
    fn reorder_before_id_not_found_goes_end() {
        // before_id 不在列表 → 末尾
        assert_eq!(reorder_siblings(&[1, 2, 3], 1, Some(99)), vec![2, 3, 1]);
    }

    #[test]
    fn reorder_before_id_is_self_goes_end() {
        // before_id 指向自己 → 自己被移除后找不到 → 末尾
        assert_eq!(reorder_siblings(&[1, 2, 3], 2, Some(2)), vec![1, 3, 2]);
    }

    #[test]
    fn reorder_moved_not_in_list_just_inserts() {
        // moved 不在原列表（理论上不会发生，防御性）→ 按 before 插入
        assert_eq!(reorder_siblings(&[1, 2], 9, Some(2)), vec![1, 9, 2]);
    }
```

- [ ] **Step 2: 运行测试确认失败**

Run: `cd oa-server && cargo test -p oa-org reorder`
Expected: 编译失败 `cannot find function reorder_siblings in this scope`。

- [ ] **Step 3: 写最小实现**

在 `repo.rs` 的 `// ───── Dept move (path cascade) ─────` 注释**上方**插入纯函数：

```rust
/// 计算同级重排后的有序 id 列表（纯函数，便于单测）。
///
/// - `ordered`：该层按当前 `sort_no, id` 排好序的全部兄弟 id（含 `moved_id`）。
/// - `moved_id`：被拖动的节点。
/// - `before_id`：要插到哪个兄弟之前；`None` 或不在列表中 → 追加到末尾。
///
/// 返回新的有序 id 列表，调用方据下标写回 `sort_no`（0,1,2,…）。
pub(crate) fn reorder_siblings(ordered: &[i64], moved_id: i64, before_id: Option<i64>) -> Vec<i64> {
    let mut rest: Vec<i64> = ordered.iter().copied().filter(|&x| x != moved_id).collect();
    let pos = match before_id {
        Some(b) => rest.iter().position(|&x| x == b).unwrap_or(rest.len()),
        None => rest.len(),
    };
    rest.insert(pos, moved_id);
    rest
}
```

- [ ] **Step 4: 运行测试确认通过**

Run: `cd oa-server && cargo test -p oa-org reorder`
Expected: 6 个 `reorder_*` 测试全 PASS。

- [ ] **Step 5: 提交**

```bash
cd /home/karl/Working/TianXing/OA
git add oa-server/crates/oa-org/src/repo.rs
git commit -m "feat(org): 同级重排纯函数 reorder_siblings + 单测"
```

---

## Task 2: 后端 move 接口支持 `beforeId` + 事务内重排

**Files:**
- Modify: `oa-server/crates/oa-org/src/dto.rs:309-314`（`DeptMoveReq`）
- Modify: `oa-server/crates/oa-org/src/repo.rs:778-860`（`move_dept` 签名 + 重排片段）
- Modify: `oa-server/crates/oa-org/src/service.rs:455-462`（`move_dept` 透传）
- Modify: `oa-server/crates/oa-org/src/handler.rs:332-341`（handler 传参）

- [ ] **Step 1: 扩展 `DeptMoveReq`**

`dto.rs` 把：

```rust
#[derive(Debug, Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct DeptMoveReq {
    /// 新父部门 id；null 表示移到顶级
    pub new_parent_id: Option<i64>,
}
```

改为：

```rust
#[derive(Debug, Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct DeptMoveReq {
    /// 新父部门 id；null 表示移到顶级
    pub new_parent_id: Option<i64>,
    /// 同级插入锚点：插到该兄弟之前；null = 追加到该层末尾。缺省时与旧版兼容。
    #[serde(default)]
    pub before_id: Option<i64>,
}
```

- [ ] **Step 2: 扩展 `repo::move_dept` 签名并加重排片段**

`repo.rs` 把 `move_dept` 签名加一个参数：

```rust
pub async fn move_dept(
    pool: &DbPool,
    id: i64,
    new_parent_id: Option<i64>,
    before_id: Option<i64>,
    operator_id: i64,
) -> AppResult<()> {
```

然后在函数体内、`tx.commit().await?;` **之前**（即 path 级联那段 `execute` 之后）插入重排片段：

```rust
    // ② 同级重排：把本节点按 before_id 插到新父层，整层 sort_no 重写为 0,1,2…
    //    根层需按 company_id 隔离（不同公司的根部门各自成层）。
    let company_id: i64 = sqlx::query_scalar("SELECT company_id FROM org_dept WHERE id = ?")
        .bind(id)
        .fetch_one(&mut *tx)
        .await?;

    let sibling_ids: Vec<i64> = if let Some(pid) = new_parent_id {
        sqlx::query_scalar(
            "SELECT id FROM org_dept
             WHERE company_id = ? AND parent_id = ? AND deleted_at IS NULL
             ORDER BY sort_no, id",
        )
        .bind(company_id)
        .bind(pid)
        .fetch_all(&mut *tx)
        .await?
    } else {
        sqlx::query_scalar(
            "SELECT id FROM org_dept
             WHERE company_id = ? AND parent_id IS NULL AND deleted_at IS NULL
             ORDER BY sort_no, id",
        )
        .bind(company_id)
        .fetch_all(&mut *tx)
        .await?
    };

    let ordered = reorder_siblings(&sibling_ids, id, before_id);
    for (idx, sid) in ordered.iter().enumerate() {
        sqlx::query(&format!(
            "UPDATE org_dept SET sort_no = ?, updated_at = {now} WHERE id = ?",
            now = oa_infra::dialect::NOW
        ))
        .bind(idx as i64)
        .bind(sid)
        .execute(&mut *tx)
        .await?;
    }

    tx.commit().await?;
    Ok(())
}
```

> 注意：删掉原来结尾单独的 `tx.commit().await?; Ok(())`，避免重复 commit——把上面这段直接替换原函数从 path 级联 `execute(&mut *tx).await?;` 之后到函数结束的部分。

- [ ] **Step 3: `service::move_dept` 透传 `before_id`**

`service.rs` 把：

```rust
    pub async fn move_dept(
        &self,
        id: i64,
        new_parent_id: Option<i64>,
        operator_id: i64,
    ) -> AppResult<()> {
        repo::move_dept(&self.pool, id, new_parent_id, operator_id).await
    }
```

改为：

```rust
    pub async fn move_dept(
        &self,
        id: i64,
        new_parent_id: Option<i64>,
        before_id: Option<i64>,
        operator_id: i64,
    ) -> AppResult<()> {
        repo::move_dept(&self.pool, id, new_parent_id, before_id, operator_id).await
    }
```

- [ ] **Step 4: handler 传 `before_id`**

`handler.rs` 把 `move_dept` handler 里：

```rust
    svc.move_dept(id, req.new_parent_id, u.user_id).await?;
```

改为：

```rust
    svc.move_dept(id, req.new_parent_id, req.before_id, u.user_id).await?;
```

- [ ] **Step 5: 编译 + 跑现有测试**

Run: `cd oa-server && cargo build -p oa-org && cargo test -p oa-org`
Expected: 编译通过，含 Task 1 的 `reorder_*` 在内全部 PASS。

- [ ] **Step 6: `cargo fmt`（CI 红线）**

Run: `cd oa-server && cargo fmt`
Expected: 无输出（已格式化）。

- [ ] **Step 7: 提交**

```bash
cd /home/karl/Working/TianXing/OA
git add oa-server/crates/oa-org/src/dto.rs oa-server/crates/oa-org/src/repo.rs oa-server/crates/oa-org/src/service.rs oa-server/crates/oa-org/src/handler.rs
git commit -m "feat(org): 部门 move 接口支持 beforeId，事务内重排同级 sort_no"
```

---

## Task 3: smoke 端到端断言 + README 计数同步

**Files:**
- Modify: `scripts/oa-dev.sh:564-572`（9.6 节部门移动断言）
- Modify: `README.md`（smoke 计数自引用字符串）

> 背景：现有 9.6 节把部门 `1051` 移到 `102` 再还原到 `105`。seed 里 `105` 下有多个子部门可供排序验证（脚本注释称 1051 为"后端组"、105 为其原父）。本任务在"还原到 105"之后，验证带 `beforeId` 的同级排序确实改变了顺序。

- [ ] **Step 1: 在 9.6 节"部门已还原"之后插入排序断言**

`scripts/oa-dev.sh` 在第 572 行 `_pass "部门已还原（1051 → 105）"` **之后**插入：

```bash
  # 同级排序（beforeId）：把 1051 在 105 下移到「首位」（beforeId = 105 下当前第一个子部门）
  SIBS_BEFORE=$(curl -fsS "${AUTH_H[@]}" "http://127.0.0.1:$RUST_PORT/api/v1/org/depts/tree?companyId=1")
  FIRST_CHILD=$(echo "$SIBS_BEFORE" | python3 -c '
import sys,json
def find(nodes,pid):
    for n in nodes:
        if str(n.get("id"))==str(pid): return n
        r=find(n.get("children",[]),pid)
        if r: return r
    return None
data=json.load(sys.stdin)["data"]
p=find(data,105)
ch=p.get("children",[]) if p else []
print(ch[0]["id"] if ch else "")
')
  if [[ -n "$FIRST_CHILD" && "$FIRST_CHILD" != "1051" ]]; then
    curl -fsS -X POST "${AUTH_H[@]}" -H 'Content-Type: application/json' \
      -d "{\"newParentId\":105,\"beforeId\":$FIRST_CHILD}" \
      "http://127.0.0.1:$RUST_PORT/api/v1/org/depts/1051/move" > /dev/null
    AFTER=$(curl -fsS "${AUTH_H[@]}" "http://127.0.0.1:$RUST_PORT/api/v1/org/depts/tree?companyId=1")
    NEW_FIRST=$(echo "$AFTER" | python3 -c '
import sys,json
def find(nodes,pid):
    for n in nodes:
        if str(n.get("id"))==str(pid): return n
        r=find(n.get("children",[]),pid)
        if r: return r
    return None
data=json.load(sys.stdin)["data"]
p=find(data,105)
ch=p.get("children",[]) if p else []
print(ch[0]["id"] if ch else "")
')
    _eq "$NEW_FIRST" "1051" "同级排序：beforeId 让 1051 排到 105 子部门首位"
  else
    _pass "同级排序：1051 已是首位或 105 无其它子部门（跳过重排断言）"
  fi
```

- [ ] **Step 2: 找到当前 smoke 计数基线**

Run: `cd /home/karl/Working/TianXing/OA && grep -n "smoke" README.md | grep -E "[0-9]+/0"`
Expected: 打印 README 里形如 `NNN/0` 的当前计数（例如 `379/0`）。记下这个数字 `BASE`。

- [ ] **Step 3: 同步 README 计数（+1）**

把 README 中所有 `BASE/0`（上一步查到的数字，如 `379/0`）替换为 `BASE+1`（如 `380/0`）。

Run: `cd /home/karl/Working/TianXing/OA && grep -rn "<BASE>/0" README.md`（把 `<BASE>` 换成实际数字）确认所有出现位置，逐处改为 `+1` 后的值。

> CI 有"README 含计数字符串"的自引用断言，且 `_eq` 新增 1 项断言，故 README 须 +1。若上一步 else 分支也走 `_pass` 同样 +1，计数一致。

- [ ] **Step 4: 起服务跑 smoke**

Run: `cd /home/karl/Working/TianXing/OA && ./scripts/oa-dev.sh restart && ./scripts/oa-dev.sh smoke`
Expected: 末行 `NNN/0`（= `BASE+1`），其中含新断言"同级排序：beforeId 让 1051 排到 105 子部门首位"，退出码 0。

> 若本地 smoke 因 supplies/claim 等不幂等项偶发假失败（见项目惯例），只需确认**部门排序那条断言通过**即可。

- [ ] **Step 5: 提交**

```bash
cd /home/karl/Working/TianXing/OA
git add scripts/oa-dev.sh README.md
git commit -m "test(smoke): 部门同级排序 beforeId 断言 + README 计数同步"
```

---

## Task 4: 前端 `org.ts` 的 `moveDept` 签名升级

**Files:**
- Modify: `oa-web/src/api/org.ts:205-207`

- [ ] **Step 1: 升级 `moveDept` 为对象入参**

`org.ts` 把：

```ts
  moveDept(id: string, newParentId: number | null) {
    return http.post<any, { ok: boolean }>(`/org/depts/${id}/move`, { newParentId })
  },
```

改为：

```ts
  moveDept(id: string, payload: { newParentId: number | null; beforeId?: number | null }) {
    return http.post<any, { ok: boolean }>(`/org/depts/${id}/move`, payload)
  },
```

- [ ] **Step 2: 类型检查（此时 Depts.vue 旧调用会报错，预期，下一个 Task 修）**

Run: `cd oa-web && pnpm vue-tsc --noEmit 2>&1 | head`
Expected: 报 `Depts.vue` 里 `moveDept(movedId, Number(newParent.id))` 参数不匹配——这是预期，Task 5 修复后消失。

- [ ] **Step 3: 提交**

```bash
cd /home/karl/Working/TianXing/OA
git add oa-web/src/api/org.ts
git commit -m "feat(web): org.ts moveDept 升级为对象入参支持 beforeId"
```

---

## Task 5: 前端放行 prev/next + 反推 beforeId

**Files:**
- Modify: `oa-web/src/pages/org/Depts.vue:306-330`（`allowDrop` / `onDrop`）

- [ ] **Step 1: 改写 `allowDrop`（放行三种落点，保留子孙校验）**

把 `allowDrop` 整个函数（306-317 行）替换为：

```ts
// ── 拖拽合法性：放行 inner/prev/next，禁止拖到自己或自己的子孙下 ──
function allowDrop(draggingNode: any, dropNode: any, _type: 'prev' | 'inner' | 'next') {
  if (draggingNode.data.id === dropNode.data.id) return false
  const isDescendant = (root: DeptDTO, targetId: string): boolean => {
    if (!root.children?.length) return false
    return root.children.some(c => c.id === targetId || isDescendant(c, targetId))
  }
  if (isDescendant(draggingNode.data, dropNode.data.id)) return false
  return true
}
```

- [ ] **Step 2: 改写 `onDrop`（用 moved 节点 drop 后的"下一个兄弟"反推 beforeId）**

把 `onDrop` 整个函数（319-330 行）替换为：

```ts
// ── 落点提交：drop 后 element 已把 moved 放到视觉新位置；
//    读取它"现在的下一个兄弟"作为 beforeId、它"现在的父"作为 newParentId，
//    保证后端重排结果 = 你看到的落点（所见即所得）。──
async function onDrop(draggingNode: any) {
  const movedId = draggingNode.data.id as string
  const parentNode = draggingNode.parent
  // el-tree 虚拟根 level=0；根层 → newParentId=null
  const newParentId: number | null =
    parentNode && parentNode.level >= 1 ? Number(parentNode.data.id) : null
  const sibs = (parentNode?.childNodes ?? []) as any[]
  const idx = sibs.findIndex(n => String(n.data.id) === String(movedId))
  const beforeId: number | null =
    idx >= 0 && idx < sibs.length - 1 ? Number(sibs[idx + 1].data.id) : null
  try {
    await orgApi.moveDept(movedId, { newParentId, beforeId })
    ElMessage.success(`已更新「${draggingNode.data.deptName}」的位置`)
    reload()
  } catch (_) {
    reload() // 失败复原
  }
}
```

> `el-tree` 的 `@node-drop` 实参是 `(draggingNode, dropNode, dropType, ev)`，这里只用第一个；模板里仍写 `@node-drop="onDrop"`，多余实参自动忽略。

- [ ] **Step 3: 类型检查通过**

Run: `cd oa-web && pnpm vue-tsc --noEmit 2>&1 | head`
Expected: 无 `Depts.vue` / `org.ts` 相关报错（Task 4 引入的报错此时消失）。

- [ ] **Step 4: 手动验证（拖拽改隶属 + 同级排序）**

Run: `cd /home/karl/Working/TianXing/OA && ./scripts/oa-dev.sh start`
打开 http://127.0.0.1:5180 → 登录 admin/Admin@123456 → 组织管理 → 部门管理：
- 把一个部门拖到另一个部门**行正中** → 刷新后成为其子部门。预期：成功提示 + 树结构更新。
- 把一个部门拖到两行**缝隙** → 刷新后同级顺序改变、隶属不变。预期：顺序符合拖放位置。
- 拖到**自己的子部门**上 → 落点被禁止（无法松手生效）。

- [ ] **Step 5: 提交**

```bash
cd /home/karl/Working/TianXing/OA
git add oa-web/src/pages/org/Depts.vue
git commit -m "feat(web): 部门树放行同级排序落点，drop 后反推 beforeId 提交"
```

---

## Task 6: 前端落点反馈层（行高亮 / 插入线 / 跟随气泡）

**Files:**
- Modify: `oa-web/src/pages/org/Depts.vue`（template 加气泡 div + el-tree 事件绑定；script 加状态与探针；style 加 CSS）

- [ ] **Step 1: template —— el-tree 加拖拽事件 + 落点探针，并加跟随气泡 div**

在 `<el-tree ... @node-drop="onDrop">` 的属性里追加（与现有属性并列）：

```html
        :allow-drop="dropProbe"
        @node-drag-start="onDragStart"
        @node-drag-end="onDragEnd"
```

> 把原来的 `:allow-drop="allowDrop"` 改为 `:allow-drop="dropProbe"`（`dropProbe` 内部复用 `allowDrop` 的判定，额外更新气泡，见 Step 3）。

在 `<el-tree>...</el-tree>` 之后、`<el-empty .../>` 之前插入气泡元素：

```html
      <teleport to="body">
        <div
          v-if="hint.show"
          class="drop-hint"
          :class="{ illegal: !hint.legal }"
          :style="{ left: hint.x + 14 + 'px', top: hint.y + 14 + 'px' }"
        >
          {{ hint.text }}
        </div>
      </teleport>
```

- [ ] **Step 2: script —— 引入响应式状态**

在 `<script setup>` 里（`onDrop` 函数附近）加入气泡状态：

```ts
// ── 落点反馈气泡 ──
const hint = reactive({ show: false, legal: true, text: '', x: 0, y: 0 })

function onHintMove(e: MouseEvent) {
  hint.x = e.clientX
  hint.y = e.clientY
}
function onDragStart() {
  hint.show = true
  hint.legal = true
  hint.text = ''
  window.addEventListener('dragover', onHintMove)
}
function onDragEnd() {
  hint.show = false
  window.removeEventListener('dragover', onHintMove)
}
```

> 用 `dragover`（HTML5 拖拽期间持续触发且带鼠标坐标）而非 `mousemove`——拖拽进行时 `mousemove` 不一定触发。

- [ ] **Step 3: script —— `dropProbe` 探针（合法性判定 + 实时气泡文案）**

加入（紧邻 `allowDrop` 之后）：

```ts
// ── 落点探针：el-tree 在判定每个候选落点时调用本回调，
//    返回值决定是否允许；同时据 type 写气泡文案，做到"所见即所得"。──
function dropProbe(draggingNode: any, dropNode: any, type: 'prev' | 'inner' | 'next') {
  const legal = allowDrop(draggingNode, dropNode, type)
  const target = dropNode.data.deptName as string
  hint.legal = legal
  if (!legal) {
    hint.text = '不能移到这里（不可挂到自己或自己的子部门下）'
  } else if (type === 'inner') {
    hint.text = `将成为「${target}」的子部门`
  } else if (type === 'prev') {
    hint.text = `插到「${target}」之前（与它同级）`
  } else {
    hint.text = `插到「${target}」之后（与它同级）`
  }
  return legal
}
```

- [ ] **Step 4: style —— 气泡 + 行高亮 + 插入线 CSS**

在 `<style scoped lang="scss">` 末尾追加：

```scss
// 拖拽落点：成为子部门 → 整行蓝色高亮
.dept-tree {
  :deep(.el-tree-node.is-drop-inner > .el-tree-node__content) {
    background: #bfdbfe;
    outline: 2px solid #2563eb;
    outline-offset: -2px;
    border-radius: $radius-md;
  }
  // 同级插入 → 加粗绿色插入线（覆盖 element 默认细线）
  :deep(.el-tree__drop-indicator) {
    height: 4px;
    background: #16a34a;
    border-radius: 2px;
  }
}
</style>
```

> 注意 `:deep` 选择器要放在 `</style>` 之前。Element Plus 不同版本的 inner 落点类名可能是 `is-drop-inner`；若高亮不生效，用浏览器 devtools 在拖到行正中时查 `dropNode` content 的实际类名并替换。

跟随气泡的全局样式（`teleport to="body"` 的元素不受 scoped 约束）——**另起一个非 scoped 的 style 块**加在文件末尾：

```scss
<style lang="scss">
.drop-hint {
  position: fixed;
  z-index: 3000;
  pointer-events: none;
  background: #1e293b;
  color: #fff;
  font-size: 13px;
  line-height: 1.4;
  padding: 6px 10px;
  border-radius: 6px;
  box-shadow: 0 4px 12px rgba(0, 0, 0, 0.25);
  max-width: 280px;
}
.drop-hint.illegal {
  background: #dc2626;
}
</style>
```

- [ ] **Step 5: 手动验证（落点反馈）**

Run: `cd /home/karl/Working/TianXing/OA && ./scripts/oa-dev.sh restart`（前端热更新也可）
浏览器部门管理页拖拽：
- 拖到行正中：目标行**蓝色高亮**，气泡「将成为「X」的子部门」。
- 拖到行上半/下半缝隙：**绿色加粗插入线**，气泡「插到「X」之前/之后（与它同级）」。
- 拖到自己的子部门上：气泡变**红**「不能移到这里…」。
- 松手后的结果与气泡文案一致。

- [ ] **Step 6: lint + 提交**

Run: `cd oa-web && pnpm lint 2>&1 | tail`
Expected: 无 error。

```bash
cd /home/karl/Working/TianXing/OA
git add oa-web/src/pages/org/Depts.vue
git commit -m "feat(web): 部门树落点反馈（行高亮/插入线/跟随气泡，含非法红态）"
```

---

## Task 7: 拖动手柄 + 拖拽时隐藏行内按钮 + tip 文案

**Files:**
- Modify: `oa-web/src/pages/org/Depts.vue`（template tree-row 加手柄 + 拖拽态类；script 加 dragging 标志；style 手柄与隐藏按钮；更新 tip 文案）

- [ ] **Step 1: script —— 加 `dragging` 标志并在拖拽起止切换**

在 Task 6 的 `onDragStart` / `onDragEnd` 里各加一行（合并进已有函数）：

```ts
function onDragStart() {
  dragging.value = true        // ← 新增
  hint.show = true
  hint.legal = true
  hint.text = ''
  window.addEventListener('dragover', onHintMove)
}
function onDragEnd() {
  dragging.value = false       // ← 新增
  hint.show = false
  window.removeEventListener('dragover', onHintMove)
}
```

并在状态区加：

```ts
const dragging = ref(false)
```

引入手柄图标（修改顶部 import）：

```ts
import { Plus, Refresh, OfficeBuilding, Rank } from '@element-plus/icons-vue'
```

- [ ] **Step 2: template —— tree-row 加手柄、拖拽态类、按钮区防误触**

把 `<div class="tree-row">` 改为带拖拽态类：

```html
          <div class="tree-row" :class="{ 'is-dragging': dragging }">
```

在 `<div class="tr-info">` **之前**（紧跟 `.tree-row` 开标签后）插入手柄：

```html
            <el-icon class="drag-handle" :size="14" title="拖动可调整隶属/顺序">
              <Rank />
            </el-icon>
```

给操作按钮容器加防误触（`draggable="false"` + 阻止从按钮发起拖动）：

```html
            <div class="tr-actions" draggable="false" @mousedown.stop>
```

> （把原 `<div class="tr-actions">` 替换为上面这行；内部三个按钮不变。）

- [ ] **Step 3: 更新顶部 tip 文案**

把模板里第 52-54 行的 tip：

```html
      <div class="tip">
        💡 <strong>提示</strong>：直接拖拽部门节点可调整父子关系（W3b 新功能）
      </div>
```

改为：

```html
      <div class="tip">
        💡 <strong>提示</strong>：从左侧 <el-icon :size="12"><Rank /></el-icon> 手柄拖动部门——拖到<strong>行正中</strong>成为其子部门，拖到<strong>行间缝隙</strong>调整同级顺序；拖动时会实时提示落点。
      </div>
```

- [ ] **Step 4: style —— 手柄样式 + 拖拽时隐藏按钮**

在 scoped style 的 `.tree-row` 相关区追加：

```scss
.drag-handle {
  color: $text-tertiary;
  cursor: grab;
  margin-right: $sp-2;
  &:active { cursor: grabbing; }
}
.tree-row.is-dragging .tr-actions {
  opacity: 0 !important;
  pointer-events: none;
}
```

- [ ] **Step 5: 类型检查 + lint**

Run: `cd oa-web && pnpm vue-tsc --noEmit 2>&1 | head && pnpm lint 2>&1 | tail`
Expected: 无 error（`Rank` 图标已正确 import）。

- [ ] **Step 6: 手动验证**

浏览器部门管理页：
- 每行左侧出现 `⋮⋮`(Rank) 手柄，hover 显示抓手光标。
- 开始拖动后，该行右侧「新增子部门/编辑/删除」按钮隐藏。
- 顶部提示文案已更新为新交互说明。
- 在按钮上按下不会误触发整行拖动。

- [ ] **Step 7: 提交**

```bash
cd /home/karl/Working/TianXing/OA
git add oa-web/src/pages/org/Depts.vue
git commit -m "feat(web): 部门树拖动手柄 + 拖拽时隐藏行内按钮 + tip 文案更新"
```

---

## 收尾验证（全部任务完成后）

- [ ] **后端**：`cd oa-server && cargo fmt --all -- --check && cargo test -p oa-org`（fmt 干净 + 测试全过）
- [ ] **前端**：`cd oa-web && pnpm lint && pnpm vue-tsc --noEmit`（无 error）
- [ ] **端到端**：`./scripts/oa-dev.sh restart && ./scripts/oa-dev.sh smoke`（`BASE+1`/0 全过，含部门排序断言）
- [ ] **双轨（可选，若改动期望覆盖 MySQL）**：`OA_DB_BACKEND=mysql` 跑一遍 smoke 确认重排在 MySQL 也正确（`sort_no` 重写为逐条 UPDATE，无方言风险）。
- [ ] **手动核对**：落点气泡文案 = 实际落点（所见即所得）；非法落点红态 + 复原。
