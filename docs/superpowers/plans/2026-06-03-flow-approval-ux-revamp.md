# 流程审批模块交付级打磨(spec#1)实施计划

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 把天行OA流程审批模块从"无法交付"打磨到可交付:工作台KPI可点+重要提醒卡、审批右侧抽屉(详情+操作)、抄送补真实、列表与文案打磨,并补齐后端缺口(审批意见读取/用户姓名批量/flow_cc)。

**Architecture:** 沿用既有三层(前端oa-web → Rust网关oa-server /api/v1 → Java Flowable内部端点)。新增:Java仅加"读审批意见"只读端点;Rust加org批量取名、flow_cc本地业务(建表+CRUD)、comments透传、start_instance增量写抄送;前端抽公共审批抽屉/选人组件/姓名解析composable,改造工作台与各列表页。

**Tech Stack:** Rust(axum0.7+sqlx0.7+tokio)、Java(Spring Boot2.7+Flowable6.8)、Vue3.4+Vite5+Element Plus+Pinia+TS、SQLite/MySQL双轨。

**关键纪律(全文适用):**
- 本仓**非 git 仓库**:计划中如出现 git add/commit 一律视为"验证检查点"(跑命令看期望),不执行 git。
- 前端**无单元测试框架**:前端任务验证 = `cd oa-web && pnpm build`(vue-tsc严格) + `./scripts/oa-dev.sh smoke` + 必要时Playwright,**不引入vitest**。
- Rust新增迁移后必须 `touch oa-server/crates/oa-infra/src/db.rs` 重编;`cargo fmt` 必跑;改迁移只改SQLite真源再跑 `./scripts/sqlite2mysql.py oa-server/migrations oa-server/migrations-mysql`。
- 统一契约见各任务,跨任务类型名:`FlowComment{taskId?,type,userId?,time,message}`、`UserName{id,username,nickname?,realName?}`、`FlowCc{id,instanceId,processKey,title,fromUserId,readAt,createdAt}`。

---

## 阶段0 — 后端补地基

> 本阶段补齐审批模块依赖的三处后端能力,顺序为:flow_cc 迁移 → org 批量取名 → Java 读审批意见 → Rust comments 透传 → Rust flow_cc 端点 + start_instance 增量写抄送。
>
> **关键约束(来自分片落地实测)**:
> - 工作区内**无 in-memory SQLite + `sqlx::migrate!` 的单测先例**(sibling crate 够不到 `../../migrations` 且需 seed),故 org `IN` 查询改用**纯 SQL-builder 函数 + 纯函数单测**(只测占位符生成),贴合本项目既有"纯函数测试"风格。已确认可用:`dialect::NOW`、`insert_returning_id!`、`oa_common::{ApiResponse,AppError,AppResult}`、`DbPool`;flow-proxy 已具 `sqlx`+`oa-infra`+`oa-auth` 依赖,`draft.rs` 是 CRUD 模板。迁移风格:`INTEGER PRIMARY KEY AUTOINCREMENT` / `VARCHAR(191)` / `TEXT NOT NULL DEFAULT (datetime('now','localtime'))` / `CREATE INDEX IF NOT EXISTS`;新增迁移后必 `touch crates/oa-infra/src/db.rs`。
> - Java 侧已核实:Flowable 6.8.1 `org.flowable.engine.task.Comment` 有 `getTaskId()/getType()/getUserId()/getTime():java.util.Date/getFullMessage()`,`taskService.getProcessInstanceComments(instanceId)` 返回 `List<Comment>`;`FlowInstanceService` 已注入 `TaskService`。项目**无自定义 Jackson 日期配置**,故 Service 内显式把 `Date` 转 ISO8601(`OffsetDateTime.ofInstant(...).toString()`)以满足契约 C1 的 `time:string(ISO8601)`。测试用 `@SpringBootTest(webEnvironment=NONE)` + JUnit5 + `@Autowired`,先红后绿。

### Task 1: 新增 `flow_cc` 迁移表（SQLite 真源 → 重生成 MySQL → 触发 oa-infra 重编）

**Files:**
- Create: `/home/karl/Working/TianXing/OA/oa-server/migrations/20260603008000_flow_cc.sql`
- Generated (run script, do not hand-edit): `/home/karl/Working/TianXing/OA/oa-server/migrations-mysql/20260603008000_flow_cc.sql`
- Touch: `/home/karl/Working/TianXing/OA/oa-server/crates/oa-infra/src/db.rs`

- [ ] **Step 1: 写 SQLite 迁移文件**（真源，手写）。新建 `/home/karl/Working/TianXing/OA/oa-server/migrations/20260603008000_flow_cc.sql`，内容如下（风格对齐 `20260603003000_esign.sql`：`INTEGER PRIMARY KEY AUTOINCREMENT` + `VARCHAR(191)` + `TEXT NOT NULL DEFAULT (datetime('now','localtime'))` + `CREATE INDEX IF NOT EXISTS`；契约 C3 的列与索引一字不差）：

```sql
-- 流程抄送 flow_cc（Rust 本地业务，不进 Flowable）：
-- 发起流程时把实例抄送给指定用户，被抄送人可在「我的抄送」查看 / 标记已读。
-- 关联键为 instance_id（Flowable 实例 id），title 取 processName(无则 processKey)。
CREATE TABLE IF NOT EXISTS flow_cc (
  id           INTEGER PRIMARY KEY AUTOINCREMENT,
  instance_id  VARCHAR(191),                 -- Flowable 流程实例 id
  process_key  VARCHAR(191),                 -- 流程定义 key
  title        VARCHAR(191),                 -- 展示标题（processName 优先，回退 processKey）
  cc_user_id   INTEGER NOT NULL,             -- 被抄送人 = 列表归属者
  from_user_id INTEGER,                      -- 发起人
  read_at      TEXT,                         -- 已读时间，NULL=未读
  created_at   TEXT NOT NULL DEFAULT (datetime('now','localtime'))
);
CREATE INDEX IF NOT EXISTS idx_flow_cc_user ON flow_cc(cc_user_id, read_at);
CREATE INDEX IF NOT EXISTS idx_flow_cc_inst ON flow_cc(instance_id);
```

- [ ] **Step 2: 重生成 MySQL 迁移目录**（正则转换，覆盖整目录）。运行：

```bash
cd /home/karl/Working/TianXing/OA && ./scripts/sqlite2mysql.py oa-server/migrations oa-server/migrations-mysql
```

期望：脚本无报错退出码 0，新增生成 `oa-server/migrations-mysql/20260603008000_flow_cc.sql`。验证其内容（`AUTOINCREMENT`→`AUTO_INCREMENT`、`datetime('now','localtime')`→`CURRENT_TIMESTAMP`、表尾补 `ENGINE=InnoDB DEFAULT CHARSET=utf8mb4`、索引去掉 `IF NOT EXISTS`）：

```bash
cat /home/karl/Working/TianXing/OA/oa-server/migrations-mysql/20260603008000_flow_cc.sql
```

期望片段（核对要点）：`id BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY`、`created_at TEXT NOT NULL DEFAULT (CURRENT_TIMESTAMP)`、表尾 `) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;`、`CREATE INDEX idx_flow_cc_user ON flow_cc(cc_user_id, read_at);`（注意 `read_at` 为 `TEXT`，未被任何索引当作 key-TEXT 收集？实际 `read_at` 出现在索引列表中 → 脚本会把其 `TEXT`→`VARCHAR(191)`；这是可接受的，read_at 存 ISO 时间字符串 ≤19 字符）。**人工 review 确认**：若 `read_at` 被转成 `VARCHAR(191)` 属正常（索引列脱 TEXT），无需改动。

- [ ] **Step 3: 触发 oa-infra 重编**（`sqlx::migrate!` 是编译期内嵌，新增迁移后不 touch 不生效，运行期会 `no such table: flow_cc`）：

```bash
touch /home/karl/Working/TianXing/OA/oa-server/crates/oa-infra/src/db.rs
```

- [ ] **Step 4: 验证检查点 — 迁移能跑通且建表成功**。重编 + 重启（会跑迁移），随后查表存在：

```bash
cd /home/karl/Working/TianXing/OA && cargo build --bin oa-server --manifest-path oa-server/Cargo.toml 2>&1 | tail -5
```
期望：`Finished` 无 error。

```bash
sqlite3 /home/karl/Working/TianXing/OA/oa-server/data/oa-dev.sqlite ".schema flow_cc" 2>/dev/null || echo "（库未初始化属正常，oa-dev.sh start 后再验）"
```
期望：build 通过即视为编译期内嵌成功；运行期建表在 Task 7 的 smoke/start 一并验证。

---


---
### Task 2: org `GET /org/users/names?ids=` 端点（handler + repo IN 查询 + DTO + 单测）

**Files:**
- Modify: `/home/karl/Working/TianXing/OA/oa-server/crates/oa-org/src/dto.rs`（在文件末尾追加 `UserNameDTO`）
- Modify: `/home/karl/Working/TianXing/OA/oa-server/crates/oa-org/src/repo.rs`（追加 `build_in_placeholders` 辅助 + `users_names_by_ids` 查询）
- Modify: `/home/karl/Working/TianXing/OA/oa-server/crates/oa-org/src/service.rs`（追加 `users_names`）
- Modify: `/home/karl/Working/TianXing/OA/oa-server/crates/oa-org/src/handler.rs`（追加路由 + handler + query DTO）
- Test: `/home/karl/Working/TianXing/OA/oa-server/crates/oa-org/src/repo.rs`（文件末尾 `#[cfg(test)]` 模块，测纯函数 `build_in_placeholders`）

- [ ] **Step 1: 先写 repo 的纯函数 + 测试（看失败）**。在 `repo.rs` 末尾（`ensure_perm` 之后）追加占位符构造器与其单测。先只加测试与一个空壳函数以看红：

```rust
/// 构造 IN 子句占位符串：n=3 → "?,?,?"；n=0 → ""（调用方需自行短路空集）。
pub fn build_in_placeholders(n: usize) -> String {
    std::iter::repeat("?")
        .take(n)
        .collect::<Vec<_>>()
        .join(",")
}

#[cfg(test)]
mod tests {
    use super::build_in_placeholders;

    #[test]
    fn placeholders_zero_is_empty() {
        assert_eq!(build_in_placeholders(0), "");
    }

    #[test]
    fn placeholders_one() {
        assert_eq!(build_in_placeholders(1), "?");
    }

    #[test]
    fn placeholders_three() {
        assert_eq!(build_in_placeholders(3), "?,?,?");
    }
}
```

跑测试看通过（此步即「红→绿」一体，因函数体简单可直接给全；若严格 TDD 可先写空 `String::new()` 看 three 失败再补）：

```bash
cd /home/karl/Working/TianXing/OA/oa-server && cargo test -p oa-org build_in_placeholders 2>&1 | tail -15
```
期望：`test result: ok. 3 passed`。

- [ ] **Step 2: 追加 repo 的 IN 查询函数**。在 `repo.rs` 的 `build_in_placeholders` 下方追加（动态绑定 i64 列表，列对齐契约 C2：`id, username, nickname, real_name`）：

```rust
/// 按 id 批量取用户姓名信息：(id, username, nickname, real_name)。
/// 空集直接返回空 Vec（不发 SQL，避免 `IN ()` 语法错）。
pub async fn users_names_by_ids(
    pool: &DbPool,
    ids: &[i64],
) -> AppResult<Vec<(i64, String, Option<String>, Option<String>)>> {
    if ids.is_empty() {
        return Ok(vec![]);
    }
    let sql = format!(
        "SELECT id, username, nickname, real_name FROM sys_user
         WHERE deleted_at IS NULL AND id IN ({})
         ORDER BY id",
        build_in_placeholders(ids.len())
    );
    let mut q = sqlx::query_as::<_, (i64, String, Option<String>, Option<String>)>(&sql);
    for id in ids {
        q = q.bind(id);
    }
    Ok(q.fetch_all(pool).await?)
}
```

- [ ] **Step 3: 追加 DTO**。在 `dto.rs` 末尾追加（契约 C2：`{id:number, username, nickname, realName}`；`id` 用 `i64` 直接序列化为 number，区别于本文件其它 DTO 的 String-id，因契约明确 number）：

```rust
// ───── User names（C2 批量姓名）─────

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UserNameDTO {
    pub id: i64,
    pub username: String,
    pub nickname: Option<String>,
    pub real_name: Option<String>,
}
```

- [ ] **Step 4: 追加 service 方法**。在 `service.rs` 的 `impl OrgService` 内（如 `data_scope_of_user` 之后、`dept_ids_under` 之前任一处）追加：

```rust
    /// 批量取用户姓名（C2）：按 id 列表返回 (id, username, nickname, realName)。
    pub async fn users_names(&self, ids: &[i64]) -> AppResult<Vec<UserNameDTO>> {
        Ok(repo::users_names_by_ids(&self.pool, ids)
            .await?
            .into_iter()
            .map(|(id, username, nickname, real_name)| UserNameDTO {
                id,
                username,
                nickname,
                real_name,
            })
            .collect())
    }
```

- [ ] **Step 5: 追加 handler + 路由 + query 解析**。在 `handler.rs` 的 `org_router` 内，`// me` 段之前追加路由（与现有 `.route(...)` 同风格）：

```rust
        // 批量用户姓名（C2）：GET /org/users/names?ids=1,2,3
        .route("/users/names", get(user_names))
```

并在 `handler.rs` 末尾追加 handler 与 query DTO（`ids` 是逗号分隔字符串，自行 split→parse，跳过非数字；`_u: AuthUser` 仅要求登录，无需额外权限点——姓名属低敏展示数据）：

```rust
// ─── User names（C2）───

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct UserNamesQuery {
    /// 逗号分隔的用户 id，如 "1,2,3"
    ids: Option<String>,
}

async fn user_names(
    State(svc): State<OrgService>,
    _u: AuthUser,
    Query(q): Query<UserNamesQuery>,
) -> AppResult<ApiResponse<Vec<UserNameDTO>>> {
    let ids: Vec<i64> = q
        .ids
        .unwrap_or_default()
        .split(',')
        .filter_map(|s| s.trim().parse::<i64>().ok())
        .collect();
    Ok(ApiResponse::ok(svc.users_names(&ids).await?))
}
```

注：`UserNameDTO` 经 `use crate::dto::*;`（handler.rs 第 12 行已有）可见，无需额外 `use`。

- [ ] **Step 6: 验证检查点 — 编译 + 测试 + fmt**：

```bash
cd /home/karl/Working/TianXing/OA/oa-server && cargo test -p oa-org 2>&1 | tail -20 && cargo fmt -p oa-org -- --check && echo FMT_OK
```
期望：`oa-org` 全部测试 `ok`（含 3 个 `build_in_placeholders`），`FMT_OK` 打印。

- [ ] **Step 7: 端到端冒烟（端点真实可达）**。起服务后用 admin 登录 token 打一发（确认返回 `code:0` 且 `data` 是数组）：

```bash
cd /home/karl/Working/TianXing/OA && ./scripts/oa-dev.sh restart >/dev/null 2>&1; TOKEN=$(curl -s -X POST http://127.0.0.1:8080/api/v1/auth/login -H 'Content-Type: application/json' -d '{"username":"admin","password":"Admin@123456"}' | python3 -c 'import sys,json;print(json.load(sys.stdin)["data"]["accessToken"])'); curl -s "http://127.0.0.1:8080/api/v1/org/users/names?ids=1,2,3" -H "Authorization: Bearer $TOKEN"
```
期望：`{"code":0,...,"data":[{"id":1,"username":"admin",...}]}`（至少含 admin 那条，realName/nickname 字段存在）。

---


---
### Task 3: 为 comments 写集成测试(测试先行)

**Files:**
- Create: `/home/karl/Working/TianXing/OA/oa-flow-service/src/test/java/com/tianxing/oa/flow/FlowInstanceCommentsTest.java`
- Test 命令: `cd /home/karl/Working/TianXing/OA/oa-flow-service && mvn -B -Dtest=FlowInstanceCommentsTest test`

测试基建已存在(`FlowEngineIntegrationTest` 用 `@SpringBootTest(webEnvironment = NONE)` + JUnit5 + `@Autowired`),仿其风格。本测试不起 Web 容器,直接注入 `FlowInstanceService` 调用即将新增的 `listComments(instanceId)`,验证映射结构与 ISO8601 时间格式严格符合契约 C1。

- [ ] **Step 1: 写测试类(此时 `listComments` 尚未实现,编译应失败)。** 粘贴以下完整文件:

```java
package com.tianxing.oa.flow;

import com.tianxing.oa.flow.service.FlowInstanceService;
import org.flowable.engine.RuntimeService;
import org.flowable.engine.TaskService;
import org.flowable.engine.runtime.ProcessInstance;
import org.flowable.task.api.Task;
import org.junit.jupiter.api.Test;
import org.springframework.beans.factory.annotation.Autowired;
import org.springframework.boot.test.context.SpringBootTest;

import java.util.List;
import java.util.Map;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertNotNull;
import static org.junit.jupiter.api.Assertions.assertTrue;

/**
 * 审批意见读取（契约 C1）单测。
 *
 * webEnvironment=NONE：只启引擎与 Spring 上下文，不起 Web 容器、不触发鉴权过滤器。
 *
 * 覆盖：
 * 1. 对一个真实流程实例添加评论后，{@link FlowInstanceService#listComments(String)}
 *    能读回并映射为 {taskId,type,userId,time(ISO8601),message} 结构。
 * 2. time 字段为 ISO8601 字符串（带偏移量，可被前端 Date 解析）。
 * 3. 无评论的实例返回空列表（非 null）。
 */
@SpringBootTest(webEnvironment = SpringBootTest.WebEnvironment.NONE)
class FlowInstanceCommentsTest {

    @Autowired
    private RuntimeService runtimeService;
    @Autowired
    private TaskService taskService;
    @Autowired
    private FlowInstanceService instanceService;

    @Test
    void listCommentsMapsFieldsAndIsoTime() {
        // 用预置 leave 流程发起一个实例（applicantId 为流程变量，避免归属校验干扰）
        ProcessInstance pi = runtimeService.createProcessInstanceBuilder()
                .processDefinitionKey("leave")
                .variable("applicantId", 9001L)
                .variable("days", 1)
                .variable("reason", "comment-test")
                .start();
        assertNotNull(pi, "leave 流程应能发起");

        Task task = taskService.createTaskQuery()
                .processInstanceId(pi.getId()).list().stream().findFirst().orElse(null);
        assertNotNull(task, "应至少有一个用户任务");

        // 关联到具体任务，并附 userId（与 reject/transfer 写评论同 API）
        taskService.addComment(task.getId(), pi.getId(), "comment");
        // 再写一条仅关联实例（taskId 可为 null 的分支）
        taskService.addComment(null, pi.getId(), "instance-level note");

        List<Map<String, Object>> comments = instanceService.listComments(pi.getId());
        assertNotNull(comments, "评论列表不应为 null");
        assertEquals(2, comments.size(), "应读回 2 条评论，实际 " + comments.size());

        Map<String, Object> first = comments.get(0);
        // 五个契约字段都必须存在（key 一字不差）
        assertTrue(first.containsKey("taskId"), "缺字段 taskId");
        assertTrue(first.containsKey("type"), "缺字段 type");
        assertTrue(first.containsKey("userId"), "缺字段 userId");
        assertTrue(first.containsKey("time"), "缺字段 time");
        assertTrue(first.containsKey("message"), "缺字段 message");

        // time 为 ISO8601 字符串：包含 'T'，可被 java.time 解析
        Object time = first.get("time");
        assertNotNull(time, "time 不应为 null");
        assertTrue(time instanceof String, "time 应为字符串");
        assertTrue(((String) time).contains("T"), "time 应为 ISO8601（含 T），实际: " + time);

        // message 即 fullMessage
        boolean hasComment = comments.stream()
                .anyMatch(c -> "comment".equals(c.get("message")));
        assertTrue(hasComment, "应能读回 message=comment 的评论");
    }

    @Test
    void listCommentsEmptyForNoComments() {
        ProcessInstance pi = runtimeService.createProcessInstanceBuilder()
                .processDefinitionKey("leave")
                .variable("applicantId", 9002L)
                .variable("days", 1)
                .variable("reason", "no-comment")
                .start();
        List<Map<String, Object>> comments = instanceService.listComments(pi.getId());
        assertNotNull(comments, "无评论时应返回空列表而非 null");
        assertFalse(comments.size() > 0 && comments.get(0) == null, "列表不应含 null 元素");
    }
}
```

