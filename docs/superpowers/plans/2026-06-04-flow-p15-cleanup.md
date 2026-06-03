# 流程模块 P1.5 收口 实施计划

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 收掉 spec#1/#2 审查遗留:① 节点级办结抄送(方案A,移除发起时抄送)② 读端IDOR数据范围治理(Rust网关统一校验:发起人∨参与人∨抄送人,hasPerm('*')短路)③ 一批小修(网关default/缓存上限/三专用页姓名/去username等)④ 新端点 smoke 断言。

**Architecture:** 后端 Rust(oa-flow-proxy/oa-web outbox/oa-org)+Java(FlowTaskService/新CcResolver);前端 oa-web 小修;smoke 脚本。不引入新框架。

**关键决策(已确认):**
- 方案A:**移除** P1 发起时抄送(Apply.vue extractCc + start_instance ccUserIds/ccRoleCodes),**保留** flow_cc 表/端点/Cc页;改为 Java complete 读 oa:cc→事件→Rust outbox 写 flow_cc。
- IDOR:Rust `ensure_instance_readable`(发起人∨历史受理人∨flow_cc抄送人,`hasPerm('*')` 短路免挡运维),get_instance/instance_history/instance_comments 三读端调用。
- 数字样式字符串条件值:**保持现状只加注释**(不改逻辑,否则金额>5000 退化字符串比较)。

**纪律:** 本仓 git 在 main;每任务 Conventional Commits 真实提交;前端 pnpm build(vue-tsc严格);Rust cargo fmt/clippy/build;Java mvn test;起服务 dangerouslyDisableSandbox;smoke 计数变更同步 README 自引用串。

---

## 阶段A — 后端(方案A节点抄送 + IDOR + H-2)

放 backend-cc-idor 全部(Task 1-6)。关键事实:Java 事件格式 `{routingKey, payload:{...}}`,`flow.task.completed` 现有键 `taskId/processInstanceId/nodeKey/outcome/assignee`,本阶段新并入 `instanceId/processKey/processName/operatorId/cc`;Rust outbox 据此写 `flow_cc`(列 `instance_id, process_key, title, cc_user_id, from_user_id, read_at, created_at`)。org `users_names_by_ids` 现返回 4 元组 `(id, username, nickname, real_name)`,H-2 去 username。

### Task 1: 移除 start_instance 发起时抄送（ccUserIds + ccRoleCodes）

**Files:** `/home/karl/Working/TianXing/OA/oa-server/crates/oa-flow-proxy/src/lib.rs`

- [ ] **Step 1:** 在 `start_instance`（行 243-375）删除整段抄送解析与写库。具体：删掉 `cc_user_ids`（行 253-258）、`cc_role_codes` + for 展开循环（行 259-283）、去重/限量/`process_key_for_cc`（行 284-292）这一整块；`if let Some(obj) = body.as_object_mut()` 块内只删 `obj.remove("ccUserIds");` 和 `obj.remove("ccRoleCodes");` 两行（行 294-295），其余 applicantId/businessKey 注入逻辑**保留**。

- [ ] **Step 2:** 删除发起成功后写 flow_cc 的整段（行 333-373，即 `if !cc_user_ids.is_empty() { ... }` 整块），使 `start_instance` 结尾直接 `Ok(ApiResponse::ok(out))`。最终该 handler 只做 applicantId/businessKey 注入 + 转发 Java，不再碰 flow_cc。

- [ ] **Step 3:** 确认 `start_instance` 仍用到 `st.pool` 之外没有遗留的未用变量告警。改完后 `body` 不再需要在 `as_object_mut()` 后引用 `cc_*`。验证: `cargo build -p oa-flow-proxy 2>&1 | grep -E "warning: unused|error"`，期望无 unused/error。

- [ ] **Step 4:** 验证 `cargo fmt -p oa-flow-proxy && cargo clippy -p oa-flow-proxy --all-targets -- -D warnings 2>&1 | tail -5`，期望干净。

- [ ] **Step 5:** 提交。命令: `git add oa-server/crates/oa-flow-proxy/src/lib.rs && git commit -m "refactor(flow-proxy): 移除发起时一次性抄送，改纯节点办结抄送(方案A)"`（注意 Task 4 也改这个文件——若想合并提交，可把本 Step 推迟到 Task 4 后一并 commit；推荐分两次提交，本 Step 先提）。

---

### Task 2: Java complete() 读 `<oa:cc>` → 解析 → 并入 flow.task.completed 事件

**Files:**
- `/home/karl/Working/TianXing/OA/oa-flow-service/src/main/java/com/tianxing/oa/flow/extension/CcResolver.java`（新建）
- `/home/karl/Working/TianXing/OA/oa-flow-service/src/main/java/com/tianxing/oa/flow/service/FlowTaskService.java`

- [ ] **Step 1:** 新建 `CcResolver.java`，仿 `FieldPermResolver` 读 `oa:cc` 扩展（标签名 `cc`，属性 `type`/`value`），用注入的 `OrgClient` 把 `type=role`→`org.resolve("role", null, value)`、`type=user`→单元素 `[parseLong(value)]` 解析为去重后的 `List<Long>` userIds：

```java
package com.tianxing.oa.flow.extension;

import com.tianxing.oa.flow.integration.OrgClient;
import org.flowable.bpmn.model.*;
import org.flowable.engine.RepositoryService;
import org.springframework.stereotype.Component;

import java.util.*;

/**
 * 解析 BPMN userTask 上的 oa:cc 办结抄送扩展：
 *   <oa:cc type="role" value="hr_manager"/>
 *   <oa:cc type="user" value="1001"/>
 * type=role → 经 OrgClient 展开为该角色全部用户 id；type=user → 直接取 value。
 * 返回去重后的被抄送人 user_id 列表（供节点办结时并入 flow.task.completed 事件）。
 */
@Component
public class CcResolver {

    private final RepositoryService repository;
    private final OrgClient org;

    public CcResolver(RepositoryService repository, OrgClient org) {
        this.repository = repository;
        this.org = org;
    }

    public List<Long> resolveCc(String processDefinitionId, String activityId) {
        if (processDefinitionId == null || activityId == null) return Collections.emptyList();
        BpmnModel model = repository.getBpmnModel(processDefinitionId);
        if (model == null) return Collections.emptyList();
        FlowElement el = model.getFlowElement(activityId);
        if (!(el instanceof UserTask)) return Collections.emptyList();
        Map<String, List<ExtensionElement>> ext = ((UserTask) el).getExtensionElements();
        if (ext == null) return Collections.emptyList();
        List<ExtensionElement> ccs = ext.get("cc");
        if (ccs == null || ccs.isEmpty()) return Collections.emptyList();

        LinkedHashSet<Long> out = new LinkedHashSet<>();
        for (ExtensionElement e : ccs) {
            String type  = e.getAttributeValue(null, "type");
            String value = e.getAttributeValue(null, "value");
            if (value == null || value.isEmpty()) continue;
            if ("role".equalsIgnoreCase(type)) {
                out.addAll(org.resolve("role", null, value));
            } else { // user（缺省也按 user 处理）
                try { out.add(Long.parseLong(value.trim())); }
                catch (NumberFormatException ignore) { /* 非法 user id 跳过 */ }
            }
        }
        return new ArrayList<>(out);
    }
}
```

- [ ] **Step 2:** `FlowTaskService.java` 构造器注入 `CcResolver`。改字段声明区（行 34 后）加 `private final CcResolver ccResolver;`，构造器参数列表加 `CcResolver ccResolver`，体内加 `this.ccResolver = ccResolver;`。

- [ ] **Step 3:** 在 `complete()`（行 142-203）的 `taskService.complete(taskId, vars);`（行 168）**之前**捕获节点元信息（complete 后 task 已结束，但 `task` 对象字段仍可读；保险起见在 complete 前取）。在行 168 前插入:

```java
        // 节点办结抄送(方案A)：读该 userTask 的 oa:cc 扩展，解析为被抄送人 userIds。
        List<Long> ccUserIds = ccResolver.resolveCc(
                task.getProcessDefinitionId(), task.getTaskDefinitionKey());
        // 流程名(作抄送 title)：用进程内缓存按 processDefinitionId 取；缺则回退 nodeKey。
        ProcessDefinitionCache.Meta ccPd = pdCache.get(task.getProcessDefinitionId());
        String ccProcessKey  = ccPd != null ? ccPd.getKey()  : null;
        String ccProcessName = ccPd != null ? ccPd.getName() : null;
```

- [ ] **Step 4:** 把 cc 信息并入 `flow.task.completed` 的 `payload`（行 170-176 那块）。在 `events.publish("flow.task.completed", payload);`（行 176）**前**追加:

```java
        payload.put("instanceId",   task.getProcessInstanceId());
        payload.put("processKey",   ccProcessKey);
        payload.put("processName",  ccProcessName);
        payload.put("operatorId",   acting);          // 操作人 id（字符串，与 assignee 同源）
        payload.put("cc",           ccUserIds);        // 被抄送人 userId 列表（可空）
```
（`payload` 已有 `assignee=acting`；新增 `operatorId` 语义更明确供 Rust 取 `from_user_id`。`instanceId` 与既有 `processInstanceId` 同值，两者都给以兼容 Rust 取值。）

- [ ] **Step 5:** 确认 `import java.util.*;` 已在文件顶部（行 24 有），`List`/`ProcessDefinitionCache` 均可见（同包 `pdCache` 已用）。编译: `cd /home/karl/Working/TianXing/OA/oa-flow-service && mvn -q -DskipTests compile 2>&1 | tail -15`，期望 BUILD SUCCESS。

- [ ] **Step 6:** 跑测试: `cd /home/karl/Working/TianXing/OA/oa-flow-service && mvn -q -DskipTests=false test 2>&1 | tail -20`，期望测试不红（若现有测试不覆盖 CcResolver 也应保持绿）。