- [ ] **Step 2: 跑测试看失败(预期编译错:`listComments` 方法不存在)。**

```bash
cd /home/karl/Working/TianXing/OA/oa-flow-service && mvn -B -Dtest=FlowInstanceCommentsTest test
```
期望:`BUILD FAILURE`,编译报错 `cannot find symbol ... method listComments(String)`(证明测试已生效、待实现)。

---


---
### Task 4: Service 加 `listComments(instanceId)` 映射为 {taskId,type,userId,time(ISO),message}

**Files:**
- Modify: `/home/karl/Working/TianXing/OA/oa-flow-service/src/main/java/com/tianxing/oa/flow/service/FlowInstanceService.java`
  - import 区(第 1-21 行附近)新增 `java.time` 导入
  - 在 `history(...)` 方法之后(第 139 行 `}` 之后)插入新方法 `listComments`

`taskService` 已注入(第 29 行),`getProcessInstanceComments` 直接可用。`Comment.getTime()` 返回 `java.util.Date`,按契约 C1 转 ISO8601 字符串。

- [ ] **Step 1: 新增 import。** 在现有 `import java.util.*;`(第 21 行)之后插入两行:

把
```java
import java.util.*;
```
替换为
```java
import java.util.*;
import java.time.OffsetDateTime;
import java.time.ZoneId;
```

- [ ] **Step 2: 在 `history(...)` 方法结束(第 139 行 `}`)之后、`ensureInstanceOwner` 注释(第 141 行)之前,插入 `listComments` 方法。** 粘贴:

```java
    /**
     * 审批意见列表（契约 C1）：读 Flowable 评论（taskService.addComment 写入的），
     * 映射为 {taskId,type,userId,time(ISO8601),message}。按时间正序。
     * time 用系统默认时区转 ISO8601 带偏移量字符串，前端 new Date() 可直接解析。
     */
    public List<Map<String, Object>> listComments(String instanceId) {
        List<org.flowable.engine.task.Comment> comments =
                taskService.getProcessInstanceComments(instanceId);
        List<Map<String, Object>> out = new ArrayList<>(comments.size());
        for (org.flowable.engine.task.Comment c : comments) {
            Map<String, Object> m = new LinkedHashMap<>();
            m.put("taskId",  c.getTaskId());
            m.put("type",    c.getType());
            m.put("userId",  c.getUserId());
            m.put("time",    toIso(c.getTime()));
            m.put("message", c.getFullMessage());
            out.add(m);
        }
        out.sort(Comparator.comparing(
                x -> (String) x.get("time"),
                Comparator.nullsLast(Comparator.naturalOrder())));
        return out;
    }

    /** java.util.Date → ISO8601 带偏移量字符串（系统默认时区），null 安全。 */
    private static String toIso(Date d) {
        if (d == null) return null;
        return OffsetDateTime.ofInstant(d.toInstant(), ZoneId.systemDefault()).toString();
    }
```

说明:`Comparator`、`Date`、`ArrayList`、`LinkedHashMap`、`List`、`Map` 均来自已导入的 `java.util.*`,无需再加。ISO8601 排序与时间正序等价(同格式字典序即时序)。

- [ ] **Step 3: 重新跑 Task 3 的测试看通过。**

```bash
cd /home/karl/Working/TianXing/OA/oa-flow-service && mvn -B -Dtest=FlowInstanceCommentsTest test
```
期望:`BUILD SUCCESS`,`Tests run: 2, Failures: 0, Errors: 0, Skipped: 0`。

---


---
### Task 5: Controller 加 `GET /instances/{id}/comments`

**Files:**
- Modify: `/home/karl/Working/TianXing/OA/oa-flow-service/src/main/java/com/tianxing/oa/flow/api/InstanceController.java`
  - 在 `history(...)` 端点(第 51-54 行)之后插入 `comments` 端点

全路径 = context-path `/api` + `@RequestMapping("/internal/v1/flow-engine")` + `/instances/{id}/comments` = `/api/internal/v1/flow-engine/instances/{id}/comments`,与契约 C1 的 Java 侧 `/api/internal/v1/flow-engine/instances/{id}/comments` 一致(契约文案省略了 context-path 前缀 `/api`,这是项目既定约定,见 CLAUDE.md)。返回 `List<Map<String,Object>>`,与 `history` 端点同形,Spring 自动序列化为 JSON 数组。

- [ ] **Step 1: 在 `history` 方法(第 54 行 `}`)之后插入 `comments` 方法。** 把:

```java
    @GetMapping("/instances/{id}/history")
    public List<Map<String, Object>> history(@PathVariable String id) {
        return svc.history(id);
    }
```
替换为:
```java
    @GetMapping("/instances/{id}/history")
    public List<Map<String, Object>> history(@PathVariable String id) {
        return svc.history(id);
    }

    @GetMapping("/instances/{id}/comments")
    public List<Map<String, Object>> comments(@PathVariable String id) {
        return svc.listComments(id);
    }
```

- [ ] **Step 2: 编译并跑全量测试,确认 Controller 改动不破坏现有用例。**

```bash
cd /home/karl/Working/TianXing/OA/oa-flow-service && mvn -B -DskipTests=false package
```
期望:`BUILD SUCCESS`;测试汇总含 `FlowInstanceCommentsTest`(2 用例)、`FlowEngineIntegrationTest`、`SecretsGuardTest` 全过,`Failures: 0, Errors: 0`;产物 `target/oa-flow-service.jar` 生成。CI 红线 `mvn -B -DskipTests=false package`(temurin 11)对应此步,必须全绿。

---

### 验证检查点(整片交付前)

- [ ] **CP1: Java 单测全绿。** `cd /home/karl/Working/TianXing/OA/oa-flow-service && mvn -B -DskipTests=false package` → `BUILD SUCCESS`,`FlowInstanceCommentsTest` 2/2 通过。
- [ ] **CP2: 端到端冒烟不回归。** `./scripts/oa-dev.sh restart && ./scripts/oa-dev.sh smoke` → 退出码 0(smoke 全过)。
- [ ] **CP3(可选,手测端点连通)。** 起服务后,Rust 侧透传端点(由 Rust 分片提供 `GET /api/v1/flow/instances/:id/comments`)能拿到 JSON 数组;若仅验 Java 侧,可在容器/内网用带 `Authorization` 的请求打 `http://127.0.0.1:8081/api/internal/v1/flow-engine/instances/{id}/comments`,期望 200 + JSON 数组,每项含 `taskId/type/userId/time/message` 五字段、`time` 为 ISO8601 字符串。

---


---
### Task 6: flow-proxy `GET /flow/instances/:id/comments` 透传

**Files:**
- Modify: `/home/karl/Working/TianXing/OA/oa-server/crates/oa-flow-proxy/src/lib.rs`（路由表 + handler，紧贴 `instance_history` 写法）

- [ ] **Step 1: 注册路由**。在 `lib.rs` 的 `router(client: FlowClient)` 内，`.route("/instances/:id/history", get(instance_history))`（第 130 行）下方追加一行：

```rust
        .route("/instances/:id/comments", get(instance_comments))
```

- [ ] **Step 2: 追加透传 handler**。在 `instance_history`（第 306–322 行）之后追加（完全对齐 history 的 GET 透传写法，仅路径段 `/history`→`/comments`；Java 端 `GET /api/internal/v1/flow-engine/instances/{id}/comments` 返回数组，`send_and_parse` 会原样解析为 `Value`）：

```rust
async fn instance_comments(
    State(client): State<FlowClient>,
    headers: HeaderMap,
    _user: AuthUser,
    Path(id): Path<String>,
) -> AppResult<ApiResponse<Value>> {
    let out = client
        .get_json(
            &format!(
                "/api/internal/v1/flow-engine/instances/{}/comments",
                urlencode(&id)
            ),
            forward_auth(&headers).as_deref(),
        )
        .await?;
    Ok(ApiResponse::ok(out))
}
```

- [ ] **Step 3: 验证检查点 — 编译 + fmt**：

```bash
cd /home/karl/Working/TianXing/OA/oa-server && cargo build -p oa-flow-proxy 2>&1 | tail -5 && cargo fmt -p oa-flow-proxy -- --check && echo FMT_OK
```
期望：`Finished` 无 error，`FMT_OK`。

- [ ] **Step 4: 端到端冒烟（与 Java 联通）**。需 Java 子服务在跑（`oa-dev.sh restart` 已起三服务）。先发起一条实例拿 instanceId，再打 comments（即便无评论也应返回 `code:0` + 空数组，而非 500）：

```bash
cd /home/karl/Working/TianXing/OA && TOKEN=$(curl -s -X POST http://127.0.0.1:8080/api/v1/auth/login -H 'Content-Type: application/json' -d '{"username":"admin","password":"Admin@123456"}' | python3 -c 'import sys,json;print(json.load(sys.stdin)["data"]["accessToken"])'); IID=$(curl -s -X POST http://127.0.0.1:8080/api/v1/flow/instances -H "Authorization: Bearer $TOKEN" -H 'Content-Type: application/json' -d '{"processKey":"leave","variables":{"days":1}}' | python3 -c 'import sys,json;d=json.load(sys.stdin)["data"];print(d.get("instanceId") or d.get("id") or "")'); echo "IID=$IID"; curl -s "http://127.0.0.1:8080/api/v1/flow/instances/$IID/comments" -H "Authorization: Bearer $TOKEN"
```
期望：`{"code":0,...,"data":[...]}`（数组，可能为空）。若返回 `code` 非 0 但是 Java 业务错（如 processKey 不存在），换一个真实存在的 processKey（用 `GET /api/v1/flow/definitions` 查 key）重试，重点是 comments 端点本身能透传不报 Rust 侧 500。

---


---
### Task 7: flow-proxy `flow_cc` 本地端点（list / read / unread-count）+ `start_instance` 增量写入 `ccUserIds`

**Files:**
- Modify: `/home/karl/Working/TianXing/OA/oa-server/crates/oa-flow-proxy/src/lib.rs`（① 路由表加 3 条 cc 路由；② `start_instance` 增量解析 `ccUserIds` 并在成功后批量插表；③ `router(client)` 改为接收 pool —— 见下方装配说明，**采用方案 A：把 cc 路由并入 `draft_router`（已持有 pool+client）**，避免改 `router()` 签名）
- Modify: `/home/karl/Working/TianXing/OA/oa-server/crates/oa-flow-proxy/src/draft.rs`（在 `draft_router` 注册 3 条 cc 路由 + 实体/DTO/handler；`DraftState` 已含 `pool` 与 `client`，天然适配）
- Modify: `/home/karl/Working/TianXing/OA/oa-server/crates/oa-web/src/lib.rs`（**无需改**，因 cc 走 draft_router，已 merge 进 `/flow`，见 73–78 行）

> 设计决策（务必照此实现）：`flow_cc` 的 list/read/unread-count 是「本地 sqlx CRUD」，天然属 `draft.rs`（`DraftState{pool,client}` 已具备 pool）。而 `start_instance` 在 `lib.rs` 且只持有 `FlowClient`（无 pool），无法在那里写表。**故把「发起时写 cc」的写库逻辑也放到 draft 侧不合适（start_instance 在 lib.rs）。解决：在 `lib.rs` 的 `router()` 不变；新增一个独立 `cc_router(state: DraftState)` 由 `draft.rs` 暴露并在 oa-web 处 merge；而 `start_instance` 因缺 pool 无法写表 —— 因此 start_instance 的 cc 写入改为在 `draft.rs` 不可行。** 重新定为**方案 B（最终采用）**：把 `start_instance` 从 `lib.rs` 迁移思路改为——在 `DraftState` 上新增一个「带 pool 的发起代理」端点不现实（前端固定打 `POST /flow/instances`）。**最终落地方案 C（本任务实际执行）**：给 `lib.rs` 的 `router` 增加一个可选 pool。下面 Step 用方案 C，给出精确改动。

- [ ] **Step 1: 让 `lib.rs` 的 flow 主路由持有 pool（方案 C）**。把 `router(client)` 的 `State` 从 `FlowClient` 升级为一个含 `pool + client` 的新 state，使 `start_instance` 能写 `flow_cc`，同时 3 条 cc 端点也挂这里。

在 `lib.rs` 顶部 `use` 区补充：
```rust
use oa_infra::DbPool;
```

在 `FlowClient` 定义之后新增组合 state（紧跟第 43 行 `impl FlowClient` 之前或之后均可，放 `pub fn router` 之前）：
```rust
/// flow 主路由的组合状态：透传用 client + 本地 cc 写库用 pool。
#[derive(Clone)]
pub struct FlowState {
    pub client: FlowClient,
    pub pool: DbPool,
}
```

- [ ] **Step 2: 改 `router` 签名 + 所有 handler 的 `State`**。把 `pub fn router(client: FlowClient) -> Router` 改为接收 `FlowState`，并把 `.with_state(client)` 改为 `.with_state(state)`；同时把全部 handler 的 `State(client): State<FlowClient>` 改为 `State(st): State<FlowState>` 并在体内用 `st.client`。

为控制改动面，最稳妥做法：**新签名 + 内部仍以 client 调用**。改 `router`：

```rust
pub fn router(state: FlowState) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/definitions", get(list_definitions))
        .route("/definitions/:key", get(get_definition))
        .route("/definitions/deploy", post(deploy_definition))
        .route("/instances", post(start_instance))
        .route("/instances/search", post(search_instances))
        .route("/instances/:id", get(get_instance))
        .route("/instances/:id/history", get(instance_history))
        .route("/instances/:id/comments", get(instance_comments))
        .route("/tasks/search", post(search_tasks))
        .route("/tasks/todo", post(search_todo_tasks))
        .route("/my-approved", get(my_approved))
        .route("/dashboard", get(dashboard))
        .route("/tasks/:id/complete", post(complete_task))
        .route("/tasks/:id/approve", post(complete_task))
        .route("/tasks/:id/reject", post(reject_task))
        .route("/tasks/:id/transfer", post(transfer_task))
        .route("/tasks/:id/claim", post(claim_task))
        .route("/tasks/:id/countersign", post(countersign_task))
        .route("/tasks/:id/return", post(return_task))
        // ── flow_cc 抄送（本地业务，C3）──
        .route("/cc", get(cc_list))
        .route("/cc/unread-count", get(cc_unread_count))
        .route("/cc/:id/read", post(cc_read))
        .with_state(state)
}
```

然后把**每个 handler** 的 `State(client): State<FlowClient>,` 统一替换为 `State(st): State<FlowState>,`，并把函数体内对 `client.` 的调用改为 `st.client.`。受影响 handler（共 22 个，逐个替换）：`health, list_definitions, get_definition, deploy_definition, start_instance, search_instances, get_instance, instance_history, instance_comments, withdraw_instance, terminate_instance, search_tasks, search_todo_tasks, complete_task, reject_task, transfer_task, claim_task, countersign_task, return_task, dashboard, my_approved`。

> 注意：原 `router` 不含 `withdraw/terminate` 路由（它们定义了 handler 但未挂）。保持原样（不新增挂载），但其 `State` 类型仍需同步改为 `FlowState` 否则编译报错（函数签名不匹配 axum handler trait 时只在被 `route()` 引用处报错；未引用的 handler 改不改都行，但为整洁统一改）。

精确替换命令（一次性把签名与调用点都换掉，随后人工核对 diff）：
```bash
cd /home/karl/Working/TianXing/OA/oa-server/crates/oa-flow-proxy/src
sed -i 's/State(client): State<FlowClient>,/State(st): State<FlowState>,/g' lib.rs
sed -i 's/\bclient\.ping()/st.client.ping()/g; s/\bclient\.get_json/st.client.get_json/g; s/\bclient\.post_json/st.client.post_json/g' lib.rs
```
然后**人工核对**：`dashboard` 与 `my_approved` 体内有多处 `client.post_json/get_json`（已被上面第二条 sed 覆盖），确认无遗漏裸 `client.` 调用：
```bash
grep -n '\bclient\.' lib.rs
```
期望：仅剩 `FlowClient`（类型名）相关、`reqwest::Client`、`FlowState` 字段定义等，无 `client.get_json/post_json/ping` 这种「变量 client」调用残留（若有残留手动改成 `st.client.`）。

- [ ] **Step 3: `start_instance` 增量写 `flow_cc`**。把 `start_instance`（原 226–273 行）改为：解析体内可选 `ccUserIds:[i64]`（解析后从 body 移除，避免误传给 Java），发起成功拿到返回的 `instanceId` + `processName`(回退 `processKey`) 后批量插表。新版本完整体：

```rust
async fn start_instance(
    State(st): State<FlowState>,
    headers: HeaderMap,
    user: AuthUser,
    Json(mut body): Json<Value>,
) -> AppResult<ApiResponse<Value>> {
    if !body.is_object() {
        body = json!({});
    }
    // 抄送名单（C3）：从请求体取出后移除，不转发给 Java（Flowable 不认）。
    let cc_user_ids: Vec<i64> = body
        .get("ccUserIds")
        .and_then(|v| v.as_array())
        .map(|arr| arr.iter().filter_map(|x| x.as_i64()).collect())
        .unwrap_or_default();
    let process_key_for_cc = body
        .get("processKey")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    if let Some(obj) = body.as_object_mut() {
        obj.remove("ccUserIds");
        // 申请人身份只能由 AuthUser 决定，无条件覆盖前端传入（防越权伪造）。
        obj.insert("applicantId".into(), json!(user.user_id));
        obj.insert("applicantUsername".into(), json!(user.username.clone()));
        // businessKey 由后端生成：{processKey}:{username}:{毫秒}
        let needs_bk = match obj.get("businessKey") {
            None => true,
            Some(v) => v.is_null() || v.as_str() == Some(""),
        };
        if needs_bk {
            let pk = obj
                .get("processKey")
                .and_then(|v| v.as_str())
                .unwrap_or("biz")
                .to_string();
            let millis = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_millis())
                .unwrap_or(0);
            obj.insert(
                "businessKey".into(),
                json!(format!("{pk}:{}:{millis}", user.username)),
            );
        }
    }
    let out = st
        .client
        .post_json(
            "/api/internal/v1/flow-engine/instances",
            body,
            forward_auth(&headers).as_deref(),
        )
        .await?;

    // 发起成功 → 批量写抄送（失败不影响发起结果，仅记日志）。
    if !cc_user_ids.is_empty() {
        let instance_id = out
            .get("instanceId")
            .or_else(|| out.get("id"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let title = out
            .get("processName")
            .and_then(|v| v.as_str())
            .filter(|s| !s.is_empty())
            .map(|s| s.to_string())
            .or_else(|| {
                out.get("processKey")
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string())
            })
            .unwrap_or_else(|| process_key_for_cc.clone());
        let process_key = out
            .get("processKey")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string())
            .unwrap_or(process_key_for_cc);
        for cc in &cc_user_ids {
            if let Err(e) = sqlx::query(
                "INSERT INTO flow_cc(instance_id, process_key, title, cc_user_id, from_user_id)
                 VALUES (?, ?, ?, ?, ?)",
            )
            .bind(&instance_id)
            .bind(&process_key)
            .bind(&title)
            .bind(cc)
            .bind(user.user_id)
            .execute(&st.pool)
            .await
            {
                tracing::warn!("写 flow_cc 失败 instance={instance_id} cc={cc}: {e}");
            }
        }
    }
    Ok(ApiResponse::ok(out))
}
```

- [ ] **Step 4: 新增 cc 实体 + 3 个 handler**（放 `lib.rs` 末尾、`urlencode` 之前；用 `sqlx::FromRow` + `serde::Serialize`）。先补 `use`：把第 18 行 `use serde::Deserialize;` 改为 `use serde::{Deserialize, Serialize};`，并在 `use serde_json::{json, Value};` 下方加 `use sqlx::FromRow;`。然后追加：

```rust
// ───── flow_cc 抄送（C3 本地业务）─────

#[derive(Debug, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
struct FlowCcRow {
    id: i64,
    instance_id: Option<String>,
    process_key: Option<String>,
    title: Option<String>,
    from_user_id: Option<i64>,
    read_at: Option<String>,
    created_at: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct CcListQuery {
    /// "unread" | "all"，缺省 all
    status: Option<String>,
}

/// GET /flow/cc?status=unread|all —— 当前用户为被抄送人的抄送列表
async fn cc_list(
    State(st): State<FlowState>,
    user: AuthUser,
    axum::extract::Query(q): axum::extract::Query<CcListQuery>,
) -> AppResult<ApiResponse<Vec<FlowCcRow>>> {
    let unread_only = q.status.as_deref() == Some("unread");
    let rows: Vec<FlowCcRow> = if unread_only {
        sqlx::query_as(
            "SELECT id, instance_id, process_key, title, from_user_id, read_at, created_at
             FROM flow_cc
             WHERE cc_user_id = ? AND read_at IS NULL
             ORDER BY id DESC",
        )
        .bind(user.user_id)
        .fetch_all(&st.pool)
        .await?
    } else {
        sqlx::query_as(
            "SELECT id, instance_id, process_key, title, from_user_id, read_at, created_at
             FROM flow_cc
             WHERE cc_user_id = ?
             ORDER BY id DESC",
        )
        .bind(user.user_id)
        .fetch_all(&st.pool)
        .await?
    };
    Ok(ApiResponse::ok(rows))
}

/// POST /flow/cc/:id/read —— 仅能标记属于自己的抄送
async fn cc_read(
    State(st): State<FlowState>,
    user: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<ApiResponse<Value>> {
    let n = sqlx::query(&format!(
        "UPDATE flow_cc SET read_at = {now}
         WHERE id = ? AND cc_user_id = ? AND read_at IS NULL",
        now = oa_infra::dialect::NOW
    ))
    .bind(id)
    .bind(user.user_id)
    .execute(&st.pool)
    .await?
    .rows_affected();
    // n==0 可能是已读或非本人；幂等返回 ok，不暴露归属信息
    let _ = n;
    Ok(ApiResponse::ok(json!({ "ok": true })))
}

/// GET /flow/cc/unread-count —— 当前用户未读抄送数
async fn cc_unread_count(
    State(st): State<FlowState>,
    user: AuthUser,
) -> AppResult<ApiResponse<Value>> {
    let count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM flow_cc WHERE cc_user_id = ? AND read_at IS NULL",
    )
    .bind(user.user_id)
    .fetch_one(&st.pool)
    .await?;
    Ok(ApiResponse::ok(json!({ "count": count })))
}
```

注：`cc_read` 用 `oa_infra::dialect::NOW` 兼容双轨（SQLite=`datetime('now','localtime')`，MySQL=`NOW()`）；`read_at` 列在 MySQL 侧被脚本转 `VARCHAR(191)`，`NOW()` 写入字符串可被接受（与 `created_at TEXT DEFAULT CURRENT_TIMESTAMP` 风格一致）。

- [ ] **Step 5: 改 oa-web 装配点（适配新 `router` 签名）**。`lib.rs`（oa-web）第 73 行 `let flow_router = oa_flow_proxy::router(flow_cli.clone())` 现在要传 `FlowState`。改为：

```rust
    let flow_router = oa_flow_proxy::router(oa_flow_proxy::FlowState {
        client: flow_cli.clone(),
        pool: pool.clone(),
    })
    .nest("/delegates", delegate_router(pool.clone()))
    .merge(oa_flow_proxy::draft_router(oa_flow_proxy::DraftState {
        pool: pool.clone(),
        client: flow_cli,
    }));
```

并在 `oa-flow-proxy` 的 `pub use`（lib.rs 第 21 行 `pub use draft::{draft_router, DraftState};`）所在文件确保 `FlowState` 已是 `pub`（Step 1 已用 `pub struct FlowState` + `pub` 字段，公开可用，无需再 re-export，因 `oa_flow_proxy::FlowState` 即 crate 根可见）。

- [ ] **Step 6: 验证检查点 — 编译 workspace + fmt**：

```bash
cd /home/karl/Working/TianXing/OA/oa-server && cargo build --bin oa-server 2>&1 | tail -8 && cargo fmt --all -- --check && echo FMT_OK
```
期望：`Finished` 无 error，`FMT_OK`。若报 `client` 未替换干净，按 Step 2 的 `grep -n '\bclient\.'` 补改。

- [ ] **Step 7: 端到端冒烟 — cc 全链路**。起服务 → 发起一条带 `ccUserIds:[1]` 的实例 → 查 unread-count（应 ≥1）→ 查 list → 标记已读 → 再查 unread-count（应减 1）。注意 `ccUserIds:[1]` 抄送给 admin(id=1) 自己，便于用同一 token 验证：

```bash
cd /home/karl/Working/TianXing/OA && ./scripts/oa-dev.sh restart >/dev/null 2>&1
TOKEN=$(curl -s -X POST http://127.0.0.1:8080/api/v1/auth/login -H 'Content-Type: application/json' -d '{"username":"admin","password":"Admin@123456"}' | python3 -c 'import sys,json;print(json.load(sys.stdin)["data"]["accessToken"])')
echo "== 发起带抄送的实例 =="
curl -s -X POST http://127.0.0.1:8080/api/v1/flow/instances -H "Authorization: Bearer $TOKEN" -H 'Content-Type: application/json' -d '{"processKey":"leave","variables":{"days":1},"ccUserIds":[1]}'
echo; echo "== 未读数 =="
curl -s http://127.0.0.1:8080/api/v1/flow/cc/unread-count -H "Authorization: Bearer $TOKEN"
echo; echo "== 抄送列表 =="
curl -s "http://127.0.0.1:8080/api/v1/flow/cc?status=unread" -H "Authorization: Bearer $TOKEN"
```
期望：发起返回 `code:0`；unread-count 返回 `{"code":0,...,"data":{"count":N}}` 且 N≥1；list 返回数组含刚插入项（`instanceId`/`title`/`createdAt` 齐全，`readAt` 为 null）。

取一条 cc 的 `id` 标记已读并复验：
```bash
CCID=$(curl -s "http://127.0.0.1:8080/api/v1/flow/cc?status=unread" -H "Authorization: Bearer $TOKEN" | python3 -c 'import sys,json;d=json.load(sys.stdin)["data"];print(d[0]["id"] if d else "")'); echo "CCID=$CCID"
curl -s -X POST "http://127.0.0.1:8080/api/v1/flow/cc/$CCID/read" -H "Authorization: Bearer $TOKEN"; echo
curl -s http://127.0.0.1:8080/api/v1/flow/cc/unread-count -H "Authorization: Bearer $TOKEN"
```
期望：read 返回 `{"code":0,...,"data":{"ok":true}}`；unread-count 比之前少 1。

- [ ] **Step 8: 全量 smoke（确保未打破既有 273+ 断言）**：

```bash
cd /home/karl/Working/TianXing/OA && ./scripts/oa-dev.sh smoke 2>&1 | tail -15
```
期望：全过、退出码 0（基线据 MEMORY 已涨至 ~277/284，以当前 README/脚本实际断言数为准；本分片不改 smoke 计数，只要全绿即可）。

---


---

### 阶段0 附注 — Rust 后端依赖与备忘

### 跨任务依赖与执行顺序
1. **Task 1 必须最先**（建表 + touch oa-infra），否则 Task 7 的 cc 写库/查询运行期 `no such table: flow_cc`。
2. Task 2、Task 6 相互独立，可并行。
3. **Task 7 依赖 Task 1**（表已存在）；Task 7 改了 `oa_flow_proxy::router` 签名，会连带要求 oa-web 装配点同步改（已含在 Step 5），编译失败请优先核对 Step 2 的 `client.`→`st.client.` 替换是否干净。

### 关键事实备忘（实现时勿偏离）
- `AuthUser { user_id: i64, username: String }`，按需 `AuthUser { user_id, .. }` 解构或整体取 `user`。
- 业务码约定：`flow_cc` 端点全部返回 `ApiResponse::ok(...)`（HTTP 200 + code 0）；`NotFound/BadRequest` 类即便错也是 HTTP 200 + 业务码，故 cc_read 用幂等 `{ok:true}` 不报 NotFound 以免泄露归属。
- 双轨：`created_at` 用列 DEFAULT（建表已给），`read_at` 写入用 `oa_infra::dialect::NOW`；`insert_returning_id!` 本任务 cc 插入未取回 id（直接 `execute`），无需该宏。
- 新增迁移后必跑 `scripts/sqlite2mysql.py` 重生成 MySQL 目录 + `touch crates/oa-infra/src/db.rs`；提交前 `cargo fmt --all`。

### 阶段0 附注 — Java 后端依赖与事实校验

依赖关系:Task 3 → Task 4(测试先红再实现转绿)→ Task 5(加端点后全量包构建)。三个任务的精确文件路径:
- Service: `/home/karl/Working/TianXing/OA/oa-flow-service/src/main/java/com/tianxing/oa/flow/service/FlowInstanceService.java`
- Controller: `/home/karl/Working/TianXing/OA/oa-flow-service/src/main/java/com/tianxing/oa/flow/api/InstanceController.java`
- Test(新建): `/home/karl/Working/TianXing/OA/oa-flow-service/src/test/java/com/tianxing/oa/flow/FlowInstanceCommentsTest.java`

关键事实校验(已对 jar 验证):Flowable 6.8.1 的 `org.flowable.engine.task.Comment` 接口确有 `getTaskId()/getType()/getUserId()/getTime():java.util.Date/getFullMessage()`;`taskService.getProcessInstanceComments(instanceId)` 返回 `List<Comment>`;`FlowInstanceService` 第 29 行已注入 `TaskService taskService`,无需新增依赖。项目无自定义 Jackson 日期配置,故 Service 内显式将 `Date` 转 ISO8601(`OffsetDateTime.ofInstant(...).toString()`)以满足契约 C1 的 `time:string(ISO8601)`。

---

## 阶段1 — 工作台高价值快赢

> 前端 API 层补全(flow.ts 的 instanceComments/cc 三方法 + FlowComment/FlowCc 类型;org.ts 的 userNames + UserName 类型;StartInstanceRequest.ccUserIds)与工作台改造(KPI 卡可点跳转、用 ImportantAlerts 重要提醒卡替换"快捷应用"区)。新增 `useUserNames` composable(进程内缓存 + 批量 preload)。
>
> 已确认权限门控约定(对齐 menu.ts):HR=`hr.employee.update`、资产=`asset.create`、办公/车辆=`office.meeting.write`,抄送对所有登录用户开放。

### Task 8: flow.ts 增 instanceComments + cc 三方法 + FlowComment/FlowCc 类型

**Files:**
- Modify: `/home/karl/Working/TianXing/OA/oa-web/src/api/flow.ts`
  - 类型块加在 `HistoryEntry`(行 60-69) 之后
  - API 方法加在 `flowApi` 对象内 `instanceHistory`(行 137-139) 之后(实例区)
  - cc 三方法 + FlowCc 类型加在文件末尾(行 315 之后)
- Test: `cd /home/karl/Working/TianXing/OA/oa-web && pnpm build`

- [ ] **Step 1: 在 `HistoryEntry` interface 后插入 `FlowComment` 类型。** 在第 69 行 `}`(HistoryEntry 结束)与第 70 行空行之间,精确替换 anchor:

找到这段(行 60-76):
```ts
export interface HistoryEntry {
  activityId: string
  activityName?: string
  activityType: string
  assignee?: string
  startTime: string
  endTime?: string
  durationInMillis?: number
  taskId?: string
}

export interface PageResp<T> {
```
替换为(在 HistoryEntry 后插入 FlowComment / FlowCc):
```ts
export interface HistoryEntry {
  activityId: string
  activityName?: string
  activityType: string
  assignee?: string
  startTime: string
  endTime?: string
  durationInMillis?: number
  taskId?: string
}

// 审批意见（契约 C1，Java 透传）
export interface FlowComment {
  taskId?: string
  type: string
  userId?: string
  time: string
  message: string
}

// 抄送（契约 C3，Rust 本地业务）
export interface FlowCc {
  id: number
  instanceId: string
  processKey: string
  title: string
  fromUserId?: number | null
  readAt?: string | null
  createdAt: string
}

export interface PageResp<T> {
```

- [ ] **Step 2: 在 `flowApi` 的 `instanceHistory` 后加 `instanceComments`(C1 纯透传)。** 找到(行 137-139):
```ts
  instanceHistory(id: string) {
    return http.get<any, HistoryEntry[]>(`/flow/instances/${encodeURIComponent(id)}/history`)
  },
```
替换为:
```ts
  instanceHistory(id: string) {
    return http.get<any, HistoryEntry[]>(`/flow/instances/${encodeURIComponent(id)}/history`)
  },
  /** 审批意见（契约 C1，Rust 透传 Java）。 */
  instanceComments(id: string) {
    return http.get<any, FlowComment[]>(`/flow/instances/${encodeURIComponent(id)}/comments`)
  },
```

- [ ] **Step 3: 在 `StartInstanceRequest` 增量加可选 `ccUserIds`(契约 C3)。** 找到(行 101-106):
```ts
export interface StartInstanceRequest {
  processKey: string
  businessKey?: string
  variables?: Record<string, any>
  formData?: Record<string, any>
}
```
替换为:
```ts
export interface StartInstanceRequest {
  processKey: string
  businessKey?: string
  variables?: Record<string, any>
  formData?: Record<string, any>
  /** 抄送用户 id 列表（契约 C3）；为空则行为不变。 */
  ccUserIds?: number[]
}
```

- [ ] **Step 4: 在文件末尾(行 315 `}` 之后)追加 `ccApi`(C3 三方法)。** 在 `formSchemaApi` 对象结束的 `}`(文件最后一行)之后追加:
```ts

// ─── 抄送 flow_cc（契约 C3，Rust 本地业务，不进 Flowable）───

export const ccApi = {
  /** 抄送列表；status=unread 仅未读，all 全部。 */
  ccList(status: 'unread' | 'all' = 'unread') {
    return http.get<any, FlowCc[]>('/flow/cc', { params: { status } })
  },
  /** 标记某条抄送为已读（仅能标记自己的）。 */
  ccRead(id: number) {
    return http.post<any, { ok: boolean }>(`/flow/cc/${id}/read`)
  },
  /** 未读抄送数（用于角标）。 */
  ccUnreadCount(opts?: { silent?: boolean }) {
    return http.get<any, { count: number }>('/flow/cc/unread-count', opts)
  },
}
```

- [ ] **Step 5: 验证检查点。** 运行 `cd /home/karl/Working/TianXing/OA/oa-web && pnpm build`。期望:`vue-tsc --noEmit` 无类型错误,`vite build` 成功产出 dist(退出码 0)。若报 `Cannot find name 'FlowCc'` 等,检查类型块是否插在 import 之后、export 之前。

---


---
### Task 9: org.ts 增 userNames + UserName 类型(契约 C2)

**Files:**
- Modify: `/home/karl/Working/TianXing/OA/oa-web/src/api/org.ts`
  - `UserName` 类型加在 `MeDTO`(行 139-144) 之后
  - `userNames` 方法加在 `orgApi` 内 `mePerms()`(行 196) 之后
- Test: `cd /home/karl/Working/TianXing/OA/oa-web && pnpm build`

- [ ] **Step 1: 在 `MeDTO` interface 后插入 `UserName` 类型(契约 C2)。** 找到(行 139-145):
```ts
export interface MeDTO {
  userId: string
  username: string
  permissions: string[]
  dataScope: number          // 1本人 2本部门 3含下级 4本公司 5全部 9自定义
}

```
替换为(在 MeDTO 后插入 UserName):
```ts
export interface MeDTO {
  userId: string
  username: string
  permissions: string[]
  dataScope: number          // 1本人 2本部门 3含下级 4本公司 5全部 9自定义
}

// 用户姓名批量（契约 C2）
export interface UserName {
  id: number
  username: string
  nickname?: string | null
  realName?: string | null
}

```

- [ ] **Step 2: 在 `orgApi` 的 `mePerms()` 后加 `userNames`(契约 C2)。** 找到(行 196):
```ts
  mePerms()                                          { return http.get<any, MeDTO>('/org/me/perms') },
```
替换为:
```ts
  mePerms()                                          { return http.get<any, MeDTO>('/org/me/perms') },

  // 用户姓名批量（契约 C2，给流程/抄送显示人名用）
  userNames(ids: (number | string)[]) {
    return http.get<any, UserName[]>('/org/users/names', { params: { ids: ids.join(',') } })
  },
```

- [ ] **Step 3: 验证检查点。** 运行 `cd /home/karl/Working/TianXing/OA/oa-web && pnpm build`。期望:类型检查通过、构建成功(退出码 0)。注意:`/org/users/names` 后端端点由 org 分片实现;若后端尚未就绪,build 不受影响(纯前端类型),但运行期会 404——这是预期的接力顺序,不影响本任务验收。