- [ ] **Step 7:** 提交: `git add oa-flow-service/src/main/java/com/tianxing/oa/flow/extension/CcResolver.java oa-flow-service/src/main/java/com/tianxing/oa/flow/service/FlowTaskService.java && git commit -m "feat(flow): 节点办结读 oa:cc 解析抄送名单并入 flow.task.completed 事件(方案A)"`

---

### Task 3: Rust outbox 新增 flow.task.completed 分支 → 写 flow_cc

**Files:** `/home/karl/Working/TianXing/OA/oa-server/crates/oa-web/src/outbox_consumer.rs`

- [ ] **Step 1:** 在 `dispatch_business`（行 150-304）开头的 `if routing_key != "flow.approved"` 短路（行 158-160）**之前**插入新分支，专门处理办结抄送。`dispatch_business` 在事务 `tx` 内执行，与归档原子提交:

```rust
    // 节点办结抄送(方案A)：flow.task.completed 携带该节点 oa:cc 解析出的被抄送人列表，
    // 逐条写 flow_cc（去重沿用 spec#1 写法）。与 flow.approved 业务回写互斥（不同 routing_key）。
    if routing_key == "flow.task.completed" {
        let inst_id = payload
            .get("instanceId")
            .or_else(|| payload.get("processInstanceId"))
            .and_then(|x| x.as_str());
        let cc_ids: Vec<i64> = payload
            .get("cc")
            .and_then(|x| x.as_array())
            .map(|arr| arr.iter().filter_map(|v| v.as_i64()).collect())
            .unwrap_or_default();
        if let Some(iid) = inst_id {
            if !cc_ids.is_empty() {
                let pk = payload.get("processKey").and_then(|x| x.as_str());
                // title：processName 优先，回退 processKey
                let title = payload
                    .get("processName")
                    .and_then(|x| x.as_str())
                    .filter(|s| !s.is_empty())
                    .or(pk);
                // 操作人 id（字符串）→ i64，作 from_user_id
                let from_uid: Option<i64> = payload
                    .get("operatorId")
                    .or_else(|| payload.get("assignee"))
                    .and_then(|x| x.as_str())
                    .and_then(|s| s.parse::<i64>().ok());
                // 去重 + 限量 50，防资源放大
                let mut uniq: Vec<i64> = cc_ids;
                uniq.sort_unstable();
                uniq.dedup();
                uniq.truncate(50);
                for cc in uniq {
                    // 幂等：同 (instance_id, cc_user_id) 已存在则跳过，避免重复消费/多节点重复抄送
                    let exists: i64 = sqlx::query_scalar(
                        "SELECT EXISTS(SELECT 1 FROM flow_cc WHERE instance_id = ? AND cc_user_id = ?)",
                    )
                    .bind(iid)
                    .bind(cc)
                    .fetch_one(&mut **tx)
                    .await?;
                    if exists != 0 {
                        continue;
                    }
                    sqlx::query(
                        "INSERT INTO flow_cc(instance_id, process_key, title, cc_user_id, from_user_id)
                         VALUES (?, ?, ?, ?, ?)",
                    )
                    .bind(iid)
                    .bind(pk)
                    .bind(title)
                    .bind(cc)
                    .bind(from_uid)
                    .execute(&mut **tx)
                    .await?;
                }
                tracing::info!(instance = iid, "[outbox-consumer] flow.task.completed → flow_cc");
            }
        }
        return Ok(());
    }
```

- [ ] **Step 2:** 验证编译 + 格式 + clippy: `cd /home/karl/Working/TianXing/OA/oa-server && cargo build -p oa-web 2>&1 | grep -E "error|warning: unused" ; cargo fmt -p oa-web ; cargo clippy -p oa-web --all-targets -- -D warnings 2>&1 | tail -5`，期望无 error/unused、clippy 干净。

- [ ] **Step 3:** 提交: `git add oa-server/crates/oa-web/src/outbox_consumer.rs && git commit -m "feat(outbox): flow.task.completed 写 flow_cc(节点办结抄送, 幂等去重)"`

---

### Task 4: Rust ensure_instance_readable（IDOR 数据范围）+ 三读端调用

**Files:** `/home/karl/Working/TianXing/OA/oa-server/crates/oa-flow-proxy/src/lib.rs`

- [ ] **Step 1:** 新增 helper `ensure_instance_readable`。放在 handlers 区（建议紧接 `forward_auth` 之后，行 166 后）。允许 = `hasPerm('*')` 短路（admin/super）∨ 发起人 ∨ 历史受理人 ∨ 被抄送人；否则 `Forbidden`:

```rust
/// 读端 IDOR 数据范围校验：当前用户须为以下之一才可读该实例详情/历史/评论：
///   - 拥有通配权限 '*'（admin/super，短路放行，避免运维查不了）
///   - 发起人（实例详情 startUserId == user.user_id）
///   - 历史受理人（history 任一 assignee == user.user_id）
///   - 被抄送人（flow_cc 存在 cc_user_id = user.user_id AND instance_id = id）
/// 任一不满足 → AppError::Forbidden。
async fn ensure_instance_readable(
    st: &FlowState,
    user: &AuthUser,
    id: &str,
    auth: Option<&str>,
) -> AppResult<()> {
    // ① 通配权限短路（perms 来自 AuthUser；与全局 '*' 约定一致）
    if user.perms.iter().any(|p| p == "*") {
        return Ok(());
    }
    let me = user.user_id;

    // ② 被抄送人（本地表，最便宜，先查）
    let cc_hit: i64 = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM flow_cc WHERE instance_id = ? AND cc_user_id = ?)",
    )
    .bind(id)
    .bind(me)
    .fetch_one(&st.pool)
    .await?;
    if cc_hit != 0 {
        return Ok(());
    }

    // ③ 发起人：拉实例详情看 startUserId
    let detail = st
        .client
        .get_json(
            &format!("/api/internal/v1/flow-engine/instances/{}", urlencode(id)),
            auth,
        )
        .await?;
    let start_user = detail
        .get("startUserId")
        .and_then(|v| v.as_str())
        .and_then(|s| s.parse::<i64>().ok());
    if start_user == Some(me) {
        return Ok(());
    }

    // ④ 历史受理人：history 任一 assignee == me
    let hist = st
        .client
        .get_json(
            &format!(
                "/api/internal/v1/flow-engine/instances/{}/history",
                urlencode(id)
            ),
            auth,
        )
        .await?;
    let me_str = me.to_string();
    let acted = hist
        .as_array()
        .map(|arr| {
            arr.iter()
                .any(|h| h.get("assignee").and_then(|a| a.as_str()) == Some(me_str.as_str()))
        })
        .unwrap_or(false);
    if acted {
        return Ok(());
    }

    Err(AppError::Forbidden)
}
```

- [ ] **Step 2:** 确认 `AuthUser` 暴露 `perms` 字段且类型支持 `.iter()`。验证: `grep -n "pub struct AuthUser" -A 12 /home/karl/Working/TianXing/OA/oa-server/crates/oa-auth/src/*.rs`。若字段名不是 `perms`（可能是 `permissions`/`perm_codes`）或不在 `AuthUser` 上，则改用 `oa_org::ensure_perm(&st.pool, user.user_id, "*")` 思路不可行（无 '*' 权限码）——**改为**直接查 super_admin 短路: 复用 spec 已有口径，加一句 `let is_admin: i64 = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM sys_user_role WHERE user_id = ? AND role_code IN ('super_admin','admin'))").bind(me).fetch_one(&st.pool).await?; if is_admin != 0 { return Ok(()); }` 替换 Step1 的 `perms` 短路。**先按 grep 结果二选一定稿**。

- [ ] **Step 3:** 改三个读端 handler，开头调用 helper。`get_instance`（行 394-408）：把签名 `_user: AuthUser` 改成 `user: AuthUser`，在拉详情前加一行 `ensure_instance_readable(&st, &user, &id, forward_auth(&headers).as_deref()).await?;`（注意 helper 内部会再拉一次 detail——可接受；若想省一次调用，get_instance 可复用 helper 返回，但为简洁先各自独立调用）。

- [ ] **Step 4:** `instance_history`（行 410-427）：`_user` → `user`，函数体首行加 `ensure_instance_readable(&st, &user, &id, forward_auth(&headers).as_deref()).await?;`。

- [ ] **Step 5:** `instance_comments`（行 429-446）：`_user` → `user`，函数体首行加 `ensure_instance_readable(&st, &user, &id, forward_auth(&headers).as_deref()).await?;`。

- [ ] **Step 6:** 验证: `cd /home/karl/Working/TianXing/OA/oa-server && cargo build -p oa-flow-proxy 2>&1 | grep -E "error|warning" ; cargo fmt -p oa-flow-proxy ; cargo clippy -p oa-flow-proxy --all-targets -- -D warnings 2>&1 | tail -5`，期望干净。

- [ ] **Step 7:** 提交: `git add oa-server/crates/oa-flow-proxy/src/lib.rs && git commit -m "feat(flow-proxy): 读端 ensure_instance_readable 数据范围校验(发起人/受理人/抄送人, admin短路) 防 IDOR"`

---

### Task 5: H-2 去 username（UserNameDTO + SQL + service 映射）

**Files:**
- `/home/karl/Working/TianXing/OA/oa-server/crates/oa-org/src/dto.rs`
- `/home/karl/Working/TianXing/OA/oa-server/crates/oa-org/src/repo.rs`
- `/home/karl/Working/TianXing/OA/oa-server/crates/oa-org/src/service.rs`

- [ ] **Step 1:** `dto.rs` 行 322-329：从 `UserNameDTO` 删除 `pub username: String,` 字段，只留 `id/nickname/real_name`:

```rust
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UserNameDTO {
    pub id: i64,
    pub nickname: Option<String>,
    pub real_name: Option<String>,
}
```

- [ ] **Step 2:** `repo.rs` 行 918-936 `users_names_by_ids`：返回类型由 `Vec<(i64, String, Option<String>, Option<String>)>` 改为 `Vec<(i64, Option<String>, Option<String>)>`；SQL `SELECT id, username, nickname, real_name` 改为 `SELECT id, nickname, real_name`；`query_as::<_, (i64, String, Option<String>, Option<String>)>` 改为 `query_as::<_, (i64, Option<String>, Option<String>)>`。

- [ ] **Step 3:** `service.rs` 行 431-442 `users_names`：map 闭包 `|(id, username, nickname, real_name)|` 改为 `|(id, nickname, real_name)|`，构造体去掉 `username,` 那行:

```rust
    pub async fn users_names(&self, ids: &[i64]) -> AppResult<Vec<UserNameDTO>> {
        Ok(repo::users_names_by_ids(&self.pool, ids)
            .await?
            .into_iter()
            .map(|(id, nickname, real_name)| UserNameDTO {
                id,
                nickname,
                real_name,
            })
            .collect())
    }
```

- [ ] **Step 4:** handler `user_names`（handler.rs 行 427-439）无需改（直接转发 DTO）。验证: `cd /home/karl/Working/TianXing/OA/oa-server && cargo build -p oa-org 2>&1 | grep -E "error|warning"`，期望无 error。

- [ ] **Step 5:** `cargo fmt -p oa-org && cargo clippy -p oa-org --all-targets -- -D warnings 2>&1 | tail -5`，期望干净。

- [ ] **Step 6:** 提交: `git add oa-server/crates/oa-org/src/dto.rs oa-server/crates/oa-org/src/repo.rs oa-server/crates/oa-org/src/service.rs && git commit -m "refactor(org): UserNameDTO 去 username 字段(H-2, 只留 id/nickname/realName)"`

---

### Task 6: 全量构建 + smoke 断言补充 + README 计数同步

**Files:**
- `/home/karl/Working/TianXing/OA/scripts/oa-dev.sh`
- `/home/karl/Working/TianXing/OA/README.md`

- [ ] **Step 1:** 整库构建确认无回归: `cd /home/karl/Working/TianXing/OA/oa-server && cargo build --workspace 2>&1 | tail -5 && cargo test --workspace --all-features 2>&1 | tail -15`，期望全绿。

- [ ] **Step 2:** 在 `scripts/oa-dev.sh` 的草稿 CRUD 块附近（行 766 后 `删除草稿 OK` 之后）新增 spec#1/2 端点断言。`$TOKEN` 是 admin token，`AUTH_H` 已定义:

```bash
  # ── spec#1/2 后端端点断言 ──
  # GET /org/users/names?ids= 返回数组且不含 username（H-2）
  UN=$(curl -fsS "${AUTH_H[@]}" "http://127.0.0.1:$RUST_PORT/api/v1/org/users/names?ids=1")
  if echo "$UN" | python3 -c 'import sys,json;d=json.load(sys.stdin)["data"];assert isinstance(d,list)' 2>/dev/null; then
    _pass "/org/users/names 返回数组"
  else _fail "/org/users/names 非数组：$UN"; fi
  if echo "$UN" | grep -q '"username"'; then _fail "/org/users/names 仍含 username（H-2 未去）"; else _pass "/org/users/names 不含 username (H-2)"; fi

  # /flow/cc 列表（空数组也算 OK）
  CC=$(curl -fsS "${AUTH_H[@]}" "http://127.0.0.1:$RUST_PORT/api/v1/flow/cc")
  if echo "$CC" | python3 -c 'import sys,json;d=json.load(sys.stdin)["data"];assert isinstance(d,list)' 2>/dev/null; then
    _pass "/flow/cc 返回数组"
  else _fail "/flow/cc 非数组：$CC"; fi
  # /flow/cc/unread-count -> {count}
  CCU=$(curl -fsS "${AUTH_H[@]}" "http://127.0.0.1:$RUST_PORT/api/v1/flow/cc/unread-count")
  _contains "$CCU" '"count"' "/flow/cc/unread-count 返回 count"

  # /flow/instances/<任意>/comments 返回数组（发起人 admin 可读自己的实例；用已发起实例 id）
  # 复用前文已发起的请假实例 id 变量（若脚本里叫 LEAVE_IID 则用之；否则用任一 admin 发起实例）。
  if [[ -n "${LEAVE_IID:-}" ]]; then
    CM=$(curl -fsS "${AUTH_H[@]}" "http://127.0.0.1:$RUST_PORT/api/v1/flow/instances/$LEAVE_IID/comments")
    if echo "$CM" | python3 -c 'import sys,json;d=json.load(sys.stdin)["data"];assert isinstance(d,list)' 2>/dev/null; then
      _pass "/flow/instances/<id>/comments 返回数组"
    else _fail "comments 非数组：$CM"; fi
  fi

  # /flow/drafts 建带 wizardModel 的草稿并 get 回吐（spec#1 wizardModel 持久化）
  WZ_CREATE=$(curl -fsS -X POST "${AUTH_H[@]}" -H 'Content-Type: application/json' \
    -d "{\"processKey\":\"smoke-wizard\",\"name\":\"wizard 草稿\",\"bpmnXml\":$(python3 -c "import json,sys;print(json.dumps(sys.argv[1]))" "$DRAFT_XML"),\"wizardModel\":\"{\\\"nodes\\\":[{\\\"id\\\":\\\"n1\\\"}]}\"}" \
    "http://127.0.0.1:$RUST_PORT/api/v1/flow/drafts")
  WZ_ID=$(echo "$WZ_CREATE" | python3 -c 'import sys,json;print(json.load(sys.stdin)["data"])' 2>/dev/null)
  if [[ -n "$WZ_ID" && "$WZ_ID" =~ ^[0-9]+$ ]]; then
    WZ_GET=$(curl -fsS "${AUTH_H[@]}" "http://127.0.0.1:$RUST_PORT/api/v1/flow/drafts/$WZ_ID")
    _contains "$WZ_GET" 'wizardModel' "草稿 get 回吐 wizardModel"
    curl -fsS -X DELETE "${AUTH_H[@]}" "http://127.0.0.1:$RUST_PORT/api/v1/flow/drafts/$WZ_ID" >/dev/null
  else _fail "创建 wizardModel 草稿失败：$WZ_CREATE"; fi
```
注: **先确认草稿 get 单查端点存在**（`grep -n "drafts/:id\|draft.*get" oa-server/crates/oa-flow-proxy/src/draft.rs`）与 `wizardModel` 字段确由 spec#1 后端持久化；若单查端点/字段名不同，按实际调整 URL 与断言串。`LEAVE_IID` 若脚本无此变量，改用脚本里已存在的「admin 发起实例 id」变量名（先 `grep -n "instances\".*POST\|START_LEAVE\|INST_ID\|发起" scripts/oa-dev.sh` 定位）。

- [ ] **Step 3:** 新增 **IDOR 断言**：用第二个用户（非发起人/非参与/非抄送）访问 admin 发起的实例详情应被拒。利用第 9 节已创建的 `$SMOKE_USER`/`$NEW_ID`（在其 disable 之前，或新建一个专用用户）。建议在第 9 节 disable 之前插入，或单独 login 一个新用户:

```bash
  # ── IDOR：第二用户访问他人实例详情应被拒（Forbidden/非 0） ──
  IDOR_USER="idor-$$"
  curl -fsS -X POST "${AUTH_H[@]}" -H 'Content-Type: application/json' \
    -d "{\"username\":\"$IDOR_USER\",\"password\":\"Idor@123456\",\"nickname\":\"越权$$\",\"roleCodes\":[\"employee\"]}" \
    "http://127.0.0.1:$RUST_PORT/api/v1/users" >/dev/null
  IDOR_LOGIN=$(curl -fsS -X POST -H 'Content-Type: application/json' \
    -d "{\"username\":\"$IDOR_USER\",\"password\":\"Idor@123456\"}" \
    "http://127.0.0.1:$RUST_PORT/api/v1/auth/login")
  IDOR_TOKEN=$(echo "$IDOR_LOGIN" | python3 -c 'import sys,json;print(json.load(sys.stdin)["data"]["token"])' 2>/dev/null)
  if [[ -n "${LEAVE_IID:-}" && -n "$IDOR_TOKEN" ]]; then
    IDOR_RESP=$(curl -fsS -H "Authorization: Bearer $IDOR_TOKEN" \
      "http://127.0.0.1:$RUST_PORT/api/v1/flow/instances/$LEAVE_IID")
    # 期望非 code:0（Forbidden 走 HTTP 403→curl -f 会失败返回空，或 body code!=0）
    if [[ -z "$IDOR_RESP" ]] || ! echo "$IDOR_RESP" | grep -q '"code":0'; then
      _pass "IDOR：第二用户访问他人实例被拒"
    else _fail "IDOR 未拦截：$IDOR_RESP"; fi
  fi
```
注: `Forbidden` 在本项目映射 **HTTP 403**（CLAUDE.md 状态约定），`curl -fsS` 遇 403 会非零退出 → `$IDOR_RESP` 为空。故断言用「空 或 body 不含 `code:0`」双保险。`token` 字段路径按登录响应实际结构（`grep -n "\"token\"\|access_token\|accessToken" oa-server/crates/oa-auth/src/*.rs` 确认）。disable/delete `$IDOR_USER` 收尾（可选，避免污染计数）: `curl ... DELETE /users/<id>`（需先取其 id）。

- [ ] **Step 4:** 数清新增 `_pass`/`_contains`/`_eq` 断言条数（上面约 7-9 条），把 README 与脚本自引用断言从 `359/0` 改为新基线 `<N>/0`。改 4 处: README.md 行 4、行 153、行 217，及 `scripts/oa-dev.sh:1291` 的 `_contains "$(cat $ROOT/README.md)" "359/0"`。**新数字 = 实际 smoke 跑出的 PASS 数**（先跑一次拿准数，别凭估算）。

- [ ] **Step 5:** 起服务跑 smoke: `cd /home/karl/Working/TianXing/OA && ./scripts/oa-dev.sh restart && ./scripts/oa-dev.sh smoke 2>&1 | tail -30`（起服务若被 sandbox 清理，用 `dangerouslyDisableSandbox`）。期望末行 `<N>/0` 全过；据实际 PASS 数定稿 Step 4 的数字后再跑一遍确认 README 自引用断言通过。

- [ ] **Step 6:** 提交: `git add scripts/oa-dev.sh README.md && git commit -m "test(smoke): 补 spec#1/2 端点(users/names去username, flow/cc, comments, wizard草稿) + IDOR 断言, 同步计数基线"`

---

注意事项汇总（交接给执行者）:
1. Task 1 与 Task 4 同改 `oa-flow-proxy/src/lib.rs`，建议先做 Task 1 提交、再做 Task 4 提交（行号会因 Task 1 删除而下移，Task 4 按删除后内容定位 handler）。
2. 新增迁移**本任务无**（flow_cc 表已由 spec#1 落地）；故无需 touch oa-infra。
3. `AuthUser.perms` 字段名须先 grep 确认（Task 4 Step 2 给了两套方案，二选一）。
4. smoke 里 `LEAVE_IID` / 登录 token 字段路径 / 草稿单查端点与 `wizardModel` 持久化均须先 grep 核对实际名称再落断言（Task 6 Step 2/3 已标注核对点）。
5. README 自引用 `359/0` 共 4 处（README 行 4/153/217 + oa-dev.sh:1291），改计数时四处同步，否则 smoke 自断言红。
6. 关键文件绝对路径: `/home/karl/Working/TianXing/OA/oa-server/crates/oa-flow-proxy/src/lib.rs`、`/home/karl/Working/TianXing/OA/oa-server/crates/oa-web/src/outbox_consumer.rs`、`/home/karl/Working/TianXing/OA/oa-server/crates/oa-org/src/{dto,repo,service}.rs`、`/home/karl/Working/TianXing/OA/oa-flow-service/src/main/java/com/tianxing/oa/flow/service/FlowTaskService.java`、新建 `/home/karl/Working/TianXing/OA/oa-flow-service/src/main/java/com/tianxing/oa/flow/extension/CcResolver.java`、`/home/karl/Working/TianXing/OA/scripts/oa-dev.sh`、`/home/karl/Working/TianXing/OA/README.md`。

## 阶段B — 前端小修

放 frontend-small 全部(Task 7-11)。Apply.vue 配合方案A去掉 `extractCc`/`curBpmnXml` 与发起时 cc 注入(`previewXml` 预览保留);`UserName` 类型/`nameOf` 兜底链配合 H-2 去 `username`(`PositionUser`/`RoleUserDTO` 仍各自含 username,勿误改);姓名缓存加 2000 上限简化 LRU;三专用页申请人列 `user-{id}` 兜底改 `nameOf`。Task 11(MyRecords 真分页)有后端依赖:`/biz/records` 现仅 `limit`、返回裸 `Vec`(非 PageResult),须后端先补 `page/pageSize` + 返回 `PageResult{records,total}` 才执行前端步骤。

### Task 7 — Apply.vue 去掉发起时抄送注入(配合方案A:纯节点办结抄送)
**Files:** `/home/karl/Working/TianXing/OA/oa-web/src/pages/flow/Apply.vue`, `/home/karl/Working/TianXing/OA/oa-web/src/api/flow.ts`

背景:方案A 移除"发起时一次性抄送"。Apply.vue 当前在 `submitStart` 里调用 `extractCc(bpmnXml)` 并把 `ccUserIds`/`ccRoleCodes` 注入 `startInstance`。抄送改为完全在 Java 节点办结时触发,前端发起时不再写 flow_cc。同时清理为此目的拉取的 `curBpmnXml`(BPMN 预览仍用 `previewXml`,与抄送无关,保留)。

- [ ] **Step 1:** 删除 `extractCc` 函数及其上方的注释块(Apply.vue 第 365-379 行,即从 `// 当前流程定义的 BPMN(用于发起时提取...)` 到 `extractCc` 函数 `}` 结束),整段移除:
```ts
// 当前流程定义的 BPMN（用于发起时提取节点级"办结抄送" oa:cc，闭合方案B）。
const curBpmnXml    = ref<string>('')

// 从定义 BPMN 提取节点级"办结抄送"（P1 方案B：发起时一次性合并抄送）。
function extractCc(bpmnXml: string): { ccUserIds: number[]; ccRoleCodes: string[] } {
  const ccUserIds: number[] = []
  const ccRoleCodes: string[] = []
  const re = /<oa:cc\s+type="(role|user)"\s+value="([^"]*)"\s*\/>/g
  let m: RegExpExecArray | null
  while ((m = re.exec(bpmnXml)) !== null) {
    if (m[1] === 'user') { const n = Number(m[2]); if (!Number.isNaN(n)) ccUserIds.push(n) }
    else if (m[2]) ccRoleCodes.push(m[2])
  }
  return { ccUserIds, ccRoleCodes }
}
```
期望:`curBpmnXml`、`extractCc` 不再存在(`previewXml` 保留)。

- [ ] **Step 2:** 在 `onStart` 里去掉对 `curBpmnXml` 的写入。当前(第 399-404 行):
```ts
  previewXml.value = ''
  curBpmnXml.value = ''
  // 拉 BPMN XML 给流转预览，并留作发起时提取 oa:cc
  flowApi.getDefinition(flow.key, { silent: true }).then(d => {
    previewXml.value = d?.bpmnXml || ''
    curBpmnXml.value = d?.bpmnXml || ''
  }).catch(() => {})
```
改为:
```ts
  previewXml.value = ''
  // 拉 BPMN XML 仅用于流转预览（方案A：抄送已移到节点办结，发起时不再解析 oa:cc）
  flowApi.getDefinition(flow.key, { silent: true }).then(d => {
    previewXml.value = d?.bpmnXml || ''
  }).catch(() => {})
```
期望:`onStart` 不再写 `curBpmnXml`。

- [ ] **Step 3:** 在 `submitStart` 里去掉 `extractCc` 调用与 cc 注入。当前(第 439-450 行):
```ts
    // 提取定义里的"办结抄送"（方案B：发起时随实例一次性合并）。
    let bpmnXml = curBpmnXml.value
    if (!bpmnXml) {
      try { bpmnXml = (await flowApi.getDefinition(curFlow.value.key, { silent: true }))?.bpmnXml || '' } catch { bpmnXml = '' }
    }
    const { ccUserIds, ccRoleCodes } = extractCc(bpmnXml)
    const inst = await flowApi.startInstance({
      processKey:  curFlow.value.key,
      variables:   vars,
      ...(ccUserIds.length ? { ccUserIds } : {}),
      ...(ccRoleCodes.length ? { ccRoleCodes } : {}),
    })
```
改为:
```ts
    // 方案A：抄送在节点办结时由 Java 触发，发起时不再注入 ccUserIds/ccRoleCodes。
    const inst = await flowApi.startInstance({
      processKey:  curFlow.value.key,
      variables:   vars,
    })
```
期望:`startInstance` 仅传 `processKey` + `variables`,不再有 `ccUserIds`/`ccRoleCodes`。

- [ ] **Step 4:** flow.ts 的 `StartInstanceRequest` 保留 `ccUserIds?`(契约 C3 仍可能用)但把 `ccRoleCodes` 注释更新为"已废弃(方案A移除发起时抄送)";最简做法是把第 128-129 行注释改为:
```ts
  /** @deprecated 方案A 移除发起时抄送，节点办结时由 Java 写 flow_cc；保留类型仅向后兼容。 */
  ccRoleCodes?: string[]
```
期望:类型仍在但标注废弃,无调用点。

- [ ] **Step 5:** 构建验证 + 提交:
```bash
cd /home/karl/Working/TianXing/OA/oa-web && pnpm build 2>&1 | tail -20
```
期望:`vue-tsc` 0 类型错、`vite build` 成功。然后:
```bash
cd /home/karl/Working/TianXing/OA && git add oa-web/src/pages/flow/Apply.vue oa-web/src/api/flow.ts && git commit -m "refactor(flow): drop start-time cc injection in Apply (scheme A: node-completion cc only)"
```

---

### Task 8 — 生成器 exclusiveGateway 加 default + 数字样式条件加注释
**Files:** `/home/karl/Working/TianXing/OA/oa-web/src/composables/useBpmnGenerator.ts`

背景:Flowable 严谨要求 exclusiveGateway 指定 `default` 指向"跳过(否则)"那条 sequenceFlow,避免所有条件不命中时无路可走报错;那条 default flow 自身不能带 conditionExpression(已满足:`addFlow(gwId(i), nextEntry)` 无 cond)。另外 `renderConditionValue` 的"数字样式字符串当数字处理"是有意取舍,加注释防误改。

- [ ] **Step 1:** `addFlow` 返回新建 flow 的 id,便于把 default flow id 挂到网关。当前(第 163-165 行):
```ts
  const addFlow = (src: string, tgt: string, cond?: string) => {
    flows.push({ id: `f${flowIdx++}`, src, tgt, cond })
  }
```
改为:
```ts
  const addFlow = (src: string, tgt: string, cond?: string): string => {
    const id = `f${flowIdx++}`
    flows.push({ id, src, tgt, cond })
    return id
  }
```
期望:`addFlow` 返回 `string`(flow id)。