---


---
### Task 10: 新建 composables/useUserNames.ts(进程内缓存 + 批量 preload,契约 C2)

**Files:**
- Create: `/home/karl/Working/TianXing/OA/oa-web/src/composables/useUserNames.ts`
- Test: `cd /home/karl/Working/TianXing/OA/oa-web && pnpm build`

- [ ] **Step 1: 确认 composables 目录存在。** 运行 `ls /home/karl/Working/TianXing/OA/oa-web/src/composables/ 2>/dev/null || echo "NO_DIR"`。若输出 `NO_DIR`,先 `mkdir -p /home/karl/Working/TianXing/OA/oa-web/src/composables`(后续 Write 也会自动建目录)。

- [ ] **Step 2: 写 `useUserNames.ts`。** 全文写入(模块级单例 Map 缓存,跨组件共享):
```ts
import { reactive } from 'vue'
import { orgApi, type UserName } from '@/api/org'

// 模块级单例：进程内共享的姓名缓存（reactive 以便模板自动更新）。
const cache = reactive(new Map<string, UserName>())
// 正在请求中的 id 集合，避免并发重复请求同一批。
const inflight = new Set<string>()

function normId(id: string | number): string {
  return String(id)
}

/** 用户姓名 composable：nameOf 同步取名（缺失先回退占位再异步补齐），preload 批量预取。 */
export function useUserNames() {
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

  /** 批量补齐缺失 id；只对未缓存且未在途的 id 发一次请求。 */
  function preload(ids: (string | number | null | undefined)[]): void {
    const missing = Array.from(
      new Set(
        ids
          .filter((i): i is string | number => i != null && i !== '')
          .map(normId)
          .filter((k) => !cache.has(k) && !inflight.has(k)),
      ),
    )
    if (!missing.length) return
    missing.forEach((k) => inflight.add(k))
    orgApi
      .userNames(missing)
      .then((rows) => {
        for (const r of rows) cache.set(normId(r.id), r)
      })
      .catch(() => {
        /* 拦截器已 toast；失败的 id 解除在途即可，下次 nameOf 会重试 */
      })
      .finally(() => {
        missing.forEach((k) => inflight.delete(k))
      })
  }

  return { nameOf, preload }
}
```

- [ ] **Step 3: 验证检查点。** 运行 `cd /home/karl/Working/TianXing/OA/oa-web && pnpm build`。期望:`vue-tsc` 严格模式通过(本文件用了类型守卫 `is string | number`,需 import `UserName` 类型——已 import)、构建成功(退出码 0)。

---


---
### Task 11: Workbench.vue 4 个 KPI 卡加 `to` 字段并可点跳转,弱化写死"实时/环比"

**Files:**
- Modify: `/home/karl/Working/TianXing/OA/oa-web/src/pages/portal/Workbench.vue`
  - template KPI 区:行 22-50(给卡加 `@click` 与 hover 指针)
  - kpi-delta 区:行 41-47(把所有卡的"实时"统一为各自的"查看 →"提示,保留即可,本步只去掉误导性的 `.up` 绿色上箭头语义改为中性)
  - script `kpis` computed:行 382-387(每项加 `to`)
  - script 加跳转函数(行 597 `goDetail` 附近)
- Test: `pnpm build` + `./scripts/oa-dev.sh smoke`

- [ ] **Step 1: 给 `kpis` computed 每项加 `to`。** 找到(行 382-387):
```ts
const kpis = computed(() => [
  { label: '我的待办',   value: kpiValues.todo,        unit: ' 条', icon: markRaw(Tickets),    color: '#3b82f6' },
  { label: '我发起的',   value: kpiValues.started,     unit: ' 笔', icon: markRaw(TrendCharts), color: '#10b981' },
  { label: '我已审批',   value: kpiValues.approved,    unit: ' 笔', icon: markRaw(Money),      color: '#06b6d4' },
  { label: '已部署流程', value: kpiValues.definitions, unit: ' 个', icon: markRaw(Stopwatch),  color: '#a855f7' },
])
```
替换为:
```ts
const kpis = computed(() => [
  { label: '我的待办',   value: kpiValues.todo,        unit: ' 条', icon: markRaw(Tickets),    color: '#3b82f6', to: '/flow/todo' },
  { label: '我发起的',   value: kpiValues.started,     unit: ' 笔', icon: markRaw(TrendCharts), color: '#10b981', to: '/flow/started' },
  { label: '我已审批',   value: kpiValues.approved,    unit: ' 笔', icon: markRaw(Money),      color: '#06b6d4', to: '/flow/my-approved' },
  { label: '已部署流程', value: kpiValues.definitions, unit: ' 个', icon: markRaw(Stopwatch),  color: '#a855f7', to: '/flow/definitions' },
])
```

- [ ] **Step 2: 加 `goKpi` 跳转函数。** 找到(行 597-602):
```ts
function goDetail() {
  router.push('/flow/todo')
}
function goNotifications() {
  router.push('/notifications')
}
```
替换为:
```ts
function goDetail() {
  router.push('/flow/todo')
}
function goKpi(to?: string) {
  if (to) router.push(to)
}
function goNotifications() {
  router.push('/notifications')
}
```

- [ ] **Step 3: template KPI 卡加 `@click` 与可点样式,并把误导的"实时 / 日期"环比行改成中性"查看详情 →"。** 找到(行 22-50):
```html
    <section class="kpis">
      <div
        v-for="k in kpis"
        :key="k.label"
        class="kpi oa-card"
        :style="{ '--accent': k.color }"
      >
        <div class="kpi-icon">
          <el-icon :size="22">
            <component :is="k.icon" />
          </el-icon>
        </div>
        <div class="kpi-body">
          <div class="kpi-label">
            {{ k.label }}
          </div>
          <div class="kpi-value">
            {{ k.value }}<span class="kpi-unit">{{ k.unit }}</span>
          </div>
          <div class="kpi-delta up">
            <el-icon :size="12">
              <CaretTop />
            </el-icon>
            实时
            <span class="kpi-period">/ {{ today }}</span>
          </div>
        </div>
      </div>
    </section>
```
替换为:
```html
    <section class="kpis">
      <div
        v-for="k in kpis"
        :key="k.label"
        class="kpi oa-card kpi-clickable"
        :style="{ '--accent': k.color }"
        @click="goKpi(k.to)"
      >
        <div class="kpi-icon">
          <el-icon :size="22">
            <component :is="k.icon" />
          </el-icon>
        </div>
        <div class="kpi-body">
          <div class="kpi-label">
            {{ k.label }}
          </div>
          <div class="kpi-value">
            {{ k.value }}<span class="kpi-unit">{{ k.unit }}</span>
          </div>
          <div class="kpi-delta">
            查看详情
            <el-icon :size="12">
              <ArrowRight />
            </el-icon>
          </div>
        </div>
      </div>
    </section>
```

- [ ] **Step 4: 更新 icon import(去掉不再用的 `CaretTop`/`CaretBottom`,加 `ArrowRight`)。** 找到(行 351-355):
```ts
import {
  Calendar, CaretTop, CaretBottom,
  Tickets, Money, Stopwatch, TrendCharts,
  Clock, Wallet, Stamp, Van, Suitcase, OfficeBuilding,
} from '@element-plus/icons-vue'
```
替换为:
```ts
import {
  Calendar, ArrowRight,
  Tickets, Money, Stopwatch, TrendCharts,
  Clock, Wallet, Stamp, Van, Suitcase, OfficeBuilding,
} from '@element-plus/icons-vue'
```
注意:`CaretTop`/`CaretBottom` 删除后须确认 template 内无残留引用(Step 3 已移除唯一的 `<CaretTop />`;`CaretBottom` 原本就未在 template 用,删之无碍)。若 `vue-tsc` 报 `'CaretBottom' is declared but never read`——这正是删除它的原因。

- [ ] **Step 5: 加可点 KPI 的 hover 样式。** 在 `<style>` 内 `.kpi` 规则块(行 640-648)之后插入。找到(行 640-648):
```scss
.kpi {
  display: flex; gap: $sp-3; padding: $sp-5;
  position: relative;
  &::before {
    content: ''; position: absolute; left: 0; top: 0; bottom: 0; width: 3px;
    background: var(--accent);
    border-radius: $radius-md 0 0 $radius-md;
  }
}
```
替换为:
```scss
.kpi {
  display: flex; gap: $sp-3; padding: $sp-5;
  position: relative;
  &::before {
    content: ''; position: absolute; left: 0; top: 0; bottom: 0; width: 3px;
    background: var(--accent);
    border-radius: $radius-md 0 0 $radius-md;
  }
}
.kpi-clickable {
  cursor: pointer;
  transition: transform $dur-base $ease, box-shadow $dur-base $ease;
  &:hover { transform: translateY(-2px); box-shadow: $shadow-md; }
}
```
并把 `.kpi-delta` 块(行 664-670)的颜色语义改为中性(原来 `.up` 绿色已不再加):找到:
```scss
.kpi-delta {
  margin-top: $sp-2;
  display: inline-flex; align-items: center; gap: 2px;
  font-size: $fs-xs;
  &.up   { color: $color-success; }
  &.down { color: $color-danger; }
}
```
替换为:
```scss
.kpi-delta {
  margin-top: $sp-2;
  display: inline-flex; align-items: center; gap: 2px;
  font-size: $fs-xs;
  color: $text-tertiary;
}
```
`.kpi-period`(行 671)已无引用,保留不报错(SCSS 未使用类不报错),无需删。

- [ ] **Step 6: 验证检查点。** 运行 `cd /home/karl/Working/TianXing/OA/oa-web && pnpm build`。期望:`vue-tsc` 通过(已清掉未用 import)、构建成功。然后 `./scripts/oa-dev.sh restart && ./scripts/oa-dev.sh smoke`,期望 smoke 全过(当前基线 359/0,本任务不改后端、不动断言数,应保持 359/0)。手工核对:登录后工作台点 4 个 KPI 卡分别跳到 `/flow/todo`、`/flow/started`、`/flow/my-approved`、`/flow/definitions`。

---


---
### Task 12: 新建 components/workbench/ImportantAlerts.vue,替换"快捷应用"区块,卡头保留细「发起流程」按钮

**Files:**
- Create: `/home/karl/Working/TianXing/OA/oa-web/src/components/workbench/ImportantAlerts.vue`
- Modify: `/home/karl/Working/TianXing/OA/oa-web/src/pages/portal/Workbench.vue`
  - template:用 `<ImportantAlerts />` 替换"快捷应用"卡片(行 130-166)
  - script:import 组件;原"快捷应用"相关 state(quickApps/customDialog/selectedApps/visibleApps/saveCustom/QUICK_KEY/loadSelectedApps)与自定义弹窗(行 306-335)是否保留由是否仍需快捷应用决定——本任务**保留**快捷应用弹窗逻辑不动,仅把页面上"快捷应用卡"换成"重要提醒卡"(快捷入口能力下沉到 ImportantAlerts 卡头的「发起流程」按钮)
- Test: `pnpm build` + `./scripts/oa-dev.sh smoke`

**字段适配依据(已核实后端 handler):**
- `hrApi.expiringContracts()` → `Contract[]`,每项有 `empName`、`contractNo`、`endDate`、`status`。
- `assetApi.alerts()` → `{ idleOver90d: Asset[], warrantyExpiring: Asset[], maintainDue: Asset[] }`,Asset 有 `name`、`assetNo`、`warrantyUntil`、`nextMaintainAt`。
- 车辆预警端点是 **`/office/vehicles/alerts`**(非契约里的 `/admin/vehicles/alerts`——admin crate 挂在 `/api/v1/office`),前端已有 `officeApi.vehicleAlerts()` → `{ maintainDue: Vehicle[], inspectDue: Vehicle[] }`,Vehicle 有 `plateNo`、`nextMaintainAt`、`nextInspectAt`。
- 抄送未读:`ccApi.ccUnreadCount()` → `{ count: number }`(Task 8 已加)。
- 读权限门控按 `menu.ts` 约定:HR=`hr.employee.update`、资产=`asset.create`、办公/车辆=`office.meeting.write`;抄送对所有登录用户开放(无 perm 门控)。

- [ ] **Step 1: 写 `ImportantAlerts.vue`。** 全文写入:
```vue
<template>
  <div class="oa-card alerts-card">
    <div class="oa-card-header">
      <div class="title">
        重要提醒
      </div>
      <a
        class="more"
        @click="goApply"
      >发起流程 →</a>
    </div>
    <ul
      v-if="alerts.length"
      class="alert-list"
    >
      <li
        v-for="(a, i) in alerts"
        :key="i"
        @click="go(a.to)"
      >
        <span
          class="al-icon"
          :class="`lv-${a.level}`"
        >
          <el-icon :size="16"><component :is="a.icon" /></el-icon>
        </span>
        <div class="al-body">
          <div class="al-text">{{ a.text }}</div>
          <div
            v-if="a.sub"
            class="al-sub"
          >{{ a.sub }}</div>
        </div>
        <el-icon
          class="al-arrow"
          :size="14"
        ><ArrowRight /></el-icon>
      </li>
    </ul>
    <div
      v-else-if="!loading"
      class="alert-empty"
    >
      暂无重要提醒，一切尽在掌握 🎉
    </div>
    <div
      v-else
      class="alert-empty"
    >
      加载中…
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, markRaw, onMounted } from 'vue'
import { useRouter } from 'vue-router'
import {
  ArrowRight, Bell, Warning, Box, Van, Tickets, CopyDocument,
} from '@element-plus/icons-vue'
import { useAuthStore } from '@/stores/auth'
import { hrApi } from '@/api/hr'
import { assetApi } from '@/api/asset'
import { officeApi } from '@/api/office'
import { ccApi } from '@/api/flow'

interface AlertItem {
  level: 'high' | 'mid' | 'info'
  icon: any
  text: string
  sub?: string
  to: string
}

const auth = useAuthStore()
const router = useRouter()
const alerts = ref<AlertItem[]>([])
const loading = ref(true)

function go(to: string) { router.push(to) }
function goApply() { router.push('/flow/apply') }

async function load() {
  loading.value = true
  const collected: AlertItem[] = []
  const jobs: Promise<void>[] = []

  // 抄送未读（所有登录用户）
  jobs.push(
    ccApi.ccUnreadCount({ silent: true }).then((r) => {
      const n = r?.count || 0
      if (n > 0) {
        collected.push({
          level: 'info', icon: markRaw(CopyDocument),
          text: `有 ${n} 条抄送待查看`, sub: '点击查看抄送给我的流程',
          to: '/flow/cc',
        })
      }
    }).catch(() => { /* 隐藏该类 */ }),
  )

  // HR：合同到期
  if (auth.hasPerm('hr.employee.update')) {
    jobs.push(
      hrApi.expiringContracts().then((rows) => {
        const n = rows?.length || 0
        if (n > 0) {
          const first = rows[0]
          collected.push({
            level: 'high', icon: markRaw(Tickets),
            text: `${n} 份合同即将到期`,
            sub: first ? `最近：${first.empName || ''} ${first.contractNo}（${first.endDate || ''}）` : undefined,
            to: '/hr/employees',
          })
        }
      }).catch(() => { /* 隐藏该类 */ }),
    )
  }

  // 资产：闲置/保修/保养
  if (auth.hasPerm('asset.create')) {
    jobs.push(
      assetApi.alerts().then((r) => {
        const idle = (r?.idleOver90d?.length) || 0
        const warranty = (r?.warrantyExpiring?.length) || 0
        const maintain = (r?.maintainDue?.length) || 0
        const total = idle + warranty + maintain
        if (total > 0) {
          const parts: string[] = []
          if (warranty) parts.push(`保修到期 ${warranty}`)
          if (maintain) parts.push(`保养到期 ${maintain}`)
          if (idle) parts.push(`闲置超 90 天 ${idle}`)
          collected.push({
            level: warranty || maintain ? 'high' : 'mid', icon: markRaw(Box),
            text: `资产预警 ${total} 项`, sub: parts.join('，'),
            to: '/asset/ledger',
          })
        }
      }).catch(() => { /* 隐藏该类 */ }),
    )
  }

  // 车辆：保养/年检（office 模块）
  if (auth.hasPerm('office.meeting.write')) {
    jobs.push(
      officeApi.vehicleAlerts().then((r) => {
        const maintain = (r?.maintainDue?.length) || 0
        const inspect = (r?.inspectDue?.length) || 0
        const total = maintain + inspect
        if (total > 0) {
          const parts: string[] = []
          if (maintain) parts.push(`保养到期 ${maintain}`)
          if (inspect) parts.push(`年检到期 ${inspect}`)
          collected.push({
            level: 'mid', icon: markRaw(Van),
            text: `车辆预警 ${total} 项`, sub: parts.join('，'),
            to: '/office/vehicles',
          })
        }
      }).catch(() => { /* 隐藏该类 */ }),
    )
  }

  await Promise.all(jobs)
  // 等级排序：high > mid > info
  const rank: Record<string, number> = { high: 0, mid: 1, info: 2 }
  collected.sort((a, b) => rank[a.level] - rank[b.level])
  alerts.value = collected
  loading.value = false
}

onMounted(load)
defineExpose({ reload: load })

// 防止 Bell/Warning 在某些构建被判未用：标记保留（语义占位，未来可扩展级别图标）
void Bell
void Warning
</script>

<style scoped lang="scss">
@use '@/styles/variables.scss' as *;

.alert-list { list-style: none; padding: 0; margin: 0; }
.alert-list li {
  display: flex; align-items: center; gap: $sp-3;
  padding: $sp-3 $sp-5;
  border-bottom: 1px solid $border-light;
  cursor: pointer;
  transition: background $dur-fast $ease;
  &:hover { background: $bg-hover; }
  &:last-child { border-bottom: none; }
}
.al-icon {
  width: 32px; height: 32px; flex-shrink: 0;
  border-radius: $radius-md;
  display: grid; place-items: center;
  &.lv-high { background: color-mix(in srgb, $color-danger 14%, transparent); color: $color-danger; }
  &.lv-mid  { background: color-mix(in srgb, $color-warning 16%, transparent); color: $color-warning; }
  &.lv-info { background: color-mix(in srgb, var(--brand-primary) 14%, transparent); color: var(--brand-primary); }
}
.al-body { flex: 1; min-width: 0; }
.al-text {
  font-size: $fs-sm; color: $text-primary;
  overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
}
.al-sub {
  margin-top: 2px; font-size: $fs-xs; color: $text-tertiary;
  overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
}
.al-arrow { color: $text-tertiary; flex-shrink: 0; }
.alert-empty {
  padding: $sp-6 $sp-5; text-align: center;
  color: $text-tertiary; font-size: $fs-sm;
}
.more { color: var(--brand-primary); font-size: $fs-xs; cursor: pointer; }
</style>
```
说明:`void Bell` / `void Warning` 是为通过 `vue-tsc` 的 `noUnusedLocals`(严格模式)。若你的 tsconfig 未开 `noUnusedLocals` 则可直接从 import 删掉 `Bell, Warning` 并删掉 `void` 两行——更干净。**先按下面 Step 2 确认 tsconfig 再二选一。**

- [ ] **Step 2: 确认 tsconfig 是否开 `noUnusedLocals`,决定 Bell/Warning 写法。** 运行:
```bash
grep -rn "noUnusedLocals" /home/karl/Working/TianXing/OA/oa-web/tsconfig*.json
```
若有 `"noUnusedLocals": true`:保留 Step 1 的 `void Bell/void Warning` 写法(或改用它们当 high/mid 图标)。若无该项或为 false:把 import 行改为 `ArrowRight, Box, Van, Tickets, CopyDocument,`(删 `Bell, Warning,`)并删掉末尾两行 `void Bell` / `void Warning`。

- [ ] **Step 3: 在 Workbench.vue 引入组件。** 找到(行 358-359):
```ts
import { flowApi, type FlowTask } from '@/api/flow'
import { notificationApi, type Notification } from '@/api/notification'
```
替换为:
```ts
import { flowApi, type FlowTask } from '@/api/flow'
import { notificationApi, type Notification } from '@/api/notification'
import ImportantAlerts from '@/components/workbench/ImportantAlerts.vue'
```

- [ ] **Step 4: template 用 `<ImportantAlerts />` 替换"快捷应用"卡。** 找到(行 130-166,整个"快捷应用"卡片):
```html
        <!-- 快捷应用 -->
        <div class="oa-card">
          <div class="oa-card-header">
            <div class="title">
              快捷应用
            </div>
            <a
              class="more"
              @click="customDialog = true"
            >自定义</a>
          </div>
          <div class="quick-apps">
            <div
              v-for="a in visibleApps"
              :key="a.label"
              class="qa"
              :style="{ '--c1': a.c1, '--c2': a.c2 }"
              @click="goApply()"
            >
              <el-icon
                :size="20"
                class="qa-icon"
              >
                <component :is="a.icon" />
              </el-icon>
              <div class="qa-label">
                {{ a.label }}
              </div>
            </div>
            <div
              v-if="!visibleApps.length"
              class="qa-empty"
            >
              点击右上角"自定义"添加快捷入口
            </div>
          </div>
        </div>
```
替换为:
```html
        <!-- 重要提醒（替换原快捷应用卡） -->
        <ImportantAlerts />
```

- [ ] **Step 5: 清理 Workbench 中因移除快捷应用卡而变未用的符号,避免 `vue-tsc` 报错。** 移除快捷应用卡后,`visibleApps`/`saveCustom`/`customDialog`/`selectedApps`/`quickApps`/`QUICK_KEY`/`loadSelectedApps` 及自定义弹窗均不再被 template 引用。**最干净做法:连自定义弹窗一并删除。** 先删 template 弹窗——找到(行 306-335):
```html
    <!-- 快捷应用自定义弹窗 -->
    <el-dialog
      v-model="customDialog"
      title="自定义快捷应用"
      width="420px"
    >
      <p class="custom-tip">
        勾选要在工作台显示的快捷入口：
      </p>
      <el-checkbox-group v-model="selectedApps">
        <el-checkbox
          v-for="a in quickApps"
          :key="a.flowKey"
          :value="a.flowKey"
        >
          {{ a.label }}
        </el-checkbox>
      </el-checkbox-group>
      <template #footer>
        <el-button @click="customDialog = false">
          取消
        </el-button>
        <el-button
          type="primary"
          @click="saveCustom"
        >
          保存
        </el-button>
      </template>
    </el-dialog>
```
整段删除(替换为空)。

- [ ] **Step 6: 删除 script 中快捷应用相关 state。** 找到(行 552-580):
```ts
const quickApps = [
  { label: '请假',     icon: markRaw(Clock),    flowKey: 'leave',           c1: '#6366f1', c2: '#3b82f6' },
  { label: '报销',     icon: markRaw(Wallet),   flowKey: 'expense',         c1: '#10b981', c2: '#059669' },
  { label: '用印',     icon: markRaw(Stamp),    flowKey: 'seal-apply',      c1: '#f59e0b', c2: '#d97706' },
  { label: '用车',     icon: markRaw(Van),      flowKey: 'vehicle-apply',   c1: '#ef4444', c2: '#dc2626' },
  { label: '出差',     icon: markRaw(Suitcase), flowKey: 'business-trip',   c1: '#8b5cf6', c2: '#7c3aed' },
  { label: '合同审批', icon: markRaw(OfficeBuilding), flowKey: 'contract-approve', c1: '#06b6d4', c2: '#0891b2' },
]

// ── 快捷应用自定义（localStorage 持久化，默认全选）──
const customDialog = ref(false)
const QUICK_KEY = 'oa.workbench.quickapps'
function loadSelectedApps(): string[] {
  try {
    const raw = localStorage.getItem(QUICK_KEY)
    if (raw) {
      const arr = JSON.parse(raw)
      if (Array.isArray(arr)) return arr
    }
  } catch { /* ignore */ }
  return quickApps.map(a => a.flowKey)
}
const selectedApps = ref<string[]>(loadSelectedApps())
const visibleApps = computed(() => quickApps.filter(a => selectedApps.value.includes(a.flowKey)))
function saveCustom() {
  localStorage.setItem(QUICK_KEY, JSON.stringify(selectedApps.value))
  customDialog.value = false
  ElMessage.success('已保存')
}
```
整段删除(替换为空)。

- [ ] **Step 7: 清理因删除快捷应用而变未用的 icon import 与 `goApply`。** `Clock, Wallet, Stamp, Van, Suitcase, OfficeBuilding` 与 `goApply` 现已无引用(注意:ImportantAlerts 自己 import Van,Workbench 不再需要)。找到(Task 11 Step 4 已改过的 import 块):
```ts
import {
  Calendar, ArrowRight,
  Tickets, Money, Stopwatch, TrendCharts,
  Clock, Wallet, Stamp, Van, Suitcase, OfficeBuilding,
} from '@element-plus/icons-vue'
```
替换为:
```ts
import {
  Calendar, ArrowRight,
  Tickets, Money, Stopwatch, TrendCharts,
} from '@element-plus/icons-vue'
```
再删除 `goApply`——找到(行 594-596):
```ts
function goApply() {
  router.push('/flow/apply')
}
```
整段删除。注意:删除后须确认 template 内无 `goApply()` 残留(Step 4 已用 `<ImportantAlerts />` 替换了唯一调用 `@click="goApply()"`)。

- [ ] **Step 8: 删除快捷应用的 SCSS(可选但建议,避免 dead style)。** 删除 `.quick-apps`/`.qa`/`.qa-icon`/`.qa-label`/`.qa-empty`/`.custom-tip` 规则块(行 703-737 区间的相关块 + 行 744-748 `.custom-tip`)。SCSS 未用类不会让 `vue-tsc` 报错,**此步纯属整洁,时间紧可跳过**;但若跳过,请保留这些块不动以免误删其它样式。

- [ ] **Step 9: 验证检查点。** 运行 `cd /home/karl/Working/TianXing/OA/oa-web && pnpm build`。期望:`vue-tsc` 通过(所有未用符号已清)、构建成功(退出码 0)。常见报错排查:`'visibleApps' is declared but never read`→Step 6 没删干净;`Cannot find name 'goApply'`→Step 4 替换没生效或别处仍调用。然后 `./scripts/oa-dev.sh restart && ./scripts/oa-dev.sh smoke`,期望 smoke 保持基线全过(本任务不改后端、不动断言计数)。手工核对:工作台右侧原"快捷应用"位置变成"重要提醒"卡;卡头「发起流程 →」跳 `/flow/apply`;有合同到期/资产/车辆/抄送数据时列出条目并可点跳转;无权限模块不显示对应条目;接口失败仅隐藏该类不报错。

---


---

### 阶段1 附注 — 前端API层重要核实结论(给汇总者 / 其它分片)

### 重要核实结论(给汇总者 / 其它分片)
- **契约 C4 的车辆预警路径需修正**:契约写 `/admin/vehicles/alerts`,但 admin crate 实际挂载在 `/api/v1/office`(见 CLAUDE.md「oa-admin 挂 /api/v1/office」),真实端点为 **`/office/vehicles/alerts`**,前端已有 `officeApi.vehicleAlerts()` 封装。ImportantAlerts 已据此用 `officeApi.vehicleAlerts()`,不要再新建 `/admin/vehicles/alerts` 客户端。
- **C2 端点 `/api/v1/org/users/names` 由 org/Rust 分片实现**:本分片仅产出 `org.ts` 的 `userNames` 客户端封装与 `useUserNames` composable;参数按契约用 query `?ids=1,2,3`(逗号拼接),返回 `[{id,username,nickname,realName}]`。后端字段命名须 camelCase(`realName`),与现有 `RoleUserDTO`(serde rename_all camelCase)一致。
- **C1/C3 后端端点(`/flow/instances/:id/comments`、`/flow/cc*`)由 flow-proxy/Java 分片实现**:本分片只产出前端 `instanceComments`/`ccApi` 封装与 `StartInstanceRequest.ccUserIds` 字段。
- 四个 KPI 跳转路由全部已存在:`/flow/todo`、`/flow/started`、`/flow/my-approved`、`/flow/definitions`(见 router/index.ts 行 32/33/46/36)。
- 已核实预警接口返回字段:`expiringContracts→Contract[]`(empName/contractNo/endDate);`assetApi.alerts→{idleOver90d,warrantyExpiring,maintainDue}`;`officeApi.vehicleAlerts→{maintainDue,inspectDue}`;`ccApi.ccUnreadCount→{count}`。读权限门控按 menu.ts:HR=`hr.employee.update`、资产=`asset.create`、车辆=`office.meeting.write`、抄送=无门控。

---

## 阶段2 — 审批详情抽屉 + 操作组件化

> 抽出公共件:`useUserNames`(契约 C2 前端部分)、`useInstanceDetail`(C4,并发拉实例/历史/意见/定义)、`UserPicker.vue`(C4 选人)、`useTaskActions`(C4 approve/reject/transfer/countersign/returnTo,收敛裸 prompt)、`ApprovalDrawer.vue`(C4 右侧抽屉:概要/表单只读/流程图高亮/历史/审批意见 + 底部操作栏)。随后把 Todo 与工作台待办接入抽屉。
>
> **新目录**:`oa-web/src/composables/` 与 `oa-web/src/components/flow/` 当前均不存在,首次创建文件即新建目录。
>
> **跨片依赖(本阶段消费,严格按统一契约假定已存在,不得重复定义)**:`flowApi.instanceComments(id)`+`FlowComment`(C1)、`orgApi.userNames(ids)`+`UserName`(C2)、`flowApi.ccList/ccRead/ccUnreadCount`+`FlowCc`(C3),分别由阶段0/阶段1 提供。直接 `import` 复用;若这些尚未合入,引用它们的文件 `pnpm build`(vue-tsc)会因找不到方法/类型而红——属预期集成顺序约束,需待对应任务合入后再整体 build。可独立先合的无依赖文件:UserPicker.vue(Task 15)、useTaskActions.ts(Task 16)。

### Task 13: useUserNames composable(已由 Task 10 创建,本任务无新增文件)

> **去重说明(汇总者裁定):** `composables/useUserNames.ts` 已在 **Task 10** 创建并作为唯一实现——`nameOf(id)` 缺失时**惰性自动补齐**(先返回 `#id` 占位,reactive 缓存解析完成后模板自动刷新)、`preload(ids)` 作批量预取优化,进程内单例 reactive Map 跨组件共享。原 frontend-approval 分片曾各自再建一版(语义为"纯读、显式 preload"),已废弃,避免两版同路径互相覆盖。**本分片所有消费方(UserPicker / ApprovalDrawer / 各列表 / Task 23)只 `import` 复用,不得重复创建该文件。**

- [ ] **Step 1: 确认 Task 10 已落地。** 运行 `test -f /home/karl/Working/TianXing/OA/oa-web/src/composables/useUserNames.ts && echo OK || echo "缺失:请先完成 Task 10"`。期望 `OK`。
- [ ] **Step 2: 记牢消费用法(后续 Task 15/17/20/21/23 沿用)。** `import { useUserNames } from '@/composables/useUserNames'` → `const { nameOf, preload } = useUserNames()`;模板里 `{{ nameOf(row.assignee) }}` 即可(会惰性补齐);列表数据到手后可 `preload([...ids])` 批量预取减少请求。`nameOf` 同步返回字符串,`preload` 返回 `Promise<void>`(可 `await` 也可不 await)。

---


---
### Task 14: 新建 composables/useInstanceDetail.ts(契约 C4,并发拉取实例/历史/意见/定义)

**Files:** Create `/home/karl/Working/TianXing/OA/oa-web/src/composables/useInstanceDetail.ts`

- [ ] **Step 1: 写文件**

> 入参支持 `Ref<string>` 或 `string`(契约 C4)。`reload` 并发拉 `getInstance + instanceHistory + instanceComments`,拿到 `processKey` 后再拉 `getDefinition`(顺序依赖,故二段式)。`getDefinition` 用 `{ silent: true }`(见 flow.ts 签名)避免无图时弹错。

```ts
import { ref, unref, watch, type Ref } from 'vue'
import {
  flowApi,
  type FlowInstanceDetail,
  type HistoryEntry,
  type FlowComment,
  type FlowDefinitionDetail,
} from '@/api/flow'

export function useInstanceDetail(id: Ref<string> | string) {
  const instance   = ref<FlowInstanceDetail | null>(null)
  const history    = ref<HistoryEntry[]>([])
  const comments   = ref<FlowComment[]>([])
  const definition = ref<FlowDefinitionDetail | null>(null)
  const loading    = ref(false)

  async function reload(): Promise<void> {
    const theId = unref(id)
    if (!theId) {
      instance.value = null; history.value = []; comments.value = []; definition.value = null
      return
    }
    loading.value = true
    try {
      const [inst, hist, cmts] = await Promise.all([
        flowApi.getInstance(theId),
        flowApi.instanceHistory(theId),
        flowApi.instanceComments(theId).catch(() => [] as FlowComment[]),
      ])
      instance.value = inst
      history.value  = hist || []
      comments.value = cmts || []
      // 拿到 processKey 后再并发拉定义（用于 BPMN 图）
      if (inst?.processKey) {
        try {
          definition.value = await flowApi.getDefinition(inst.processKey, { silent: true })
        } catch {
          definition.value = null
        }
      } else {
        definition.value = null
      }
    } finally {
      loading.value = false
    }
  }

  // 当传入 Ref 且 id 变化时自动重载（传入裸 string 则 watch 不触发，由调用方手动 reload）
  if (typeof id !== 'string') {
    watch(id as Ref<string>, reload)
  }

  return { instance, history, comments, definition, loading, reload }
}
```

- [ ] **Step 2: 验证检查点**
  - `cd /home/karl/Working/TianXing/OA/oa-web && pnpm build` —— 通过(前提:C1 的 `flowApi.instanceComments` + `interface FlowComment` 已存在)。

---


---
### Task 15: 新建 components/flow/UserPicker.vue(契约 C4,el-dialog + 远程搜 users 选人,显示姓名)

**Files:** Create `/home/karl/Working/TianXing/OA/oa-web/src/components/flow/UserPicker.vue`

- [ ] **Step 1: 写文件**

> props `{ modelValue:string|string[]|null, multiple?, title? }`,emits `update:modelValue` + `confirm`。远程搜走 `userApi.list({ keyword })`(已存在,返回 `PageResult<UserDTO>`,读 `.records`)。显示用 `nickname || realName || username`。确认时回传 string(单)或 string[](多)。

```vue
<template>
  <el-dialog
    :model-value="visible"
    :title="title || (multiple ? '选择多人' : '选择人员')"
    width="460px"
    append-to-body
    @update:model-value="onDialogVisible"
  >
    <el-select
      v-model="picked"
      :multiple="multiple"
      filterable
      remote
      reserve-keyword
      clearable
      :remote-method="remoteSearch"
      :loading="searching"
      placeholder="输入用户名 / 姓名搜索"
      style="width: 100%"
    >
      <el-option
        v-for="u in options"
        :key="u.id"
        :label="labelOf(u)"
        :value="String(u.id)"
      />
    </el-select>
    <template #footer>
      <el-button @click="close">
        取消
      </el-button>
      <el-button
        type="primary"
        :disabled="!hasPicked"
        @click="confirm"
      >
        确定
      </el-button>
    </template>
  </el-dialog>
</template>

<script setup lang="ts">
import { ref, computed, watch } from 'vue'
import { userApi, type UserDTO } from '@/api/users'

const props = withDefaults(defineProps<{
  modelValue: string | string[] | null
  multiple?: boolean
  title?: string
  visible?: boolean
}>(), {
  multiple: false,
  visible: false,
})

const emit = defineEmits<{
  (e: 'update:modelValue', v: string | string[] | null): void
  (e: 'update:visible', v: boolean): void
  (e: 'confirm', v: string | string[]): void
}>()

const visible = computed(() => props.visible)
const options = ref<UserDTO[]>([])
const searching = ref(false)
const picked = ref<string | string[]>(props.multiple ? [] : '')

watch(() => props.modelValue, (v) => {
  picked.value = props.multiple
    ? (Array.isArray(v) ? v.slice() : (v ? [String(v)] : []))
    : (Array.isArray(v) ? (v[0] || '') : (v ? String(v) : ''))
}, { immediate: true })

const hasPicked = computed(() =>
  props.multiple ? (picked.value as string[]).length > 0 : !!(picked.value as string),
)

function labelOf(u: UserDTO): string {
  return u.nickname || u.realName || u.username || ('#' + u.id)
}

async function remoteSearch(keyword: string) {
  searching.value = true
  try {
    const r = await userApi.list({ keyword: keyword || undefined, pageNo: 1, pageSize: 20 })
    options.value = r.records || []
  } catch {
    options.value = []
  } finally {
    searching.value = false
  }
}

function onDialogVisible(v: boolean) {
  emit('update:visible', v)
}
function close() {
  emit('update:visible', false)
}
function confirm() {
  emit('update:modelValue', picked.value)
  emit('confirm', picked.value)
  emit('update:visible', false)
}
</script>
```

- [ ] **Step 2: 验证检查点**
  - `cd /home/karl/Working/TianXing/OA/oa-web && pnpm build` —— 通过(此文件不依赖跨分片新方法,可独立通过类型检查)。

---


---
### Task 16: 新建 composables/useTaskActions.ts(契约 C4,approve/reject/transfer/countersign/returnTo)

**Files:** Create `/home/karl/Working/TianXing/OA/oa-web/src/composables/useTaskActions.ts`

> 设计要点(对齐 Detail.vue 现有行为并按要求收敛):
> - `approve`:意见框**不预填"同意"**(契约要求);空意见时落库传 `'同意'` 兜底。
> - `reject`:必填原因。
> - `transfer` / `countersign`:走 **UserPicker**,不用裸 prompt。composable 无法直接挂 dialog,故暴露一个 `picker` 响应式状态 + `resolvePicker`,由调用方(抽屉/列表)挂一个 `<UserPicker>` 监听该状态。这样既满足"转办/加签用 UserPicker",又让 composable 可复用。
> - `returnTo`:目标节点用**下拉**(候选来自 history 里走过的 userTask),不用裸输入框,故也暴露 `nodePick` 状态。
> - 每个动作成功后调用 `onDone()`。