- [ ] **Step 2:** 改 exclusiveGateway 声明用占位 + 回填 default。当前条件分支(第 181-189 行):
```ts
    if (n.condition) {
      proc.push(`    <exclusiveGateway id="${gwId(i)}" name="${esc(n.name)}条件"/>`)
      if (!prevWasConditioned) addFlow(prevRef, gwId(i))     // 前驱 → 网关
      addFlow(gwId(i), nodeId(i), conditionExpr(n.condition)) // 命中条件 → 节点
      addFlow(gwId(i), nextEntry)                             // 不命中 → 跳过到下一入口
      proc.push(buildUserTask(n, i, m.formKey))
      addFlow(nodeId(i), nextEntry)                           // 审批完成 → 下一入口
      prevRef = nodeId(i)
      prevWasConditioned = true
    } else {
```
改为(先 push 占位记下索引,连完线后回填 `default` 属性):
```ts
    if (n.condition) {
      // 先占位，待 default flow(跳过分支) id 确定后回填 default 属性
      const gwPushIdx = proc.length
      proc.push('')
      if (!prevWasConditioned) addFlow(prevRef, gwId(i))     // 前驱 → 网关
      addFlow(gwId(i), nodeId(i), conditionExpr(n.condition)) // 命中条件 → 节点
      const skipFlowId = addFlow(gwId(i), nextEntry)         // 不命中 → 跳过到下一入口（=default，无 conditionExpression）
      proc[gwPushIdx] = `    <exclusiveGateway id="${gwId(i)}" name="${esc(n.name)}条件" default="${skipFlowId}"/>`
      proc.push(buildUserTask(n, i, m.formKey))
      addFlow(nodeId(i), nextEntry)                           // 审批完成 → 下一入口
      prevRef = nodeId(i)
      prevWasConditioned = true
    } else {
```
期望:每个条件网关 XML 含 `default="fN"`,且该 fN 是无 conditionExpression 的跳过边。

- [ ] **Step 3:** 给 `renderConditionValue` 加有意取舍注释。当前(第 46-50 行):
```ts
/** 数值不加引号；字符串加单引号（值本身仍走 esc）。 */
export function renderConditionValue(value: string | number): string {
  const isNum = typeof value === 'number' || /^-?\d+(\.\d+)?$/.test(String(value).trim())
  return isNum ? String(value).trim() : `'${esc(spelStr(String(value)))}'`
}
```
改为(仅加注释,逻辑不动):
```ts
/**
 * 数值不加引号；字符串加单引号（值本身仍走 esc）。
 * 有意取舍：用正则识别「数字样式字符串」(如文本框输入的 "5000") 也按数字渲染，
 * 这样「金额 > 5000」即便用户在文本输入框里填，仍生成 ${amount > 5000} 数值比较；
 * 若改成 typeof-only，"5000" 会退化成 ${amount > '5000'} 字符串比较致误判，故不改。
 */
export function renderConditionValue(value: string | number): string {
  const isNum = typeof value === 'number' || /^-?\d+(\.\d+)?$/.test(String(value).trim())
  return isNum ? String(value).trim() : `'${esc(spelStr(String(value)))}'`
}
```
期望:逻辑零改动,仅注释说明。

- [ ] **Step 4:** 构建验证(BPMN 生成器有 moddle 解析校验,default 属性合法性会被 `validateBpmnXml` 路径覆盖,但 build 仅做类型检查):
```bash
cd /home/karl/Working/TianXing/OA/oa-web && pnpm build 2>&1 | tail -20
```
期望:0 类型错、build 成功。可选快速核验生成串含 default:
```bash
cd /home/karl/Working/TianXing/OA/oa-web && grep -n 'default="' src/composables/useBpmnGenerator.ts
```
期望:能看到回填行 `default="${skipFlowId}"`。

- [ ] **Step 5:** 提交:
```bash
cd /home/karl/Working/TianXing/OA && git add oa-web/src/composables/useBpmnGenerator.ts && git commit -m "fix(flow-gen): set exclusiveGateway default to skip-flow; annotate numeric-string condition"
```

---

### Task 9 — useUserNames 缓存加上限 + 去 username 兜底(配合 H-2)
**Files:** `/home/karl/Working/TianXing/OA/oa-web/src/composables/useUserNames.ts`, `/home/karl/Working/TianXing/OA/oa-web/src/api/org.ts`

背景:H-2 把 `UserNameDTO`/`users_names_by_ids` SQL 去掉 `username` 字段(只留 id/nickname/real_name)。前端 `UserName` 类型把 `username` 改可选/移除,`nameOf` 兜底链相应去掉 `u.username`。另:`cache` 是模块级单例无上限,长会话翻页可能无限增长 → 加 >2000 条时 clear 再重建的简化 LRU。注意:`org.ts` 的 `PositionUser`/`RoleUserDTO` 仍各自含 `username`,与 `UserName` 是不同类型,不要误改。

- [ ] **Step 1:** org.ts 的 `UserName` 类型去掉 `username`(改可选最稳妥,避免别处引用断;但兜底链已不读它,直接移除更干净——这里采用移除)。当前(第 152-158 行):
```ts
// 用户姓名批量（契约 C2）
export interface UserName {
  id: number
  username: string
  nickname?: string | null
  realName?: string | null
}
```
改为:
```ts
// 用户姓名批量（契约 C2；H-2：脱敏，不再返回 username）
export interface UserName {
  id: number
  nickname?: string | null
  realName?: string | null
}
```
期望:`UserName` 不含 `username`。(`PositionUser`、`RoleUserDTO` 等其它含 username 的类型保持不动。)

- [ ] **Step 2:** useUserNames.ts 兜底链去 `u.username`。当前(第 16-24 行):
```ts
  /** 优先级 nickname || realName || username || ('#' + id)。 */
  function nameOf(id: string | number | null | undefined): string {
    if (id == null || id === '') return '—'
    const key = normId(id)
    const u = cache.get(key)
    if (u) return u.nickname || u.realName || u.username || `#${key}`
    // 缓存未命中：触发一次补齐（不阻塞，先返回占位）。
    preload([id])
    return `#${key}`
  }
```
改为:
```ts
  /** 优先级 nickname || realName || ('#' + id)（H-2：username 已脱敏不返回）。 */
  function nameOf(id: string | number | null | undefined): string {
    if (id == null || id === '') return '—'
    const key = normId(id)
    const u = cache.get(key)
    if (u) return u.nickname || u.realName || `#${key}`
    // 缓存未命中：触发一次补齐（不阻塞，先返回占位）。
    preload([id])
    return `#${key}`
  }
```
期望:兜底链 `nickname || realName || #id`。

- [ ] **Step 3:** cache 加上限。在 `preload` 的 `.then` 写入处(第 40-42 行)前加容量保护。当前:
```ts
      .then((rows) => {
        for (const r of rows) cache.set(normId(r.id), r)
      })
```
改为:
```ts
      .then((rows) => {
        // 简化 LRU：超过上限直接清空重建，防模块级单例无限增长
        if (cache.size + rows.length > CACHE_MAX) cache.clear()
        for (const r of rows) cache.set(normId(r.id), r)
      })
```
并在文件顶部 `inflight` 声明后(第 7 行后)加常量:
```ts
// 姓名缓存上限：超出则整表清空重建（简化 LRU，避免长会话无限增长）
const CACHE_MAX = 2000
```
期望:写入前判断 `cache.size + rows.length > 2000` 即 `clear()`。

- [ ] **Step 4:** 构建验证(顺带验证全仓没有别处读 `UserName.username`):
```bash
cd /home/karl/Working/TianXing/OA/oa-web && grep -rn "\.username" src/composables/useUserNames.ts; grep -rn "UserName\b" src --include=*.ts --include=*.vue | grep -iv "PositionUser\|RoleUser\|UserNameDTO" ; pnpm build 2>&1 | tail -20
```
期望:useUserNames 无 `.username`;build 0 类型错。若 grep 暴露别处把 `userNames()` 结果当 `username` 用,需一并修(预期无)。

- [ ] **Step 5:** 提交:
```bash
cd /home/karl/Working/TianXing/OA && git add oa-web/src/composables/useUserNames.ts oa-web/src/api/org.ts && git commit -m "fix(org-web): drop username from UserName (H-2 desensitize); cap name cache at 2000"
```

---

### Task 10 — 三专用页申请人列 user-{id} → nameOf
**Files:** `/home/karl/Working/TianXing/OA/oa-web/src/pages/flow/MyLeaves.vue`, `/home/karl/Working/TianXing/OA/oa-web/src/pages/flow/MyExpenses.vue`, `/home/karl/Working/TianXing/OA/oa-web/src/pages/flow/MyOvertime.vue`

背景:三页申请人列在无 `applicantUsername` 时显示生硬的 `user-{id}`/`user-${id}`。改为 `useUserNames` 的 `nameOf`(引入 + 在 load 后 `preload` 申请人 id),兜底显示真实昵称而非 `user-123`。`MyRecords.vue` 已是 nameOf 范本,照搬。

- [ ] **Step 1 (MyLeaves):** 模板申请人列(第 48-59 行)改:
```vue
        <el-table-column
          label="申请人"
          width="180"
        >
          <template #default="{ row }">
            {{ row.applicantUsername || nameOf(row.applicantId) }}
          </template>
        </el-table-column>
```
script `import http` 之后加:
```ts
import { useUserNames } from '@/composables/useUserNames'
```
在 `const scope = ...` 之后加:
```ts
const { nameOf, preload } = useUserNames()
```
`load()` 拉到 rows 后(`rows.value = await http.get...` 那句之后、`} finally` 之前)加:
```ts
    preload(rows.value.map(r => r.applicantId).filter((x): x is number => x != null))
```
期望:无 username 时显示昵称兜底,旧 `<span v-else class="muted">user-{{ row.applicantId }}</span>` 已被替换移除。

- [ ] **Step 2 (MyExpenses):** 模板申请人列 default(第 52-54 行)`{{ row.applicantUsername || \`user-${row.applicantId || '?'}\` }}` 改为 `{{ row.applicantUsername || nameOf(row.applicantId) }}`;同 Step 1 加 `import { useUserNames }`、`const { nameOf, preload } = useUserNames()`、`load()` 内 `preload(rows.value.map(r => r.applicantId).filter((x): x is number => x != null))`。
期望:`user-${id}` 兜底消失,改 nameOf。

- [ ] **Step 3 (MyOvertime):** 同 Step 2 处理(模板第 52-54 行同样的 `user-${row.applicantId || '?'}` 改 `nameOf(row.applicantId)`;script 加 import/composable/preload)。
期望:`user-${id}` 兜底消失,改 nameOf。

- [ ] **Step 4:** 构建验证:
```bash
cd /home/karl/Working/TianXing/OA/oa-web && grep -rn "user-{{\|user-\${" src/pages/flow/MyLeaves.vue src/pages/flow/MyExpenses.vue src/pages/flow/MyOvertime.vue; pnpm build 2>&1 | tail -20
```
期望:grep 无残留 `user-{id}` 兜底;build 0 类型错。

- [ ] **Step 5:** 提交:
```bash
cd /home/karl/Working/TianXing/OA && git add oa-web/src/pages/flow/MyLeaves.vue oa-web/src/pages/flow/MyExpenses.vue oa-web/src/pages/flow/MyOvertime.vue && git commit -m "fix(flow-web): applicant column falls back to nameOf instead of user-{id}"
```

---

### Task 11 — MyRecords 真分页(依赖后端 /biz/records 支持 page/pageSize)
**Files:** `/home/karl/Working/TianXing/OA/oa-web/src/pages/flow/MyRecords.vue`(前端);**后端协调依赖:** `/home/karl/Working/TianXing/OA/oa-server/crates/oa-web/src/biz_leave.rs` 的 records handler(`RecordListQuery` + `list_records`)。

**后端现状(已确认):** `/biz/records`(连同 `/biz/leaves`、`/biz/expenses`、`/biz/overtimes`)的 Query 只有 `scope`/`processKey`/`limit`,返回裸 `Vec<...>`(非 `PageResult`),写死 `LIMIT ?`(默认 50 clamp 1..500),**不支持 page/pageSize、不返回 total**。故"前端接真分页"必须先由后端补 `page/pageSize` + 返回 `PageResult{records,total,...}`。这是 backend 分片协调项,前端步骤在后端落地后执行。

- [ ] **Step 1 (后端协调前置 — 交 backend 子任务):** 在 `biz_leave.rs` 的 `RecordListQuery` 增 `page: Option<i64>` / `page_size: Option<i64>`(camelCase `pageSize`);`list_records` 改为:有 `page`/`pageSize` 时走 `LIMIT ? OFFSET ?` 并额外 `SELECT COUNT(*)` 求 total,返回 `ApiResponse<PageResult<GenericRow>>`(沿用 `oa_common` 的 `PageResult`,字段 `records`/`total`/`page`/`pageSize`);无 page 参数时保持旧 `limit` 行为向后兼容(避免破坏其它调用)。这一步若由本前端任务的 backend 协作方完成则等其合并;**未合并前 Step 2-4 不动 MyRecords**。
期望:`GET /biz/records?scope=mine&page=1&pageSize=20` 返回 `{records:[...], total:N, page:1, pageSize:20}`。

- [ ] **Step 2 (前端 — 后端就绪后):** MyRecords.vue 加分页状态。`const processKey = ref('')` 之后加:
```ts
const page     = ref(1)
const pageSize = ref(20)
const total    = ref(0)
```
期望:三个分页 ref 就位。

- [ ] **Step 3 (前端):** `load()` 改为带 page/pageSize 且读 `PageResult`。当前(第 193-205 行)的 `rows.value = await http.get<any, GenericRow[]>('/biz/records', { params: { scope, processKey, limit: 200 } })` 改为:
```ts
    const res = await http.get<any, { records: GenericRow[]; total: number }>('/biz/records', {
      params: {
        scope: scope.value,
        processKey: processKey.value || undefined,
        page: page.value,
        pageSize: pageSize.value,
      },
    })
    rows.value = res.records || []
    total.value = res.total || 0
    preload(rows.value.map(r => r.applicantId).filter((x): x is number => x != null))
```
并新增切流程/scope 时回到第 1 页的处理:把 `el-select`/`el-radio-group` 的 `@change="load"` 改为 `@change="onFilterChange"`,并加:
```ts
function onFilterChange() { page.value = 1; load() }
```
期望:`load` 读 `res.records`/`res.total`,过滤变更回到第 1 页。

- [ ] **Step 4 (前端):** 模板表格 `</el-table>` 之后(第 143 行后、`</div>` 之前)加分页条:
```vue
        <el-pagination
          v-model:current-page="page"
          v-model:page-size="pageSize"
          :total="total"
          :page-sizes="[10, 20, 50, 100]"
          layout="total, sizes, prev, pager, next"
          background
          class="pager"
          @current-change="load"
          @size-change="onSizeChange"
        />
```
script 加:
```ts
function onSizeChange() { page.value = 1; load() }
```
`<style>` 里加 `.pager { margin-top: $sp-3; display: flex; justify-content: flex-end; }`。
期望:列表底部出现 el-pagination,翻页/改每页大小触发真分页请求。

- [ ] **Step 5 (验证 + 提交):**
```bash
cd /home/karl/Working/TianXing/OA/oa-web && pnpm build 2>&1 | tail -20
```
期望:0 类型错、build 成功;运行期 `/biz/records` 返回 total 且翻页生效。提交(后端若同 PR 则一并 add 后端文件 + touch oa-infra 不涉及迁移故无需):
```bash
cd /home/karl/Working/TianXing/OA && git add oa-web/src/pages/flow/MyRecords.vue && git commit -m "feat(flow-web): real pagination for MyRecords backed by /biz/records page/pageSize"
```

**⚠ 决策点(需 backend 分片协调确认):** 若 backend 决定**不**给 `/biz/records` 加分页(维持裸数组 + limit),则 Step 2-4 不做,改为保守方案:前端把 `limit: 200` 提为可配 + 加前端伪分页(对已拉取的 ≤200 条做 client-side slice)。但 spec 明确"支持则前端接真分页",而后端现状不支持,故**首选是推动后端补 page/pageSize**(本任务 Step 1)。本前端任务的产出以"后端补齐后接真分页"为准;在后端未合并前,MyRecords 维持现状(不引入半成品)。

---

## 交付与协调要点(汇总)
- **Task 7-10 自包含、可立即执行并各自 `pnpm build` + 提交**(commit message 已给出,Conventional Commits)。
- **Task 11 有后端依赖**:`/biz/records`(`/home/karl/Working/TianXing/OA/oa-server/crates/oa-web/src/biz_leave.rs`)现仅支持 `limit`、返回裸 `Vec`,**真分页须后端先补 `page/pageSize` + 返回 `PageResult{records,total}`**(已在 Task 5 Step 1 写明)。前端步骤 2-4 在后端就绪后执行。
- **smoke 断言不在本前端任务范围**(由统一契约里的 smoke 任务负责),但本包改动会影响:① `GET /org/users/names` 返回不含 `username`(H-2,Task 9);② `startInstance` 不再带 cc 字段(Task 7)。这两点 smoke 需对齐。
- **跨文件一致性已核查**:`org.ts` 中 `PositionUser`/`RoleUserDTO` 等含 `username` 的类型与 `UserName` 不同,Task 9 仅动 `UserName`,不波及它们(Task 9 Step 4 grep 复核)。

## 阶段C — smoke 断言

放 smoke 全部(Task 12-17)。新增 13 项断言(Task12=3 + Task13=2 + Task14=1 + Task15=3 + Task16=4),基线 359 → 372(以 `./scripts/oa-dev.sh smoke` 实际 PASS 数为准回填)。断言助手 `_pass/_fail/_eq/_contains`,admin token `$TOKEN`/`${AUTH_H[@]}`;第二用户用 seed 演示用户 **zhangsan(id=3),密码 `Demo@123456`**(IDOR 越权测试)。README 自引用计数串共 6 处 + smoke 内 1 处(oa-dev.sh:1291)须同步,MySQL 的 `245/245` 不动。

### Task 12: 补 GET /org/users/names 断言(返回数组 + 不含 username,验 H-2)

**Files:** `/home/karl/Working/TianXing/OA/scripts/oa-dev.sh`

- [ ] **Step 1:** 在 9.6 段(部门移动还原,约 line 565 `_pass "部门已还原（1051 → 105）"` 之后、`# ─── 9.7 W4 流程引擎 MVP ───` 之前)插入以下断言块。`/org/users/names` 是 GET，复用已有 `${AUTH_H[@]}`(admin token)。ids 用 seed 必存在的 1(admin)、3(zhangsan)、4(lisi)。期望:`data` 为数组、含 nickname/realRame 不含 username。