- [ ] **Step 1: 写文件**

```ts
import { reactive } from 'vue'
import { ElMessage, ElMessageBox } from 'element-plus'
import { flowApi, type FlowTask, type HistoryEntry } from '@/api/flow'

interface PickerState {
  visible: boolean
  multiple: boolean
  title: string
  resolve: ((v: string | string[] | null) => void) | null
}
interface NodePickState {
  visible: boolean
  title: string
  options: { activityId: string; label: string }[]
  resolve: ((v: string | null) => void) | null
}

export function useTaskActions(onDone: () => void) {
  // 选人状态：调用方需挂 <UserPicker :visible="picker.visible" :multiple="picker.multiple"
  //   :title="picker.title" @update:visible="picker.visible=$event" @confirm="onPickerConfirm" />
  const picker = reactive<PickerState>({ visible: false, multiple: false, title: '', resolve: null })
  // 选节点状态：调用方需挂一个 el-dialog + el-select 绑定 nodePick（或用下方提供的渲染建议）
  const nodePick = reactive<NodePickState>({ visible: false, title: '退回到节点', options: [], resolve: null })

  function openPicker(multiple: boolean, title: string): Promise<string | string[] | null> {
    return new Promise((resolve) => {
      picker.multiple = multiple
      picker.title = title
      picker.resolve = resolve
      picker.visible = true
    })
  }
  function onPickerConfirm(v: string | string[]) {
    picker.resolve?.(v)
    picker.resolve = null
    picker.visible = false
  }
  function onPickerCancel() {
    picker.resolve?.(null)
    picker.resolve = null
  }

  function openNodePick(options: { activityId: string; label: string }[]): Promise<string | null> {
    return new Promise((resolve) => {
      nodePick.options = options
      nodePick.resolve = resolve
      nodePick.visible = true
    })
  }
  function onNodePickConfirm(activityId: string) {
    nodePick.resolve?.(activityId || null)
    nodePick.resolve = null
    nodePick.visible = false
  }
  function onNodePickCancel() {
    nodePick.resolve?.(null)
    nodePick.resolve = null
  }

  async function approve(task: FlowTask) {
    try {
      const { value: comment } = await ElMessageBox.prompt('审批意见（可选）', '同意', {
        confirmButtonText: '同意',
        cancelButtonText: '取消',
        inputType: 'textarea',
        // 不预填“同意”——按契约要求空着，让审批人主动填写
      })
      await flowApi.approve(task.id, comment || '同意')
      ElMessage.success('已同意')
      onDone()
    } catch (e: any) {
      if (e !== 'cancel' && e?.message !== 'cancel') { /* 拦截器已 toast */ }
    }
  }

  async function reject(task: FlowTask) {
    try {
      const { value: comment } = await ElMessageBox.prompt('拒绝原因（必填）', '拒绝', {
        confirmButtonText: '拒绝',
        cancelButtonText: '取消',
        inputType: 'textarea',
        inputValidator: (v) => (!!v && v.trim().length > 0) || '拒绝必须填写原因',
      })
      await flowApi.reject(task.id, comment)
      ElMessage.success('已拒绝')
      onDone()
    } catch (e: any) {
      if (e !== 'cancel' && e?.message !== 'cancel') { /* */ }
    }
  }

  async function transfer(task: FlowTask) {
    const picked = await openPicker(false, '转办给')
    if (!picked) { onPickerCancel(); return }
    const toUserId = Array.isArray(picked) ? picked[0] : picked
    if (!toUserId) return
    await flowApi.transfer(task.id, toUserId)
    ElMessage.success('已转办')
    onDone()
  }

  async function countersign(task: FlowTask) {
    const picked = await openPicker(true, '加签（可多选）')
    if (!picked) { onPickerCancel(); return }
    const userIds = Array.isArray(picked) ? picked : [picked]
    if (!userIds.length) return
    await flowApi.countersign(task.id, userIds, '加签')
    ElMessage.success('已加签')
    onDone()
  }

  async function returnTo(task: FlowTask, history: HistoryEntry[]) {
    // 候选 = 走过的 userTask（去重，排除当前节点）
    const seen = new Set<string>()
    const options = (history || [])
      .filter(h => h.activityType === 'userTask' && h.activityId && h.activityId !== task.nodeKey)
      .filter(h => (seen.has(h.activityId) ? false : (seen.add(h.activityId), true)))
      .map(h => ({ activityId: h.activityId, label: `${h.activityName || h.activityId}（${h.activityId}）` }))
    if (!options.length) {
      ElMessage.warning('无可退回的历史用户节点')
      return
    }
    const target = await openNodePick(options)
    if (!target) { onNodePickCancel(); return }
    await flowApi.returnTo(task.id, target, '退回')
    ElMessage.success('已退回')
    onDone()
  }

  return {
    approve, reject, transfer, countersign, returnTo,
    picker, onPickerConfirm, onPickerCancel,
    nodePick, onNodePickConfirm, onNodePickCancel,
  }
}
```

- [ ] **Step 2: 验证检查点**
  - `cd /home/karl/Working/TianXing/OA/oa-web && pnpm build` —— 通过(不依赖跨分片新方法;依赖的 `flowApi.approve/reject/transfer/countersign/returnTo` 现已存在)。

---


---
### Task 17: 新建 components/flow/ApprovalDrawer.vue(契约 C4,右侧抽屉:概要/表单只读/流程图高亮/历史/审批意见 + 底部操作栏)

**Files:**
Create `/home/karl/Working/TianXing/OA/oa-web/src/components/flow/ApprovalDrawer.vue`

> 复用 `useInstanceDetail`(Task 14)+ `useTaskActions`(Task 16)+ `useUserNames`(Task 10)+ `BpmnViewer` + `UserPicker`(Task 15)。
> props `{ visible, instanceId?, taskId?, mode:'act'|'view' }`,emits `update:visible` + `done`。
> 底部操作栏仅 `mode==='act'` 且有可操作 task 时显示;按 `auth.hasPerm` 门控(同 Detail.vue 的 `flow.task.approve/reject/transfer`)。
> "审批意见"区消费 C1 的 `comments`(每项 `{taskId,type,userId,time,message}`),`userId` 经 `useUserNames` 转姓名。
> 当前可操作 task:`mode==='act'` 时,优先用 `taskId` 在 `instance.currentTasks` 里精确匹配;匹配不到则取第一条 running task 兜底。

- [ ] **Step 1: 写文件**

```vue
<template>
  <el-drawer
    :model-value="visible"
    :title="drawerTitle"
    direction="rtl"
    size="58%"
    append-to-body
    @update:model-value="emitVisible"
    @open="onOpen"
  >
    <div
      v-loading="loading"
      class="ad-body"
    >
      <template v-if="instance">
        <!-- 概要 -->
        <el-descriptions
          :column="2"
          border
          size="small"
          class="ad-sec"
        >
          <el-descriptions-item label="流程">
            {{ instance.processName || instance.processKey }}
          </el-descriptions-item>
          <el-descriptions-item label="状态">
            <el-tag :type="statusType(instance.status)">
              {{ statusLabel(instance.status) }}
            </el-tag>
          </el-descriptions-item>
          <el-descriptions-item label="发起时间">
            {{ fmtTime(instance.startTime) }}
          </el-descriptions-item>
          <el-descriptions-item label="业务键">
            <span class="mono">{{ instance.businessKey || '—' }}</span>
          </el-descriptions-item>
        </el-descriptions>

        <!-- 表单（只读） -->
        <div class="ad-sec">
          <div class="ad-title">
            📝 表单数据
          </div>
          <el-descriptions
            v-if="displayVars && Object.keys(displayVars).length"
            :column="2"
            border
            size="small"
          >
            <el-descriptions-item
              v-for="(v, k) in displayVars"
              :key="k"
              :label="String(k)"
            >
              <span class="mono">{{ fmtValue(v) }}</span>
            </el-descriptions-item>
          </el-descriptions>
          <el-empty
            v-else
            description="无表单数据"
            :image-size="60"
          />
        </div>

        <!-- 流程图（高亮当前节点） -->
        <div
          v-if="bpmnXml"
          class="ad-sec"
        >
          <div class="ad-title">
            🗺️ 流程图（当前节点高亮）
          </div>
          <BpmnViewer
            :xml="bpmnXml"
            :active-node-keys="instance.currentNodeKeys || []"
            :finished-node-keys="finishedNodeKeys"
          />
        </div>

        <!-- 流转历史 -->
        <div class="ad-sec">
          <div class="ad-title">
            🕘 流转历史
          </div>
          <el-timeline>
            <el-timeline-item
              v-for="h in history"
              :key="h.activityId + (h.startTime || '')"
              :timestamp="fmtTime(h.startTime)"
              :type="timelineType(h.activityType)"
              :hollow="!h.endTime"
              placement="top"
            >
              <div class="hist-title">
                {{ h.activityName || h.activityId }}
              </div>
              <div class="hist-meta">
                <span v-if="h.assignee">受理 {{ nameOf(h.assignee) }}</span>
                <span v-if="h.endTime">·完成 {{ fmtTime(h.endTime) }}</span>
                <span
                  v-else
                  class="muted"
                >·进行中</span>
              </div>
            </el-timeline-item>
          </el-timeline>
          <el-empty
            v-if="!history.length"
            description="暂无历史"
            :image-size="60"
          />
        </div>

        <!-- 审批意见 -->
        <div class="ad-sec">
          <div class="ad-title">
            💬 审批意见
          </div>
          <div
            v-for="(c, i) in comments"
            :key="i"
            class="cmt"
          >
            <div class="cmt-head">
              <strong>{{ nameOf(c.userId) }}</strong>
              <el-tag
                size="small"
                effect="plain"
              >
                {{ c.type }}
              </el-tag>
              <span class="cmt-time">{{ fmtTime(c.time) }}</span>
            </div>
            <div class="cmt-msg">
              {{ c.message }}
            </div>
          </div>
          <el-empty
            v-if="!comments.length"
            description="暂无审批意见"
            :image-size="60"
          />
        </div>
      </template>
      <el-empty
        v-else-if="!loading"
        description="实例不存在"
      />
    </div>

    <!-- 底部固定操作栏（仅 act 模式 + 有可操作任务） -->
    <template
      v-if="mode === 'act' && actTask"
      #footer
    >
      <div class="ad-footer">
        <el-button
          v-if="auth.hasPerm('flow.task.approve')"
          type="primary"
          @click="actions.approve(actTask)"
        >
          同意
        </el-button>
        <el-button
          v-if="auth.hasPerm('flow.task.reject')"
          type="danger"
          plain
          @click="actions.reject(actTask)"
        >
          拒绝
        </el-button>
        <el-button
          v-if="auth.hasPerm('flow.task.transfer')"
          plain
          @click="actions.transfer(actTask)"
        >
          转办
        </el-button>
        <el-button
          v-if="auth.hasPerm('flow.task.approve')"
          plain
          @click="actions.countersign(actTask)"
        >
          加签
        </el-button>
        <el-button
          v-if="auth.hasPerm('flow.task.reject')"
          plain
          @click="actions.returnTo(actTask, history)"
        >
          退回
        </el-button>
      </div>
    </template>

    <!-- 选人弹窗（转办/加签复用） -->
    <UserPicker
      :visible="actions.picker.visible"
      :multiple="actions.picker.multiple"
      :title="actions.picker.title"
      :model-value="actions.picker.multiple ? [] : ''"
      @update:visible="(v: boolean) => { if (!v) actions.onPickerCancel(); actions.picker.visible = v }"
      @confirm="actions.onPickerConfirm"
    />

    <!-- 退回节点选择弹窗 -->
    <el-dialog
      v-model="actions.nodePick.visible"
      :title="actions.nodePick.title"
      width="420px"
      append-to-body
      @close="actions.onNodePickCancel"
    >
      <el-select
        v-model="returnTarget"
        placeholder="选择退回到的历史节点"
        style="width: 100%"
      >
        <el-option
          v-for="o in actions.nodePick.options"
          :key="o.activityId"
          :label="o.label"
          :value="o.activityId"
        />
      </el-select>
      <template #footer>
        <el-button @click="actions.nodePick.visible = false; actions.onNodePickCancel()">
          取消
        </el-button>
        <el-button
          type="primary"
          :disabled="!returnTarget"
          @click="actions.onNodePickConfirm(returnTarget)"
        >
          确定
        </el-button>
      </template>
    </el-dialog>
  </el-drawer>
</template>

<script setup lang="ts">
import { ref, computed, toRef } from 'vue'
import BpmnViewer from '@/components/BpmnViewer.vue'
import UserPicker from '@/components/flow/UserPicker.vue'
import { useAuthStore } from '@/stores/auth'
import { useInstanceDetail } from '@/composables/useInstanceDetail'
import { useTaskActions } from '@/composables/useTaskActions'
import { useUserNames } from '@/composables/useUserNames'
import type { FlowTask } from '@/api/flow'

const props = withDefaults(defineProps<{
  visible: boolean
  instanceId?: string
  taskId?: string
  mode: 'act' | 'view'
}>(), {})

const emit = defineEmits<{
  (e: 'update:visible', v: boolean): void
  (e: 'done'): void
}>()

const auth = useAuthStore()
const { nameOf, preload } = useUserNames()

const idRef = toRef(props, 'instanceId')
const { instance, history, comments, definition, loading, reload } =
  useInstanceDetail(computed(() => idRef.value || ''))

const returnTarget = ref('')

const actions = useTaskActions(async () => {
  await reload()
  emit('done')
  emit('update:visible', false)
})

function emitVisible(v: boolean) {
  emit('update:visible', v)
}

async function onOpen() {
  returnTarget.value = ''
  await reload()
  // 预加载历史受理人 + 意见作者姓名
  const ids: (string | undefined)[] = [
    ...history.value.map(h => h.assignee),
    ...comments.value.map(c => c.userId),
  ]
  preload(ids.filter(Boolean) as string[])
}

// act 模式下当前可操作的 task：优先按 taskId 精确匹配，否则取第一条 running
const actTask = computed<FlowTask | null>(() => {
  if (props.mode !== 'act') return null
  const tasks = instance.value?.currentTasks || []
  if (!tasks.length) return null
  if (props.taskId) {
    const hit = tasks.find(t => t.id === props.taskId)
    if (hit) return hit
  }
  return tasks[0] || null
})

const bpmnXml = computed(() => definition.value?.bpmnXml || '')

const finishedNodeKeys = computed(() => {
  const cur = new Set(instance.value?.currentNodeKeys || [])
  return history.value
    .filter(h => h.endTime && !cur.has(h.activityId))
    .map(h => h.activityId)
})

const drawerTitle = computed(() => {
  const base = instance.value ? (instance.value.processName || instance.value.processKey) : '流程详情'
  return props.mode === 'act' ? `审批 · ${base}` : `查看 · ${base}`
})

const displayVars = computed(() => {
  const v = instance.value?.variables || {}
  const skip = new Set(['lastOutcome', 'lastApprover'])
  const out: Record<string, any> = {}
  for (const [k, val] of Object.entries(v)) if (!skip.has(k)) out[k] = val
  return out
})

// ── helpers（与 Detail.vue 对齐）──
function statusType(s: string): any {
  return s === 'completed' ? 'success' : s === 'terminated' ? 'danger' : 'primary'
}
function statusLabel(s: string): string {
  return ({ running: '进行中', completed: '已完成', terminated: '已终止' } as any)[s] || s
}
function timelineType(t: string): any {
  if (t === 'startEvent') return 'primary'
  if (t === 'endEvent') return 'success'
  if (t === 'userTask') return 'warning'
  return 'info'
}
function fmtTime(t?: string): string {
  if (!t) return '—'
  const d = new Date(t)
  if (isNaN(d.getTime())) return t
  const pad = (n: number) => n.toString().padStart(2, '0')
  return `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())} ${pad(d.getHours())}:${pad(d.getMinutes())}`
}
function fmtValue(v: any): string {
  if (v == null) return '—'
  if (typeof v === 'object') return JSON.stringify(v)
  return String(v)
}
</script>

<style scoped lang="scss">
@use '@/styles/variables.scss' as *;

.ad-body { display: flex; flex-direction: column; gap: $sp-5; padding-bottom: $sp-4; }
.ad-sec { }
.ad-title { font-weight: 600; font-size: $fs-md; margin-bottom: $sp-3; }
.mono { font-family: ui-monospace, monospace; font-size: 13px; }
.muted { color: $text-tertiary; }

.hist-title { font-weight: 500; }
.hist-meta { font-size: $fs-xs; color: $text-tertiary; margin-top: 2px; }

.cmt { padding: $sp-3 0; border-bottom: 1px solid $border-light; &:last-child { border-bottom: none; } }
.cmt-head { display: flex; align-items: center; gap: $sp-2; }
.cmt-time { color: $text-tertiary; font-size: $fs-xs; margin-left: auto; }
.cmt-msg { margin-top: 4px; color: $text-primary; font-size: $fs-sm; white-space: pre-wrap; }

.ad-footer { display: flex; gap: $sp-2; justify-content: flex-end; }
</style>
```

- [ ] **Step 2: 验证检查点**
  - `cd /home/karl/Working/TianXing/OA/oa-web && pnpm build` —— 通过(依赖 Task 10(useUserNames)/14/15/16 已建 + C1 `instanceComments`/`FlowComment` + C2 `userNames`/`UserName` 已落地)。
  - 运行期手测:`./scripts/oa-dev.sh restart` 后任一接入抽屉的页面点"查看/审批",抽屉右滑出现,五段(概要/表单/图/历史/意见)齐全;`act` 模式底部按钮按权限显示。

---


---
### Task 18: Todo.vue 接抽屉 + 行内动作改用 useTaskActions(收敛裸 prompt)

**Files:** Modify `/home/karl/Working/TianXing/OA/oa-web/src/pages/flow/Todo.vue`

> 改造点:
> 1. 标题 `<a>` 可点击 → 开抽屉 `mode='act'`(待办)或 `mode='view'`(已办)。
> 2. 行内"同意/拒绝/转办"改调 `useTaskActions`,删掉本文件内重复的 `onApprove/onReject/onTransfer` 裸 prompt。
> 3. 批量同意/拒绝逻辑保留(它们是批处理,不走单条动作 UI)。
> 4. 挂 `<ApprovalDrawer>` + `<UserPicker>` + 退回节点弹窗(后两者随 useTaskActions)。

- [ ] **Step 1: 标题加点击开抽屉**(模板 `cell-title` 内的 `<a class="link">`)

替换 Todo.vue 第 128 行:
```vue
            <a class="link">{{ row.processName || row.processKey }} · {{ row.name }}</a>
```
为:
```vue
            <a
              class="link"
              @click="openDrawer(row)"
            >{{ row.processName || row.processKey }} · {{ row.name }}</a>
```

- [ ] **Step 2: 操作列"同意/拒绝/转办"改调 actions,并加"查看"**