```bash
  # ─── 9.6.1 批量用户姓名（spec C2 / H-2：去 username 字段）───
  echo ""
  echo "── 9.6.1 GET /org/users/names：批量姓名（不含 username）──"
  NAMES=$(curl -fsS "${AUTH_H[@]}" "http://127.0.0.1:$RUST_PORT/api/v1/org/users/names?ids=1,3,4")
  NAMES_N=$(echo "$NAMES" | python3 -c 'import sys,json;d=json.load(sys.stdin)["data"];print(len(d) if isinstance(d,list) else -1)' 2>/dev/null)
  if [[ "$NAMES_N" -ge 3 ]]; then _pass "/org/users/names 返回数组（$NAMES_N 条）"; else _fail "/org/users/names 非数组或不足：$NAMES"; fi
  _contains "$NAMES" '"nickname"' "/org/users/names 含 nickname 字段"
  if echo "$NAMES" | grep -q '"username"'; then
    _fail "H-2：/org/users/names 不应再返回 username 字段"
  else
    _pass "H-2：/org/users/names 已去掉 username 字段"
  fi
```

- [ ] **Step 2:** 期望输出(运行 `./scripts/oa-dev.sh smoke` 该段)：

```
── 9.6.1 GET /org/users/names：批量姓名（不含 username）──
  ✅ /org/users/names 返回数组（3 条）
  ✅ /org/users/names 含 nickname 字段
  ✅ H-2：/org/users/names 已去掉 username 字段
```

新增 **3** 项断言。

---

### Task 13: 补 /flow/cc + /flow/cc/unread-count 断言(空数组 ok + count 字段)

**Files:** `/home/karl/Working/TianXing/OA/scripts/oa-dev.sh`

- [ ] **Step 1:** 在 9.8 段末尾(我发起的 / Outbox 断言之后,约 line 727 `_contains "$OUTBOX" '"flow.started"' ...` 之后、`# ─── 9.9 W5 ...` 之前)插入以下断言块。`/flow/cc` 与 `/flow/cc/unread-count` 是 GET，需 admin token。即使没有抄送数据，空数组与 `{count:0}` 也算通过。

```bash
  # ─── 9.8.1 节点办结抄送：抄送列表 + 未读数（spec#1/#2）───
  echo ""
  echo "── 9.8.1 /flow/cc 抄送列表 + /flow/cc/unread-count 未读数 ──"
  CC_LIST=$(curl -fsS "${AUTH_H[@]}" "http://127.0.0.1:$RUST_PORT/api/v1/flow/cc")
  CC_OK=$(echo "$CC_LIST" | python3 -c 'import sys,json;d=json.load(sys.stdin)["data"];print(1 if isinstance(d,list) else 0)' 2>/dev/null)
  if [[ "$CC_OK" == "1" ]]; then _pass "/flow/cc 返回数组（空数组亦 OK）"; else _fail "/flow/cc 非数组：$CC_LIST"; fi
  CC_UNREAD=$(curl -fsS "${AUTH_H[@]}" "http://127.0.0.1:$RUST_PORT/api/v1/flow/cc/unread-count")
  CC_CNT=$(echo "$CC_UNREAD" | python3 -c 'import sys,json;print(json.load(sys.stdin)["data"]["count"])' 2>/dev/null)
  if [[ "$CC_CNT" =~ ^[0-9]+$ ]]; then _pass "/flow/cc/unread-count 返回 count=$CC_CNT"; else _fail "/flow/cc/unread-count 缺 count：$CC_UNREAD"; fi
```

注意:`/cc/unread-count` 返回结构由 `cc_unread_count` handler 决定。负责该端点的 spec#1 实现约定为 `data:{count:N}`;若实际返回顶层 `data:N`(裸整数)，把 `["data"]["count"]` 改为 `["data"]`、断言文案同步。**实现确定后以真实结构为准。**

- [ ] **Step 2:** 期望输出:

```
── 9.8.1 /flow/cc 抄送列表 + /flow/cc/unread-count 未读数 ──
  ✅ /flow/cc 返回数组（空数组亦 OK）
  ✅ /flow/cc/unread-count 返回 count=0
```

新增 **2** 项断言。

---

### Task 14: 补 /flow/instances/:id/comments 断言(返回数组)

**Files:** `/home/karl/Working/TianXing/OA/scripts/oa-dev.sh`

- [ ] **Step 1:** 在 9.7 段实例详情断言之后(约 line 623,`_contains "$DETAIL" '"processKey":"leave"' ...` 与紧跟的 `fi` 之后)、`# ─── 9.8 ...` 之前插入。复用已发起实例的 `$INST_ID`(admin 是发起人,IDOR 校验放行)。comments 端点返回 `data` 为数组(可能空)。

```bash
  # ─── 9.7.1 实例评论：/flow/instances/:id/comments（spec#2）───
  if [[ -n "$INST_ID" ]]; then
    echo ""
    echo "── 9.7.1 /flow/instances/:id/comments 评论列表 ──"
    CMTS=$(curl -fsS "${AUTH_H[@]}" "http://127.0.0.1:$RUST_PORT/api/v1/flow/instances/$INST_ID/comments")
    CMT_OK=$(echo "$CMTS" | python3 -c 'import sys,json;d=json.load(sys.stdin)["data"];print(1 if isinstance(d,list) else 0)' 2>/dev/null)
    if [[ "$CMT_OK" == "1" ]]; then _pass "/instances/$INST_ID/comments 返回数组"; else _fail "comments 非数组：$CMTS"; fi
  fi
```

注意:`$INST_ID` 的 leave 实例在 9.7 中已被 admin approve(走 supervisor 1 天分支多半已办结),admin 作为发起人(startUserId==admin)仍满足 IDOR `ensure_instance_readable` 的发起人条件 → 放行。若该实例 approve 后 Flowable 转入 history、`get_instance` 详情拉不到 startUserId,IDOR helper 内部应回退到 history 受理人判定(admin 也是受理人)。**两条件任一满足即放行,断言稳。**

- [ ] **Step 2:** 期望输出:

```
── 9.7.1 /flow/instances/:id/comments 评论列表 ──
  ✅ /instances/<id>/comments 返回数组
```

新增 **1** 项断言。

---

### Task 15: 补 /flow/drafts 带 wizardModel 存返断言(create→get 回吐)

**Files:** `/home/karl/Working/TianXing/OA/scripts/oa-dev.sh`

- [ ] **Step 1:** 现有草稿 CRUD 在 9.9 段(line 747-767),已建 `smoke-draft` 草稿但**未带 wizardModel**。在该草稿创建块之后、删除草稿(`DEL_D=...` line 766)之前插入"带 wizardModel 建一个新草稿 → GET 回吐 wizardModel"。DTO 字段是 camelCase `wizardModel`(serde rename_all),GET `/flow/drafts/:id` 走 `get_draft`。

```bash
  # 带 wizardModel 的草稿：create → get 回吐（spec#1 向导模型持久化）
  WIZ_JSON='{"nodes":[{"id":"n1","type":"approval"}],"version":1}'
  CREATE_W=$(curl -fsS -X POST "${AUTH_H[@]}" -H 'Content-Type: application/json' \
    -d "{\"processKey\":\"smoke-wiz\",\"name\":\"smoke 向导草稿\",\"bpmnXml\":$(python3 -c "import json,sys;print(json.dumps(sys.argv[1]))" "$DRAFT_XML"),\"wizardModel\":$(python3 -c "import json,sys;print(json.dumps(sys.argv[1]))" "$WIZ_JSON")}" \
    "http://127.0.0.1:$RUST_PORT/api/v1/flow/drafts")
  WIZ_ID=$(echo "$CREATE_W" | python3 -c 'import sys,json;print(json.load(sys.stdin)["data"])' 2>/dev/null)
  if [[ -n "$WIZ_ID" && "$WIZ_ID" =~ ^[0-9]+$ ]]; then _pass "创建带 wizardModel 的草稿 OK (id=$WIZ_ID)"; else _fail "创建向导草稿失败：$CREATE_W"; fi
  GET_W=$(curl -fsS "${AUTH_H[@]}" "http://127.0.0.1:$RUST_PORT/api/v1/flow/drafts/$WIZ_ID")
  _contains "$GET_W" '"wizardModel"' "草稿详情含 wizardModel 字段"
  _contains "$GET_W" '\\"type\\":\\"approval\\"' "wizardModel 内容原样回吐（type=approval）"
  curl -fsS -X DELETE "${AUTH_H[@]}" "http://127.0.0.1:$RUST_PORT/api/v1/flow/drafts/$WIZ_ID" > /dev/null
```

注意:wizardModel 在 DB 以 TEXT 字符串存(`wizard_model TEXT`),GET 回包里它是被转义的 JSON 字符串,故内层引号是 `\"`,grep 模式需写 `\\"type\\":\\"approval\\"`(在 here-string 里匹配字面 `\"type\":\"approval\"`)。若 handler 改为以对象(非字符串)回吐,则改回 `'"type":"approval"'`。**以实现回包实际转义为准,运行一次看 `$GET_W` 确认。**

- [ ] **Step 2:** 期望输出:

```
  ✅ 创建带 wizardModel 的草稿 OK (id=<n>)
  ✅ 草稿详情含 wizardModel 字段
  ✅ wizardModel 内容原样回吐（type=approval）
```

新增 **3** 项断言。

---

### Task 16: 补 IDOR 越权被拒断言(第二用户访问 admin 的实例详情应 Forbidden)

**Files:** `/home/karl/Working/TianXing/OA/scripts/oa-dev.sh`

- [ ] **Step 1:** 在 Task 14 的 9.7.1 comments 块之后(同样 `if [[ -n "$INST_ID" ]]` 范围外,紧跟其后)、`# ─── 9.8 ...` 之前插入 IDOR 断言块。用 seed 演示用户 **zhangsan(id=3,密码 `Demo@123456`)** 登录拿第二 token,访问 admin 发起的 `$INST_ID` 详情应被拒。zhangsan 既非发起人(admin)、也未参与该 1 天 leave(走 supervisor 自审,无 zhangsan 受理)、也非被抄送人 → `ensure_instance_readable` 抛 `Forbidden`。按本仓 HTTP 约定 `Forbidden→403`,断言取 HTTP 状态码 403。