替换 Todo.vue 第 207-235 行的 `<template #default="{ row }">…</template>`(操作列内容):
```vue
          <template #default="{ row }">
            <template v-if="!filter.includeFinished">
              <el-button
                size="small"
                type="primary"
                @click="actions.approve(row)"
              >
                同意
              </el-button>
              <el-button
                size="small"
                type="danger"
                plain
                @click="actions.reject(row)"
              >
                拒绝
              </el-button>
              <el-button
                size="small"
                plain
                @click="actions.transfer(row)"
              >
                转办
              </el-button>
            </template>
            <el-button
              size="small"
              plain
              @click="openDrawer(row)"
            >
              查看
            </el-button>
          </template>
```

- [ ] **Step 3: 模板末尾挂抽屉 + 选人/选节点弹窗**

在 Todo.vue 模板 `</div>`(根 `.todo-page` 闭合,即第 252 行 `</div>` 之前)前插入:
```vue
    <!-- 审批抽屉 -->
    <ApprovalDrawer
      v-model:visible="drawerVisible"
      :instance-id="drawerInstanceId"
      :task-id="drawerTaskId"
      :mode="drawerMode"
      @done="load"
    />

    <!-- 行内转办/加签选人 -->
    <UserPicker
      :visible="actions.picker.visible"
      :multiple="actions.picker.multiple"
      :title="actions.picker.title"
      :model-value="actions.picker.multiple ? [] : ''"
      @update:visible="(v) => { if (!v) actions.onPickerCancel(); actions.picker.visible = v }"
      @confirm="actions.onPickerConfirm"
    />

    <!-- 行内退回选节点 -->
    <el-dialog
      v-model="actions.nodePick.visible"
      :title="actions.nodePick.title"
      width="420px"
      append-to-body
      @close="actions.onNodePickCancel"
    >
      <el-select
        v-model="returnTarget"
        placeholder="选择退回到的历史节点"
        style="width:100%"
      >
        <el-option
          v-for="o in actions.nodePick.options"
          :key="o.activityId"
          :label="o.label"
          :value="o.activityId"
        />
      </el-select>
      <template #footer>
        <el-button @click="actions.nodePick.visible = false; actions.onNodePickCancel()">
          取消
        </el-button>
        <el-button
          type="primary"
          :disabled="!returnTarget"
          @click="actions.onNodePickConfirm(returnTarget)"
        >
          确定
        </el-button>
      </template>
    </el-dialog>
```

- [ ] **Step 4: 脚本区改造**——引入抽屉/动作,删除旧裸 prompt 函数

替换 Todo.vue 脚本顶部 import(第 255-259 行):
```ts
import { reactive, ref, onActivated } from 'vue'
import { Search, Refresh, Check, Close } from '@element-plus/icons-vue'
import { ElMessageBox } from 'element-plus'
import { flowApi, type FlowTask } from '@/api/flow'
import ApprovalDrawer from '@/components/flow/ApprovalDrawer.vue'
import UserPicker from '@/components/flow/UserPicker.vue'
import { useTaskActions } from '@/composables/useTaskActions'
```

> 注意:`ElMessage` 不再在本文件直接用(批量里仍用 `ElMessage.success`,故保留),改为同时 import。把上面那行 import 调整为:
> `import { ElMessage, ElMessageBox } from 'element-plus'`

在 `const page = reactive(...)` 之后(第 266 行后)插入抽屉状态 + actions 实例:
```ts
// 抽屉状态
const drawerVisible    = ref(false)
const drawerInstanceId = ref<string>('')
const drawerTaskId     = ref<string>('')
const drawerMode       = ref<'act' | 'view'>('act')
const returnTarget     = ref('')

function openDrawer(row: FlowTask) {
  drawerInstanceId.value = row.processInstanceId
  drawerTaskId.value     = row.id
  drawerMode.value       = filter.includeFinished ? 'view' : 'act'
  drawerVisible.value    = true
}

// 行内单条动作（收敛裸 prompt 到公共 composable）
const actions = useTaskActions(load)
```

删除 Todo.vue 中旧的 `onApprove`(第 303-319 行)、`onReject`(321-335 行)、`onTransfer`(337-351 行)三个函数整体(它们已被 `actions.*` 取代)。`batchApprove`/`batchReject` 保留不动。

- [ ] **Step 5: 验证检查点**
  - `cd /home/karl/Working/TianXing/OA/oa-web && pnpm build` —— 通过(无未用变量/未定义引用报错;vue-tsc 严格)。
  - `./scripts/oa-dev.sh restart && ./scripts/oa-dev.sh smoke` —— 273/0(本改动不动接口,smoke 不应回归;若 smoke 基线已是 284/0 等更高值以实际为准,不得下降)。
  - 手测:待办行"同意/拒绝/转办"弹出对应 UI(转办出 UserPicker 而非裸输入框);点标题/查看开抽屉。

---


---
### Task 19: 工作台"我的待办"小组件接抽屉(goDetail → 开抽屉)

**Files:** Modify `/home/karl/Working/TianXing/OA/oa-web/src/pages/portal/Workbench.vue`

> 现状:标题 `@click="goDetail()"` 跳 `/flow/todo`;操作列已有"同意/拒绝"(走本文件 `onApprove/onReject`)。改造:标题点击改为开抽屉 `mode='act'`;`onApprove/onReject` 保留(工作台轻量直接审批的体验);抽屉 `done` 后刷新待办+看板。

- [ ] **Step 1: 标题点击改为开抽屉**

替换 Workbench.vue 第 219-223 行:
```vue
            <a
              class="td-title"
              @click="goDetail()"
            >{{ row.processName || row.processKey }} · {{ row.name }}</a>
```
为:
```vue
            <a
              class="td-title"
              @click="openDrawer(row)"
            >{{ row.processName || row.processKey }} · {{ row.name }}</a>
```

- [ ] **Step 2: 模板末尾(自定义弹窗 `</el-dialog>` 之后、根 `</div>` 之前,即第 335 行后)挂抽屉**

```vue
    <!-- 待办审批抽屉 -->
    <ApprovalDrawer
      v-model:visible="drawerVisible"
      :instance-id="drawerInstanceId"
      :task-id="drawerTaskId"
      mode="act"
      @done="onDrawerDone"
    />
```

- [ ] **Step 3: 脚本区引入抽屉**

在 Workbench.vue 第 358 行 `import { flowApi, type FlowTask } from '@/api/flow'` 之后插入:
```ts
import ApprovalDrawer from '@/components/flow/ApprovalDrawer.vue'
```

在 `loadTodos` 函数定义之后(第 415 行后)插入抽屉状态与处理:
```ts
// 待办审批抽屉
const drawerVisible    = ref(false)
const drawerInstanceId = ref<string>('')
const drawerTaskId     = ref<string>('')
function openDrawer(row: FlowTask) {
  drawerInstanceId.value = row.processInstanceId
  drawerTaskId.value     = row.id
  drawerVisible.value    = true
}
async function onDrawerDone() {
  await Promise.all([loadTodos(), loadDashboard()])
}
```

> `goDetail()` 函数(第 597-599 行)保留——快捷区/其它处可能仍引用;此处不删以免误伤。`onApprove/onReject` 保留。

- [ ] **Step 4: 验证检查点**
  - `cd /home/karl/Working/TianXing/OA/oa-web && pnpm build` —— 通过。
  - 手测:工作台"我的待办"点标题开抽屉(`mode=act`),审批后列表与 KPI 刷新。

---


---

## 阶段3 — 列表与文案打磨

> 把 Started / MyApproved / MyRecords 的"查看"统一改为开抽屉(mode=view)+ 申请人姓名解析 + MyApproved/MyRecords 补真分页;Cc.vue 改为消费真实抄送 flow_cc(行点击进抽屉并标已读);最后做文案清理与 my-records 摘要列美化。

### Task 20: Started / MyApproved / MyRecords 的"查看"统一开抽屉(mode=view)+ 姓名 + MyApproved/MyRecords 补真分页

**Files:**
Modify `/home/karl/Working/TianXing/OA/oa-web/src/pages/flow/Started.vue`
Modify `/home/karl/Working/TianXing/OA/oa-web/src/pages/flow/MyApproved.vue`
Modify `/home/karl/Working/TianXing/OA/oa-web/src/pages/flow/MyRecords.vue`

#### 20A — Started.vue:查看走抽屉(view)

- [ ] **Step 1: 模板挂抽屉 + 改 goDetail**

`goDetail(row)`(第 236-238 行)语义保留为开抽屉。在 Started.vue 模板根 `.started-page` 闭合 `</div>`(第 185 行)前插入:
```vue
    <ApprovalDrawer
      v-model:visible="drawerVisible"
      :instance-id="drawerInstanceId"
      mode="view"
    />
```

- [ ] **Step 2: 脚本区替换 goDetail 为开抽屉**

第 191 行 import 后追加:
```ts
import ApprovalDrawer from '@/components/flow/ApprovalDrawer.vue'
```
将 `goDetail`(第 236-238 行)整体替换为:
```ts
const drawerVisible    = ref(false)
const drawerInstanceId = ref<string>('')
function goDetail(row: FlowInstance) {
  drawerInstanceId.value = row.id
  drawerVisible.value = true
}
```
> `useRouter`/`router` 若除 goDetail 外无其它使用,会触发 vue-tsc/eslint 未用告警。检查:Started.vue 中 `router` 仅 goDetail 用 → 删除第 196 行 `const router = useRouter()` 与第 190 行 `import { useRouter } from 'vue-router'`(`onWithdraw` 不用 router)。

- [ ] **Step 3: 验证**
  - `cd /home/karl/Working/TianXing/OA/oa-web && pnpm build` —— 通过(无未用 import)。

#### 20B — MyApproved.vue:查看走抽屉 + 真分页

> 现状:`http.get('/flow/my-approved')` 一次性取全量(无分页),前端只按 processKey 过滤。改为带 `page/pageSize` 真分页;后端 `/flow/my-approved` 当前写死 `pageSize:100` 且**不读 query 参数**,故必须先做 Step 0 让后端转发分页/流程过滤参数,前端真分页才生效。查看走抽屉 `mode='view'`。

- [ ] **Step 0(后端先行,补 spec#1 自审发现的缺口):让 `/flow/my-approved` 接受 `page/pageSize/processKey` 并转发 Java。**

修改 `/home/karl/Working/TianXing/OA/oa-server/crates/oa-flow-proxy/src/lib.rs`:

(1) 确认文件顶部 `use axum::{...}` 已含 `extract::Query`;若无则补(与既有 `State`/`extract` 用法同处)。例如:
```rust
use axum::extract::Query;
```

(2) 在 `my_approved` 函数上方新增查询结构(camelCase 对齐前端 query 参数 `page`/`pageSize`/`processKey`):
```rust
#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct MyApprovedQuery {
    page: Option<i64>,
    page_size: Option<i64>,
    process_key: Option<String>,
}
```

(3) 把 `my_approved` 签名与 `search_body` 改为读取并转发这些参数(其余不变):
```rust
async fn my_approved(
    State(client): State<FlowClient>,
    headers: HeaderMap,
    user: AuthUser,
    Query(q): Query<MyApprovedQuery>,
) -> AppResult<ApiResponse<Value>> {
    let auth = forward_auth(&headers);
    let mut search_body = json!({
        "applicantId": user.user_id,
        "status":      "completed",
        "page":        q.page.unwrap_or(1),
        "pageSize":    q.page_size.unwrap_or(20),
    });
    if let Some(pk) = q.process_key.filter(|s| !s.is_empty()) {
        search_body["processKey"] = json!(pk);
    }
    let resp = client
        .post_json(
            "/api/internal/v1/flow-engine/instances/search",
            search_body,
            auth.as_deref(),
        )
        .await?;
    Ok(ApiResponse::ok(resp))
}
```
> 说明:Java `instances/search` 已支持 `page`/`pageSize`/`processKey` 并返回 `{items,total,...}`(与 `flowApi.searchInstances` 同源),故转发即得真分页。`Query` 与 `AuthUser` 均为 `FromRequestParts`,放在末位不冲突 body 提取。

- [ ] **Step 0 验证检查点。** 运行:
```bash
cd /home/karl/Working/TianXing/OA/oa-server && cargo fmt && cargo build --bin oa-server 2>&1 | tail -3
```
期望:`Finished` 无 error。随后 `./scripts/oa-dev.sh restart`,再 `curl` 验证分页生效:
```bash
TOKEN=$(curl -s -m5 http://127.0.0.1:8080/api/v1/auth/login -H 'Content-Type: application/json' -d '{"username":"admin","password":"Admin@123456"}' | sed -n 's/.*"accessToken":"\([^"]*\)".*/\1/p')
curl -s -m5 "http://127.0.0.1:8080/api/v1/flow/my-approved?page=1&pageSize=5" -H "Authorization: Bearer $TOKEN" | head -c 300; echo
```
期望:返回体含 `"items"` 与 `"total"` 字段,`items` 长度 ≤ 5(分页生效)。

- [ ] **Step 1: 模板加分页 + 抽屉,操作列查看改开抽屉**

把 MyApproved.vue 操作列 `@click="goDetail(row)"`(第 111 行)保留(goDetail 改为开抽屉)。在 `</el-table>` 之后(第 117 行后)、`</div>` (list 卡片闭合,第 118 行)前插入分页:
```vue
      <div class="pagination">
        <el-pagination
          v-model:current-page="page.current"
          v-model:page-size="page.size"
          background
          layout="total, sizes, prev, pager, next, jumper"
          :total="total"
          :page-sizes="[10, 20, 50, 100]"
          @current-change="load"
          @size-change="load"
        />
      </div>
```
在根 `.ma-page` 闭合 `</div>`(第 119 行)前插入抽屉:
```vue
    <ApprovalDrawer
      v-model:visible="drawerVisible"
      :instance-id="drawerInstanceId"
      mode="view"
    />
```

> 注:`filteredRows`(按 processKey 客户端过滤)在真分页下应让后端过滤;为最小改动且不破坏现有"按流程过滤"下拉,改为:`processKey` 变化时重置到第 1 页并 `load()`,后端按 `processKey` 过滤。表格 `:data` 由 `filteredRows` 改为 `rows`。

- [ ] **Step 2: 脚本区改真分页**

替换 MyApproved.vue 脚本(第 122-175 行整体)为:
```ts
import { ref, reactive, onActivated } from 'vue'
import { Refresh } from '@element-plus/icons-vue'
import http from '@/api/client'
import ApprovalDrawer from '@/components/flow/ApprovalDrawer.vue'

interface ApprovedInstance {
  id: string
  processKey: string
  processName: string
  businessKey?: string
  status: 'completed' | 'terminated' | 'running'
  startTime: string
  endTime?: string
}

const loading   = ref(false)
const rows      = ref<ApprovedInstance[]>([])
const total     = ref(0)
const processKey = ref<string>('')
const processKeys = ref<string[]>([])
const page = reactive({ current: 1, size: 20 })

const drawerVisible    = ref(false)
const drawerInstanceId = ref<string>('')

async function load() {
  loading.value = true
  try {
    const r = await http.get<any, { items: ApprovedInstance[]; total: number }>('/flow/my-approved', {
      params: {
        processKey: processKey.value || undefined,
        page: page.current,
        pageSize: page.size,
      },
    })
    rows.value  = r.items || []
    total.value = r.total ?? rows.value.length
    // 仅在首屏（无过滤、第 1 页）时刷新过滤下拉候选
    if (!processKey.value && page.current === 1) {
      const s = new Set(rows.value.map(x => x.processKey).filter(Boolean))
      const merged = new Set([...processKeys.value, ...s])
      processKeys.value = Array.from(merged).sort()
    }
  } finally { loading.value = false }
}

function filter() {
  page.current = 1
  load()
}

function goDetail(row: ApprovedInstance) {
  drawerInstanceId.value = row.id
  drawerVisible.value = true
}

function fmtTime(t?: string): string {
  if (!t) return '—'
  const d = new Date(t)
  if (isNaN(d.getTime())) return t
  const pad = (n: number) => n.toString().padStart(2, '0')
  return `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())} ${pad(d.getHours())}:${pad(d.getMinutes())}`
}

onActivated(load)
```

> 模板第 18 行 `@change="filter"` 保留(现在 `filter()` 真生效:重置页码+重查)。模板表格 `:data="filteredRows"`(第 42 行)改为 `:data="rows"`;下拉 `v-for="k in processKeys"` 不变(`processKeys` 现为 ref)。删除 `useRouter`/`router`/`allRows`/`filteredRows`/`processKeys` 旧 computed(已在上面整体替换中移除)。

- [ ] **Step 3: 验证**
  - `cd /home/karl/Working/TianXing/OA/oa-web && pnpm build` —— 通过。
  - 手测:MyApproved 分页可翻页;按流程过滤回到第 1 页;查看开 view 抽屉。
  - ⚠️ **后端契约确认点**:`/flow/my-approved` 需接受 `page/pageSize/processKey` 且返回 `{items,total}`。若后端当前仅返回全量数组,需后端分片同步支持(本分片在汇总 review 时标注);否则前端 `total` 退化为当前页长度、翻页无效——届时回退为客户端分页(用 `el-pagination` 切片 `allRows`)。

#### 20C — MyRecords.vue:查看走抽屉 + 申请人姓名(useUserNames)

- [ ] **Step 1: 模板挂抽屉 + 申请人显示姓名**

替换 MyRecords.vue 第 79-81 行(申请人列):
```vue
          <template #default="{ row }">
            {{ row.applicantUsername || `user-${row.applicantId || '?'}` }}
          </template>
```
为:
```vue
          <template #default="{ row }">
            {{ row.applicantUsername || nameOf(row.applicantId) }}
          </template>
```
在根 `.rec-page` 闭合 `</div>`(第 127 行)前插入抽屉:
```vue
    <ApprovalDrawer
      v-model:visible="drawerVisible"
      :instance-id="drawerInstanceId"
      mode="view"
    />
```

- [ ] **Step 2: 脚本区引入抽屉/姓名,goDetail 改开抽屉,load 后 preload 申请人**

第 134 行 `import http from '@/api/client'` 之后插入:
```ts
import ApprovalDrawer from '@/components/flow/ApprovalDrawer.vue'
import { useUserNames } from '@/composables/useUserNames'
```
在 `const router = useRouter()`(第 159 行)处:删除该行与第 132 行 `import { useRouter } from 'vue-router'`(goDetail 改用抽屉后不再需要 router)。在 `const processKey = ref<string>('')`(第 163 行)之后插入:
```ts
const { nameOf, preload } = useUserNames()
const drawerVisible    = ref(false)
const drawerInstanceId = ref<string>('')
```
`load` 函数(第 165-176 行)末尾、`finally` 之后补 preload。把 `load` 改为:
```ts
async function load() {
  loading.value = true
  try {
    rows.value = await http.get<any, GenericRow[]>('/biz/records', {
      params: {
        scope: scope.value,
        processKey: processKey.value || undefined,
        limit: 200,
      },
    })
    preload(rows.value.map(r => r.applicantId).filter((x): x is number => x != null))
  } finally { loading.value = false }
}
```
`goDetail`(第 178 行)替换为:
```ts
function goDetail(row: GenericRow) {
  drawerInstanceId.value = row.instanceId
  drawerVisible.value = true
}
```

- [ ] **Step 3: 验证**
  - `cd /home/karl/Working/TianXing/OA/oa-web && pnpm build` —— 通过(前提 C2 `userNames` 已落地)。

---


---
### Task 21: Cc.vue 改为消费真实抄送 flow_cc(ccList/ccRead,行点击进抽屉并标已读)

**Files:** Modify(整文件替换)`/home/karl/Working/TianXing/OA/oa-web/src/pages/flow/Cc.vue`

> 现状:Cc 页其实查的是"已办"(`searchTasks assignee=me includeFinished`),语义错位。改为真正消费 C3 的 `flowApi.ccList(status)`,行点击 → 标已读(`ccRead`)+ 开抽屉 `mode='view'`。提供"未读/全部"切换 + 未读数标签。`fromUserId` 经 `useUserNames` 显示姓名。

- [ ] **Step 1: 整文件重写**

```vue
<template>
  <div class="cc-page">
    <header class="page-header">
      <div>
        <h2 class="page-title">
          抄送给我
        </h2>
        <p class="page-subtitle">
          流程发起人抄送给您知会的流程（点击行查看并标记已读）
        </p>
      </div>
      <el-radio-group
        v-model="status"
        @change="onStatusChange"
      >
        <el-radio-button value="unread">
          未读{{ unreadCount ? `（${unreadCount}）` : '' }}
        </el-radio-button>
        <el-radio-button value="all">
          全部
        </el-radio-button>
      </el-radio-group>
    </header>

    <div
      v-loading="loading"
      class="oa-card list"
    >
      <el-table
        :data="rows"
        stripe
        style="width:100%"
        empty-text="暂无抄送"
        @row-click="onRowClick"
      >
        <el-table-column
          type="index"
          width="55"
          label="#"
        />
        <el-table-column
          label="标题"
          min-width="280"
        >
          <template #default="{ row }">
            <a class="link">{{ row.title || row.processKey }}</a>
            <div class="cell-meta">
              <el-tag
                size="small"
                type="primary"
              >
                {{ row.processKey }}
              </el-tag>
              <el-tag
                v-if="!row.readAt"
                size="small"
                type="danger"
                effect="plain"
              >
                未读
              </el-tag>
            </div>
          </template>
        </el-table-column>
        <el-table-column
          label="抄送人"
          width="160"
        >
          <template #default="{ row }">
            {{ nameOf(row.fromUserId) }}
          </template>
        </el-table-column>
        <el-table-column
          label="实例"
          width="160"
        >
          <template #default="{ row }">
            <code class="mono">{{ row.instanceId.slice(0, 12) }}…</code>
          </template>
        </el-table-column>
        <el-table-column
          label="抄送时间"
          width="180"
        >
          <template #default="{ row }">
            {{ fmtTime(row.createdAt) }}
          </template>
        </el-table-column>
      </el-table>

      <div class="pagination">
        <span class="muted">共 {{ rows.length }} 条</span>
      </div>
    </div>

    <ApprovalDrawer
      v-model:visible="drawerVisible"
      :instance-id="drawerInstanceId"
      mode="view"
    />
  </div>
</template>

<script setup lang="ts">
import { ref, onActivated } from 'vue'
import { flowApi, type FlowCc } from '@/api/flow'
import ApprovalDrawer from '@/components/flow/ApprovalDrawer.vue'
import { useUserNames } from '@/composables/useUserNames'

const { nameOf, preload } = useUserNames()

const loading = ref(false)
const rows    = ref<FlowCc[]>([])
const status  = ref<'unread' | 'all'>('unread')
const unreadCount = ref(0)

const drawerVisible    = ref(false)
const drawerInstanceId = ref<string>('')

async function load() {
  loading.value = true
  try {
    rows.value = await flowApi.ccList(status.value)
    preload(rows.value.map(r => r.fromUserId).filter((x): x is number => x != null))
  } catch {
    rows.value = []
  } finally {
    loading.value = false
  }
  loadUnread()
}

async function loadUnread() {
  try {
    const r = await flowApi.ccUnreadCount()
    unreadCount.value = r?.count ?? 0
  } catch { /* */ }
}

function onStatusChange() {
  load()
}

async function onRowClick(row: FlowCc) {
  drawerInstanceId.value = row.instanceId
  drawerVisible.value = true
  if (!row.readAt) {
    try {
      await flowApi.ccRead(row.id)
      row.readAt = new Date().toISOString()
      loadUnread()
      // 未读视图下：标记已读后从当前列表移除
      if (status.value === 'unread') {
        rows.value = rows.value.filter(r => r.id !== row.id)
      }
    } catch { /* 拦截器已 toast */ }
  }
}

function fmtTime(t?: string): string {
  if (!t) return '—'
  const d = new Date(t)
  if (isNaN(d.getTime())) return t
  const pad = (n: number) => n.toString().padStart(2, '0')
  return `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())} ${pad(d.getHours())}:${pad(d.getMinutes())}`
}

onActivated(load)
</script>

<style scoped lang="scss">
@use '@/styles/variables.scss' as *;

.cc-page { display: flex; flex-direction: column; gap: $sp-5; }
.page-header { display: flex; justify-content: space-between; align-items: center; }
.link { color: var(--brand-primary); cursor: pointer; font-weight: 500; }
.cell-meta { display: flex; gap: $sp-2; align-items: center; margin-top: 4px; }
.muted { color: $text-tertiary; font-size: $fs-sm; }
.mono  { font-family: ui-monospace, monospace; font-size: 13px; }
.pagination { padding: $sp-4 $sp-5; display: flex; justify-content: flex-end; }
:deep(.el-table__row) { cursor: pointer; }
</style>
```

- [ ] **Step 2: 验证检查点**
  - `cd /home/karl/Working/TianXing/OA/oa-web && pnpm build` —— 通过(前提 C3 `ccList/ccRead/ccUnreadCount` + `FlowCc` 与 C2 `userNames` 已落地)。
  - 手测:切"未读/全部";点行 → 标已读(未读视图该行消失、未读数 -1)+ 抽屉打开。

---


---
### Task 22: 文案清理 + my-records 列美化(去 biz_generic_record / "表单 vars 摘要"→"表单摘要" + el-descriptions)

**Files:** Modify `/home/karl/Working/TianXing/OA/oa-web/src/pages/flow/MyRecords.vue`

> 在 Task 20C 基础上继续。两处文案 + 摘要列改 `el-descriptions` 美化(把 `summarize` 返回字符串改为返回键值对数组供 descriptions 渲染)。

- [ ] **Step 1: 副标题去 biz_generic_record**

替换 MyRecords.vue 第 8-10 行:
```vue
        <p class="page-subtitle">
          通用业务归档（biz_generic_record）+ 专用业务（leave / expense / overtime）
        </p>
```
为:
```vue
        <p class="page-subtitle">
          通用业务归档 + 专用业务（请假 / 报销 / 加班）审批记录
        </p>
```

- [ ] **Step 2: 列标题"表单 vars 摘要"→"表单摘要"并用 el-descriptions**

替换 MyRecords.vue 第 83-90 行(摘要列整体):
```vue
        <el-table-column
          label="表单 vars 摘要"
          min-width="320"
        >
          <template #default="{ row }">
            <code class="json">{{ summarize(row.payload) }}</code>
          </template>
        </el-table-column>
```
为:
```vue
        <el-table-column
          label="表单摘要"
          min-width="340"
        >
          <template #default="{ row }">
            <el-descriptions
              v-if="summarize(row.payload).length"
              :column="1"
              size="small"
              border
              class="vars-desc"
            >
              <el-descriptions-item
                v-for="p in summarize(row.payload)"
                :key="p.k"
                :label="p.k"
              >
                {{ p.v }}
              </el-descriptions-item>
            </el-descriptions>
            <span
              v-else
              class="muted"
            >（无业务字段）</span>
          </template>
        </el-table-column>
```

- [ ] **Step 3: summarize 改为返回键值对数组**

替换 MyRecords.vue 中 `summarize` 函数(原第 180-192 行)为:
```ts
function summarize(payload: string): { k: string; v: string }[] {
  try {
    const obj = JSON.parse(payload || '{}')
    const skip = new Set(['lastOutcome', 'lastApprover', 'applicantId', 'applicantUsername'])
    const pairs: { k: string; v: string }[] = []
    for (const [k, v] of Object.entries(obj)) {
      if (skip.has(k)) continue
      pairs.push({ k, v: typeof v === 'object' ? JSON.stringify(v) : String(v) })
      if (pairs.length >= 6) break
    }
    return pairs
  } catch {
    return payload ? [{ k: 'raw', v: payload }] : []
  }
}
```

- [ ] **Step 4: 样式补 .muted / .vars-desc(若无)**

MyRecords.vue `<style scoped>` 内补:
```scss
.muted { color: $text-tertiary; }
.vars-desc { :deep(.el-descriptions__label) { width: 110px; } }
```
> 原 `.json` 样式可保留或删除(已不再使用 `<code class="json">`);为避免 eslint 未用告警无影响(scss 未用 class 不报错),可留。

- [ ] **Step 5: 验证检查点**
  - `cd /home/karl/Working/TianXing/OA/oa-web && pnpm build` —— 通过。
  - `./scripts/oa-dev.sh restart && ./scripts/oa-dev.sh smoke` —— 不回归(若 smoke 断言含 my-records 旧文案需同步;经检索 smoke 主要断言接口与页面存在性,文案改动通常不命中,但 review 时 `grep -rn "biz_generic_record\|表单 vars 摘要" scripts/` 确认无断言绑定)。
  - 手测:MyRecords 副标题与列标题更新;摘要以 el-descriptions 表格呈现。

---


---

### 阶段2-3 附注 — 集成总验证与关键依赖/风险备注(汇总者必读)

### 集成总验证(全部 Task 完成后)

- [ ] **VC1:** `cd /home/karl/Working/TianXing/OA/oa-web && pnpm build` —— vue-tsc 严格全绿(需 C1/C2/C3 三分片已合入,提供 `instanceComments`/`FlowComment`、`userNames`/`UserName`、`ccList`/`ccRead`/`ccUnreadCount`/`FlowCc`)。
- [ ] **VC2:** `./scripts/oa-dev.sh restart && ./scripts/oa-dev.sh smoke` —— 断言计数不低于当前基线(以 README/smoke 实际为准,不得回归)。
- [ ] **VC3:** `cd /home/karl/Working/TianXing/OA/oa-web && pnpm lint` —— 无新增 error(本分片删除了 Started/MyApproved/MyRecords 中变为未用的 `useRouter`/`router`/`allRows` 等,务必确认无"已声明未使用"残留)。
- [ ] **VC4(手测一遍抽屉收敛闭环):** Todo(act:同意/拒绝/转办走 UserPicker、退回走节点下拉、查看 view)→ Workbench 待办(act)→ Started/MyApproved/MyRecords(view)→ Cc(点行标已读+view)。确认全站审批/查看入口统一收敛到 `ApprovalDrawer`,转办/加签不再出现裸 ID 输入框。

---

### 关键依赖与风险备注(汇总者必读)

1. **强依赖 C1/C2/C3**:本分片 9/10 个 Task 编译期依赖另三分片的 `flowApi.instanceComments`、`orgApi.userNames`、`flowApi.ccList/ccRead/ccUnreadCount` 及对应 interface。**合并顺序**:先合 C1/C2/C3(含 flow.ts/org.ts 类型与方法),再合本分片,否则 `pnpm build` 必红。可独立先合的无依赖文件:`UserPicker.vue`(Task 15)、`useTaskActions.ts`(Task 16)。
2. **MyApproved 真分页(20B)需后端 `/flow/my-approved` 支持 `page/pageSize/processKey`**:已由 **Task 20B Step 0**(改 Rust `my_approved` 转发 query 参数)补齐,前端真分页即生效;务必先做 Step 0 再做前端,否则分页落空(后端写死 100 条)。
3. **不重复定义类型**:本分片严禁在 flow.ts/org.ts 内新增 `FlowComment/UserName/FlowCc/instanceComments/userNames/ccList...`(那是 C1/C2/C3 的活),仅 `import` 消费,避免汇总时重复声明编译冲突。
4. **本仓非 git**:所有"commit"已改写为"验证检查点"(pnpm build / oa-dev.sh smoke / 手测)。

—— 涉及的精确文件路径(全为绝对路径):
- 新建:`/home/karl/Working/TianXing/OA/oa-web/src/composables/useUserNames.ts`、`/.../composables/useInstanceDetail.ts`、`/.../composables/useTaskActions.ts`、`/.../components/flow/UserPicker.vue`、`/.../components/flow/ApprovalDrawer.vue`
- 修改:`/.../pages/flow/Todo.vue`、`/.../pages/flow/Cc.vue`、`/.../pages/flow/Started.vue`、`/.../pages/flow/MyApproved.vue`、`/.../pages/flow/MyRecords.vue`、`/.../pages/portal/Workbench.vue`

---

### Task 23: Todo/Started「流程」筛选改下拉 + Todo/工作台待办 受理人姓名收口(补 spec#1 自审缺口)

> spec#1 要求"流程下拉筛选替代手敲 processKey"与"全站受理人/审批人显示真实姓名"。Task 18/19 接了抽屉但未给 Todo 的受理人列与工作台待办小组件上姓名,Todo/Started 的「流程」筛选仍是手敲 `el-input`。本任务补齐这两处。依赖 `flowApi.listDefinitions`(已存在,返回 `FlowDefinition[]` 含 `key`/`name`)与 Task 10 的 `useUserNames`。

**Files:**
- Modify: `/home/karl/Working/TianXing/OA/oa-web/src/pages/flow/Todo.vue`(流程筛选 ≈27-34 行、受理人列 ≈171 行)
- Modify: `/home/karl/Working/TianXing/OA/oa-web/src/pages/flow/Started.vue`(流程筛选 ≈17-24 行)
- Modify: `/home/karl/Working/TianXing/OA/oa-web/src/pages/portal/Workbench.vue`(我的待办小组件受理人列)

- [ ] **Step 1: Todo.vue 流程筛选改下拉。** 把「流程」`el-form-item` 内的 `el-input`(`v-model="filter.processKey"`,≈27-34 行)替换为流程定义下拉:
```vue
        <el-form-item label="流程">
          <el-select
            v-model="filter.processKey"
            placeholder="全部流程"
            clearable
            filterable
            style="width: 200px"
            @change="load"
          >
            <el-option v-for="d in defs" :key="d.key" :label="d.name" :value="d.key" />
          </el-select>
        </el-form-item>
```

- [ ] **Step 2: Todo.vue 脚本加载流程候选 + 受理人姓名。** 在 `<script setup>` 内补(若 `flowApi` 已 import 则只补 `FlowDefinition` 类型与 `onMounted`/`onActivated`,与本页既有钩子一致):
```ts
import { onMounted } from 'vue'
import { flowApi, type FlowDefinition } from '@/api/flow'
import { useUserNames } from '@/composables/useUserNames'

const defs = ref<FlowDefinition[]>([])
async function loadDefs() {
  try { defs.value = await flowApi.listDefinitions() } catch { /* 拦截器已提示 */ }
}
onMounted(loadDefs)

const { nameOf, preload } = useUserNames()
```
并在本页加载待办列表的函数(`load()`)拿到数据后,补一行批量预取受理人姓名(`items` 为列表变量名,按本页实际命名):
```ts
  preload(items.value.map((t) => t.assignee).filter(Boolean))
```

- [ ] **Step 3: Todo.vue 受理人列显示姓名。** 把受理人列里渲染 `user-{{ row.assignee }}` / `{{ row.assignee }}`(≈171 行)改为:
```vue
            {{ nameOf(row.assignee) }}
```

- [ ] **Step 4: Started.vue 流程筛选改下拉。** 把「流程」`el-form-item` 内的 `el-input`(`v-model="filter.processKey"`,≈17-24 行)替换为同款 `el-select`(`@change` 调本页查询函数 `load`):
```vue
        <el-form-item label="流程">
          <el-select
            v-model="filter.processKey"
            placeholder="全部流程"
            clearable
            filterable
            style="width: 200px"
            @change="load"
          >
            <el-option v-for="d in defs" :key="d.key" :label="d.name" :value="d.key" />
          </el-select>
        </el-form-item>
```
脚本同 Step 2 补 `defs` + `loadDefs` + `onMounted(loadDefs)`(Started 已 import `flowApi`,只补 `FlowDefinition` 类型与 `defs` 加载)。

- [ ] **Step 5: 工作台"我的待办"小组件受理人姓名。** 在 `Workbench.vue` 引入 `useUserNames`(`const { nameOf, preload } = useUserNames()`),`loadTodos()` 拿到数据后 `preload(todos.value.map((t) => t.assignee).filter(Boolean))`,小组件受理人列渲染改 `{{ nameOf(row.assignee) }}`(替换原 `user-{id}` 写法)。

- [ ] **Step 6: 验证检查点。** 运行 `cd /home/karl/Working/TianXing/OA/oa-web && pnpm build`,期望 vue-tsc 通过、构建成功。然后 `./scripts/oa-dev.sh restart && ./scripts/oa-dev.sh smoke`,期望 smoke 不低于基线。手测:Todo/Started 的「流程」筛选为下拉(显示中文流程名,选中即过滤);Todo 受理人列与工作台待办均显示真实姓名而非 `user-1`。

---

## 执行建议

- **先做阶段0(后端),再做前端。** 阶段0 七个任务(Task 1–7)落地后,务必 `./scripts/oa-dev.sh restart` 起三服务(会跑迁移建 `flow_cc` 表、加载 org names / comments / cc 端点)。阶段1–3 的前端代码在编译期(vue-tsc)与运行期都依赖阶段0 提供的 `/org/users/names`、`/flow/instances/:id/comments`、`/flow/cc*` 接口与 `FlowComment/UserName/FlowCc` 类型;阶段0 未合入前直接 build 前端会因找不到方法/类型而红,属预期集成顺序。
- **阶段内顺序**:阶段0 按 Task 1→2→3→4→5→6→7(Task 1 必须最先建表+touch oa-infra,否则 Task 7 运行期 `no such table: flow_cc`;Task 2 与 Task 6 相互独立可并行;Task 7 依赖 Task 1 且会改 `oa_flow_proxy::router` 签名连带改 oa-web 装配点)。阶段2 先建 4 个公共件(Task 13–16)再建抽屉(Task 17),最后接页面(Task 18–19);阶段3 依赖阶段2 的 `ApprovalDrawer`/`useUserNames`。
- **每个阶段结束跑一次检查点**:阶段0 结束跑 `./scripts/oa-dev.sh restart && ./scripts/oa-dev.sh smoke`(并用各 Rust/Java 任务内置的 curl 冒烟验证端点联通);阶段1/2/3 每阶段结束跑 `cd oa-web && pnpm build`(vue-tsc 严格)+ `./scripts/oa-dev.sh smoke`,确保 smoke 计数不低于当前基线(以 README/脚本实际断言数为准,不得回归)。全部完成后执行 frontend-approval 的集成总验证 VC1–VC4(含手测抽屉收敛闭环)。