```bash
  # ─── 9.8.0 读端 IDOR 数据范围：第二用户访问他人实例应被拒（spec#2）───
  if [[ -n "$INST_ID" ]]; then
    echo ""
    echo "── 9.8.0 IDOR：非发起/非参与/非抄送 用户访问他人实例详情应被拒 ──"
    # zhangsan(id=3) 是 seed 演示用户，密码 Demo@123456，仅 employee，不参与 admin 的 1 天 leave
    Z_LOGIN=$(curl -fsS -X POST -H 'Content-Type: application/json' \
      -d '{"username":"zhangsan","password":"Demo@123456"}' \
      "http://127.0.0.1:$RUST_PORT/api/v1/auth/login")
    Z_TOK=$(echo "$Z_LOGIN" | python3 -c 'import sys,json;print(json.load(sys.stdin)["data"]["accessToken"])' 2>/dev/null)
    if [[ -n "$Z_TOK" && ${#Z_TOK} -gt 80 ]]; then
      _pass "第二用户 zhangsan 登录成功（用于 IDOR 测试）"
      # 详情：zhangsan 访问 admin 的实例 → Forbidden(403)
      IDOR_CODE=$(curl -s -o /dev/null -w '%{http_code}' -H "Authorization: Bearer $Z_TOK" \
        "http://127.0.0.1:$RUST_PORT/api/v1/flow/instances/$INST_ID")
      _eq "$IDOR_CODE" "403" "IDOR：zhangsan 访问 admin 实例详情被拒（403）"
      # history 同样受 IDOR 拦截
      IDOR_HIST=$(curl -s -o /dev/null -w '%{http_code}' -H "Authorization: Bearer $Z_TOK" \
        "http://127.0.0.1:$RUST_PORT/api/v1/flow/instances/$INST_ID/history")
      _eq "$IDOR_HIST" "403" "IDOR：zhangsan 访问 admin 实例 history 被拒（403）"
      # 反证：admin（发起人/hasPerm('*') 短路）访问同实例应放行（非 403）
      ADMIN_CODE=$(curl -s -o /dev/null -w '%{http_code}' "${AUTH_H[@]}" \
        "http://127.0.0.1:$RUST_PORT/api/v1/flow/instances/$INST_ID")
      if [[ "$ADMIN_CODE" != "403" ]]; then _pass "IDOR 反证：admin 访问同实例放行（HTTP $ADMIN_CODE，非 403）"; else _fail "admin 被误拦截（403）"; fi
    else
      _fail "第二用户 zhangsan 登录失败，无法做 IDOR 断言：$Z_LOGIN"
    fi
  fi
```

注意三点:
1. **状态码** — `ensure_instance_readable` 抛 `AppError::Forbidden`,本仓约定 `Forbidden→403`(见 CLAUDE.md HTTP 状态约定)。若实现改为返回 200+业务码 3xxx,则断言改用 body 解析 `code!=0`(`_contains "$IDOR_BODY" '"code":3' ...`)。**以 IDOR helper 实际抛错类型为准。**
2. **admin 短路** — 决策2 加了 `hasPerm('*')` 短路,admin 是超管必放行,故反证用 `!= 403`(可能 200,也可能 404 若实例已 history 化但仍读得到详情)。
3. **依赖顺序** — 此块必须在 9.7 发起 `$INST_ID` 之后;放在 9.8.0 位置(9.7 之后、9.8 之前)即满足。zhangsan 登录会因 argon2 校验耗时(约数百 ms~数秒),可接受。

- [ ] **Step 2:** 期望输出:

```
── 9.8.0 IDOR：非发起/非参与/非抄送 用户访问他人实例详情应被拒 ──
  ✅ 第二用户 zhangsan 登录成功（用于 IDOR 测试）
  ✅ IDOR：zhangsan 访问 admin 实例详情被拒（403）
  ✅ IDOR：zhangsan 访问 admin 实例 history 被拒（403）
  ✅ IDOR 反证：admin 访问同实例放行（HTTP 200，非 403）
```

新增 **4** 项断言。

---

### Task 17: 同步计数 — 累加并改 README + smoke 自引用断言(脆,务必同步)

**Files:** `/home/karl/Working/TianXing/OA/scripts/oa-dev.sh`、`/home/karl/Working/TianXing/OA/README.md`

新增断言合计:Task12=3 + Task13=2 + Task14=1 + Task15=3 + Task16=4 = **13**。基线 359 → 新基线 **372**。

> 注意:本仓另有并行任务(spec#1/#2 的 Cc 页、节点抄送等)可能也在动 smoke 计数。**合并前必须以 `./scripts/oa-dev.sh smoke` 末尾 `PASS:` 实际输出为准回填**,不要盲信 372;若并行任务先落地把基线推到别的数,则用"实际 PASS 数"替换下面所有 372 出现处。

- [ ] **Step 1:** 改 smoke 里的 README 自引用断言(oa-dev.sh line 1291):
  - old: `_contains "$(cat $ROOT/README.md)" "359/0"                    "README 已更新到 359/0"`
  - new: `_contains "$(cat $ROOT/README.md)" "372/0"                    "README 已更新到 372/0"`

- [ ] **Step 2:** 同步 README.md 全部 `359` 自引用串(共 6 处,逐一改成 `372`):
  - line 4: `（359/0 smoke 全过 ...` → `（372/0 smoke 全过 ...`
  - line 6: `badge/smoke-359%2F0-brightgreen` → `badge/smoke-372%2F0-brightgreen`
  - line 52: `# 端到端冒烟（359 项断言）` → `（372 项断言）`
  - line 131: `## 📊 smoke 概览（359 项）` → `（372 项）`
  - line 153: `当前 **359/0**，见` → `当前 **372/0**，见`
  - line 217: `所有 PR 必须 smoke 359/0` → `smoke 372/0`
  - (line 164 的 `245/245` 是 MySQL 真机历史口径,**不要动**)

  用以下命令一次性替换并核对(替换后人工 review,确保没误伤 245):

```bash
sed -i 's#359/0#372/0#g; s#359%2F0#372%2F0#g; s#（359 项#（372 项#g; s#\*\*359/0\*\*#**372/0**#g' /home/karl/Working/TianXing/OA/README.md
grep -n "359\|372" /home/karl/Working/TianXing/OA/README.md
```

期望 grep 输出:不再有任何 `359`,出现 6 处 `372`(line 4/6/52/131/153/217),`245/245` 原样保留。

- [ ] **Step 3:** 全量验证:`./scripts/oa-dev.sh restart && ./scripts/oa-dev.sh smoke`,末尾应为:

```
  PASS: 372
  FAIL: 0   🎉 全部通过
```

若 PASS≠372,以实际数回填 Step1/Step2 的所有目标串(README 6 处 + smoke 断言 1 处),三处口径必须完全一致,否则"README 含 372/0"那条自引用断言自身会 FAIL(脆点,反复确认)。

---

## 关键事实(供实现/校验)
- 断言助手:`_pass/_fail`(累加 `PASS_N/FAIL_N`)、`_eq a b msg`、`_contains haystack needle msg`(grep -q,here-string)、`_contains_f`(fixed-string)。admin token 在 `$TOKEN`,数组形式 `${AUTH_H[@]}`(已含 `-H "Authorization: Bearer $TOKEN"`)。
- 第二用户:seed 演示用户 **zhangsan(id=3)/lisi(id=4)/wangwu(id=5)/zhaoliu(6)/qianqi(7)**,密码统一 **`Demo@123456`**(`crates/oa-system/src/seed.rs`);admin=id1。smoke 既有逻辑已默认 zhangsan=id3。
- 路由确认(已核对源码):`GET /org/users/names`(handler.rs:64)、`GET /flow/cc`、`GET /flow/cc/unread-count`、`GET /flow/instances/:id/comments`、`GET /flow/instances/:id/history`、`GET /flow/instances/:id`、`GET /flow/drafts/:id`(get_draft)均存在。
- 草稿 DTO `rename_all="camelCase"`,JSON 字段为 `wizardModel`/`bpmnXml`/`processKey`;`wizard_model` 列为 TEXT(可空)。
- 现有 README 自引用计数串共 **6 处** + smoke 内 **1 处**(line 1291),全部要同步;MySQL 的 `245/245`(line 164)不动。
- 全局风险:`/cc/unread-count` 的 `count` 包裹层级、wizardModel 回吐是否转义字符串、IDOR 是 403 还是 200+业务码 —— 三处取值已在对应 Task 标注"以实现实际回包为准",落地后跑一次真实输出核对再定稿。

---

## 执行建议

- **先做阶段A(后端)**:移除发起时抄送 + 方案A节点办结抄送(Java CcResolver→事件→Rust outbox 写 flow_cc) + IDOR `ensure_instance_readable` + H-2 去 username 一起做完,改完 `restart`。注意 Task 1 与 Task 4 同改 `oa-flow-proxy/src/lib.rs`,先做 Task 1 提交、再做 Task 4(行号会下移,按删除后内容定位 handler)。
- **再做阶段B(前端)**:Apply.vue 去抄送与方案A配套(对应阶段A移除 start cc);`UserName` 去 username 与后端 H-2 配套(对应阶段A `UserNameDTO` 去 username)。Task 11(MyRecords 真分页)等后端 `/biz/records` 补 page/pageSize 后再接。
- **最后做阶段C(smoke)**:补 spec#1/#2 端点断言 + IDOR 越权断言,据实际 PASS 数同步 README 6 处 + oa-dev.sh:1291 自引用串。
- **全部后端到端验证**:节点办结 → 被抄送人可见(flow_cc 写入 + /flow/cc 列出);IDOR 第二用户(zhangsan)越权访问他人实例被拒(403);smoke 不回归(末行 `<N>/0` 全过,新计数与 README 自引用一致)。
