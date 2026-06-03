# 流程设计器向导(spec#2 P1)实施计划

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 让不懂BPMN的行政人员在"竖向流程构建器"向导里自助搭审批流并发布:绑定表单+逐级审批节点(审批人5类/会签或签/跳过条件/办结抄送/字段只读)→前端BPMN生成器→走现有草稿/发布链→端到端可发起。

**Architecture:** 普通用户默认进向导(FlowWizard.vue竖向构建器),管理员可切高级模式(现有bpmn-js画布),向导→高级单向。前端 useBpmnGenerator 把 FlowWizardModel 生成 BPMN2.0 XML(含DI),复用现有 draftApi/deploy。后端仅:草稿加 wizard_model 列、候选人加 *List 方法(会签或签 multiInstance 用)、抄送复用 spec#1 ccUserIds。

**Tech Stack:** Vue3.4+TS+Element Plus+bpmn-js/bpmn-moddle、Rust(axum/sqlx)、Java(Flowable)、SQLite/MySQL双轨。

**关键决策与纪律(全文适用):**
- **抄送 P1 取舍=方案B**:节点级"办结抄送"P1 降级为"发起时合并所有节点cc,经 spec#1 ccUserIds 机制一次性写 flow_cc"(零后端新链路);精确办结时点抄送移 P1.5。
- 共享类型 `oa-web/src/types/flowWizard.ts`:FlowWizardModel/WizardNode/WizardCondition/WizardCc(generator 分片建,其余 import 不重建)。
- 本仓是 git(在 main),每任务 Conventional Commits 真实提交;前端无单测→验证用 pnpm build(vue-tsc严格)+ 端到端(向导建→发布→发起)+ smoke 不回归(基线359/0)+ 截图;Rust 新迁移须 touch oa-infra;起服务 dangerouslyDisableSandbox。
- 向导→高级单向需 UI 明示。

---

## 阶段A — 后端地基(草稿wizard_model列 / draft存返 / 候选人*List / 抄送方案B)

> **本阶段取舍(浓缩自分片决策):** 办结抄送选**方案B**——复用 spec#1 已交付且经测的 `start_instance` 里 `ccUserIds`→`flow_cc` 写路径(去重/限量truncate(50)/逐条INSERT),**不动 complete/outbox 热路径**(方案A需在 Java complete 里新写 `oa:cc` BPMN 解析器 + OrgClient 角色展开 + Rust outbox 新增 `flow.task.completed` 分支且该事件缺 processName/title 元数据,成本过高);后端唯一增量是让 `ccUserIds` 兼容 `ccRoleCodes`(角色 code 数组),发起时经库内直查角色-用户表展开并入抄送名单。语义降级为"办结=发起时一次性抄送",真办结时点抄送移 P1.5。候选人 `*List` 方法:supervisor/deptLeader/user 单值包成单元素 List(与"逐级单主管会签"一致),topLeader/role 取全量(多候选会签或签)。

### Task 1: 草稿表加 `wizard_model` 列(SQLite 真源 + MySQL 转换 + touch oa-infra)
**Files:** Create `oa-server/migrations/20260603009000_flow_draft_wizard.sql`;Generate `oa-server/migrations-mysql/20260603009000_flow_draft_wizard.sql`(脚本产出);Test: `cargo build -p oa-infra` 触发内嵌迁移重编 + `oa-dev.sh restart` 自动 migrate

- [ ] **Step 1:** 新建 SQLite 迁移(真源,只 up、`ALTER ADD COLUMN` 风格同 `20260603004000_doc_enhance.sql`)。写入 `/home/karl/Working/TianXing/OA/oa-server/migrations/20260603009000_flow_draft_wizard.sql`:
```sql
-- 流程草稿附存向导模型 JSON：向导(FlowWizardModel)保存草稿时一并存，
-- 便于"再次用向导编辑"；为空表示该草稿仅有 bpmn_xml（高级模式编辑过，向导入口禁用）。
ALTER TABLE flow_definition_draft ADD COLUMN wizard_model TEXT;   -- FlowWizardModel JSON，可空
```
期望:文件存在,单条 `ALTER`,时间戳 `20260603009000` 晚于现有 `20260603008000_flow_cc.sql`。

- [ ] **Step 2:** 跑转换脚本覆盖 MySQL 目录(纯正则文本替换,`ALTER ... ADD COLUMN ... TEXT` 在 MySQL 兼容,无需手改):
```bash
cd /home/karl/Working/TianXing/OA && ./scripts/sqlite2mysql.py oa-server/migrations oa-server/migrations-mysql
```
期望:生成 `oa-server/migrations-mysql/20260603009000_flow_draft_wizard.sql`,首行带"由 sqlite2mysql.py ... 自动转换",`ALTER TABLE flow_definition_draft ADD COLUMN wizard_model TEXT;` 保留。

- [ ] **Step 3:** touch oa-infra 强制内嵌迁移重编(见 memory「迁移内嵌需重编oa-infra」,否则运行期 `no such column: wizard_model`):
```bash
touch /home/karl/Working/TianXing/OA/oa-server/crates/oa-infra/src/db.rs
cd /home/karl/Working/TianXing/OA/oa-server && cargo build -p oa-infra 2>&1 | tail -5
```
期望:编译通过。后续 `oa-dev.sh restart`(`dangerouslyDisableSandbox`)时迁移自动应用。

- [ ] **Step 4:** 真机验证列已建(restart 后):
```bash
sqlite3 /home/karl/Working/TianXing/OA/oa-server/data/oa-dev.sqlite "PRAGMA table_info(flow_definition_draft);" | grep wizard_model
```
期望:输出含 `wizard_model|TEXT`。

---

### Task 2: `draft.rs` 存/返 `wizard_model`(create/update 接收、get/DraftRow 返回)
**Files:** Modify `/home/karl/Working/TianXing/OA/oa-server/crates/oa-flow-proxy/src/draft.rs`(DraftRow ~L50、CreateDraftReq ~L82、UpdateDraftReq ~L98、get_draft SELECT ~L155、create_draft INSERT ~L176、update_draft UPDATE ~L197、publish_draft SELECT ~L253);Test: `cargo build -p oa-flow-proxy` + `cargo fmt` + curl

- [ ] **Step 1:** `DraftRow` 加字段(放在 `remark` 之前,与 SELECT 列序对齐)。把:
```rust
    pub form_schema_json: Option<String>,
    pub status: i32,
    pub version_hint: i32,
    pub remark: Option<String>,
```
(在 `DraftRow` 内,L57-59)改为:
```rust
    pub form_schema_json: Option<String>,
    pub wizard_model: Option<String>,
    pub status: i32,
    pub version_hint: i32,
    pub remark: Option<String>,
```
期望:`#[serde(rename_all = "camelCase")]` 已在 struct 上,序列化即 `wizardModel`。

- [ ] **Step 2:** `CreateDraftReq` 加可选字段(L88 后):
```rust
    pub form_schema_json: Option<String>,
    pub wizard_model: Option<String>,
    pub remark: Option<String>,
```
`UpdateDraftReq` 同样加(L102 后):
```rust
    pub form_schema_json: Option<String>,
    pub wizard_model: Option<String>,
    pub remark: Option<String>,
```
期望:反序列化接受 `wizardModel`(camelCase)。

- [ ] **Step 3:** `get_draft` 与 `publish_draft` 的两处 SELECT 都补 `wizard_model`(列序须与 DraftRow 字段序一致)。两处把:
```rust
        "SELECT id, process_key, name, category, bpmn_xml, form_schema_json,
                status, version_hint, remark, created_by, created_at, updated_at
         FROM flow_definition_draft WHERE id = ? AND deleted_at IS NULL",
```
改为:
```rust
        "SELECT id, process_key, name, category, bpmn_xml, form_schema_json,
                wizard_model, status, version_hint, remark, created_by, created_at, updated_at
         FROM flow_definition_draft WHERE id = ? AND deleted_at IS NULL",
```
(注:`get_draft` 在 L155,`publish_draft` 在 L253,两处 SQL 文本相同,用 `replace_all` 或逐处改;`list_drafts` 用的是 `DraftSummary` 不含 bpmn/wizard,**不改**。)
期望:列序 `... form_schema_json, wizard_model, status ...` 与 DraftRow 字段顺序严格对齐(FromRow 按位置/名称映射,sqlx 用名称,务必保证列名出现)。

- [ ] **Step 4:** `create_draft` 的 INSERT 加列与占位 + 绑定(L176-186)。把:
```rust
        "INSERT INTO flow_definition_draft
            (process_key, name, category, bpmn_xml, form_schema_json, status, remark, created_by)
         VALUES (?, ?, ?, ?, ?, 0, ?, ?)",
        req.process_key,
        req.name,
        req.category,
        req.bpmn_xml,
        req.form_schema_json,
        req.remark,
        user_id,
```
改为:
```rust
        "INSERT INTO flow_definition_draft
            (process_key, name, category, bpmn_xml, form_schema_json, wizard_model, status, remark, created_by)
         VALUES (?, ?, ?, ?, ?, ?, 0, ?, ?)",
        req.process_key,
        req.name,
        req.category,
        req.bpmn_xml,
        req.form_schema_json,
        req.wizard_model,
        req.remark,
        user_id,
```
期望:`insert_returning_id!` 宏参数与占位符数量一致(9 列 9 绑定)。

- [ ] **Step 5:** `update_draft` 的 UPDATE 加 `wizard_model = COALESCE(?, wizard_model)` + 绑定(L197-211)。把:
```rust
             bpmn_xml         = COALESCE(?, bpmn_xml),
             form_schema_json = COALESCE(?, form_schema_json),
             remark           = COALESCE(?, remark),
```
改为:
```rust
             bpmn_xml         = COALESCE(?, bpmn_xml),
             form_schema_json = COALESCE(?, form_schema_json),
             wizard_model     = COALESCE(?, wizard_model),
             remark           = COALESCE(?, remark),
```
并在 `.bind(req.form_schema_json)` 后插一行 `.bind(req.wizard_model)`(顺序须与 SQL 占位符对齐:name, category, bpmn_xml, form_schema_json, **wizard_model**, remark, id)。
期望:bind 顺序与 `?` 顺序一致。

- [ ] **Step 6:** 编译 + 格式 + 端到端 curl:
```bash
cd /home/karl/Working/TianXing/OA/oa-server && cargo build -p oa-flow-proxy 2>&1 | tail -5 && cargo fmt -p oa-flow-proxy
```
restart 后(`dangerouslyDisableSandbox`)取 token 建草稿:
```bash
TOK=$(curl -s -X POST http://127.0.0.1:8080/api/v1/auth/login -H 'Content-Type: application/json' -d '{"username":"admin","password":"Admin@123456"}' | python3 -c 'import sys,json;print(json.load(sys.stdin)["data"]["accessToken"])')
ID=$(curl -s -X POST http://127.0.0.1:8080/api/v1/flow/drafts -H "Authorization: Bearer $TOK" -H 'Content-Type: application/json' -d '{"processKey":"wiz_demo","name":"向导demo","bpmnXml":"<x/>","wizardModel":"{\"processKey\":\"wiz_demo\",\"nodes\":[]}"}' | python3 -c 'import sys,json;print(json.load(sys.stdin)["data"])')
curl -s http://127.0.0.1:8080/api/v1/flow/drafts/$ID -H "Authorization: Bearer $TOK" | python3 -m json.tool | grep -i wizardModel
```
期望:GET 返回 JSON 含 `"wizardModel": "{\"processKey\":\"wiz_demo\",\"nodes\":[]}"`(camelCase 回吐)。

---

### Task 3: `CandidateResolverBean` 加 5 个 `*List` 方法(会签/或签 collection 用)+ 最小单测
**Files:** Modify `/home/karl/Working/TianXing/OA/oa-flow-service/src/main/java/com/tianxing/oa/flow/extension/CandidateResolverBean.java`;Create `/home/karl/Working/TianXing/OA/oa-flow-service/src/test/java/com/tianxing/oa/flow/extension/CandidateResolverBeanTest.java`;Test: `mvn -q -Dtest=CandidateResolverBeanTest test`

- [ ] **Step 1:** 在 `CandidateResolverBean.java` 的 `user(...)` 方法之后(L52 后)、`toLong` 之前,插入 5 个 `*List` 方法。语义与单值版严格对应:supervisor/deptLeader/topLeader/user 单值场景包成单元素 List(空则空 List),role 直接返回全量 List。粘贴:
```java

    /** 直接主管 List（会签/或签 collection 用）。单值场景包成单元素 List。 */
    public List<String> supervisorList(Object applicantId) {
        return singletonOrEmpty(supervisor(applicantId));
    }

    /** 部门负责人 List（与 supervisorList 同语义，留扩展位）。 */
    public List<String> deptLeaderList(Object applicantId) {
        return singletonOrEmpty(deptLeader(applicantId));
    }

    /** 顶级负责人 List。 */
    public List<String> topLeaderList(Object applicantId) {
        Long id = toLong(applicantId);
        List<Long> ids = org.resolve("top_leader", id, null);
        return toStringList(ids);
    }

    /** 指定 user id List。单元素或空。 */
    public List<String> userList(Object userId) {
        return singletonOrEmpty(user(userId));
    }

    /** 按角色 code 解析为候选人 id 字符串 List（multiInstance collection 用）。 */
    public List<String> roleList(String roleCode) {
        List<Long> ids = org.resolve("role", null, roleCode);
        return toStringList(ids);
    }
```
期望:`supervisorList`/`deptLeaderList`/`userList` 复用已有单值方法(避免重复 OrgClient 调用语义漂移);`topLeaderList`/`roleList` 用全量 `org.resolve(...)`(顶级负责人/角色本就可能多候选)。

> 注:`supervisor()`/`deptLeader()` 单值版用 `resolveFirst`(只取首个),故 `supervisorList`/`deptLeaderList` 也是"单主管"语义——与向导"逐级单主管会签"一致;若将来要"全部主管会签"再改用 `org.resolve("supervisor",...)`。`topLeaderList`/`roleList` 取全量,符合"一组人会签/或签"。

- [ ] **Step 2:** 在同文件末尾 `joinIds(...)` 之后(L69 后、最后一个 `}` 之前)加两个私有工具:
```java

    /** 把单个 id 字符串包成 List；空串返回空 List。 */
    private static List<String> singletonOrEmpty(String id) {
        if (id == null || id.isEmpty()) return java.util.Collections.emptyList();
        return java.util.Collections.singletonList(id);
    }

    /** Long 列表转 String 列表（过滤 null）。 */
    private static List<String> toStringList(List<Long> ids) {
        if (ids == null || ids.isEmpty()) return java.util.Collections.emptyList();
        List<String> out = new java.util.ArrayList<>(ids.size());
        for (Long id : ids) {
            if (id != null) out.add(String.valueOf(id));
        }
        return out;
    }
```
期望:`import java.util.List;` 已存在(L6),工具方法用全限定 `java.util.Collections/ArrayList` 免加新 import。

- [ ] **Step 3:** 新建最小单测(Mockito mock OrgClient,不起 Spring 上下文,快)。写入 `/home/karl/Working/TianXing/OA/oa-flow-service/src/test/java/com/tianxing/oa/flow/extension/CandidateResolverBeanTest.java`:
```java
package com.tianxing.oa.flow.extension;

import com.tianxing.oa.flow.integration.OrgClient;
import org.junit.jupiter.api.Test;

import java.util.Arrays;
import java.util.Collections;
import java.util.List;

import static org.junit.jupiter.api.Assertions.*;
import static org.mockito.Mockito.*;

class CandidateResolverBeanTest {

    @Test
    void roleList_returnsAllCandidatesAsStrings() {
        OrgClient org = mock(OrgClient.class);
        when(org.resolve(eq("role"), isNull(), eq("hr"))).thenReturn(Arrays.asList(11L, 22L, 33L));
        CandidateResolverBean bean = new CandidateResolverBean(org);

        List<String> ids = bean.roleList("hr");

        assertEquals(Arrays.asList("11", "22", "33"), ids);
    }

    @Test
    void supervisorList_singleElementFromResolveFirst() {
        OrgClient org = mock(OrgClient.class);
        when(org.resolveFirst(eq("supervisor"), eq(7L), isNull())).thenReturn(99L);
        CandidateResolverBean bean = new CandidateResolverBean(org);

        assertEquals(Collections.singletonList("99"), bean.supervisorList(7L));
        assertEquals(Collections.singletonList("99"), bean.deptLeaderList(7L));
    }

    @Test
    void topLeaderList_usesFullResolve() {
        OrgClient org = mock(OrgClient.class);
        when(org.resolve(eq("top_leader"), eq(7L), isNull())).thenReturn(Arrays.asList(1L, 2L));
        CandidateResolverBean bean = new CandidateResolverBean(org);

        assertEquals(Arrays.asList("1", "2"), bean.topLeaderList(7L));
    }

    @Test
    void userList_and_emptyCases() {
        OrgClient org = mock(OrgClient.class);
        when(org.resolveFirst(eq("supervisor"), eq(7L), isNull())).thenReturn(null);
        CandidateResolverBean bean = new CandidateResolverBean(org);

        assertEquals(Collections.singletonList("42"), bean.userList(42L));
        assertTrue(bean.supervisorList(7L).isEmpty());   // resolveFirst null → 空 List
        assertTrue(bean.userList(null).isEmpty());        // user(null) → "" → 空 List
    }
}
```
期望:4 个测试覆盖 role(全量)/supervisor+deptLeader(单值)/topLeader(全量)/user+空值边界。

- [ ] **Step 4:** 验证(JUnit5 + Mockito 已是项目测试栈,参见现有 `SecretsGuardTest`):
```bash
cd /home/karl/Working/TianXing/OA/oa-flow-service && mvn -q -Dtest=CandidateResolverBeanTest test 2>&1 | tail -20
```
期望:`BUILD SUCCESS`,Tests run: 4, Failures: 0。

---

### Task 4: 办结抄送落地——方案 B(发起时合并 cc),后端硬化让 `ccUserIds` 兼容角色展开
**Files:** Modify `/home/karl/Working/TianXing/OA/oa-server/crates/oa-flow-proxy/src/lib.rs`(`start_instance` ~L243-348);Test: `cargo build -p oa-flow-proxy` + `cargo fmt` + `cargo clippy -p oa-flow-proxy` + curl

> 结论已在顶部说明:复用 spec#1 已交付的 `ccUserIds`→`flow_cc` 写路径,**不动 complete/outbox 链**。后端唯一增量:在 `start_instance` 里额外接收前端传的角色抄送 `ccRoleCodes`,经现有内部 org resolve 展开成 userIds 并入 `cc_user_ids`,使"角色办结抄送"无需前端逐个查人。若前端选择自行展开角色为 userIds 直接塞 `ccUserIds`,则本 Task 的角色展开为冗余兜底、不冲突。

- [ ] **Step 1:** 先确认内部 resolve 反代/调用方式(`FlowClient` 已封装到 Java,但 Rust 本地直接查库更省一跳)。本仓 org 解析角色用 `oa-org` 的 `resolve_role`,但 `oa-flow-proxy` 不依赖 `oa-org`;最稳妥是**直接查 `flow_cc` 所在同库**的角色用户关联表。先确认表名:
```bash
grep -rn "resolve_role\|FROM sys_user_role\|user_role\|role_code\|FROM org_role" /home/karl/Working/TianXing/OA/oa-server/crates/oa-org/src/resolve.rs | head
```
期望:得到角色→用户的真实表与列名(用于 Step 2 的 SQL);**若表结构跨 crate 不便复用,则改走 Step 2-alt(经 FlowClient 调 Java? 不可——Java 调 Rust 才有 resolve)**——因此优先库内直查。

- [ ] **Step 2:** 在 `start_instance`(`oa-flow-proxy/src/lib.rs` L253-262 取 `ccUserIds` 之后),追加解析 `ccRoleCodes` 并展开为 userIds 合并。在:
```rust
    cc_user_ids.sort_unstable();
    cc_user_ids.dedup();
    cc_user_ids.truncate(50);
```
之前(即先并入角色展开,再统一去重截断),插入下面代码。**SQL 已按真实 schema 写死**(控制者已实证:`resolve.rs:137-143` 用 `sys_user_role.role_code` 直存角色 code,无 role_id;关联用 `sys_user`):
```rust
    // 角色抄送（方案 B）：前端可传 ccRoleCodes（角色 code 数组），后端展开为 userIds 并入抄送名单。
    // 复用「发起时一次性抄送」机制；与节点级"办结抄送"等价（P1 时机简化，详见 spec#2 §8 取舍）。
    // SQL 与 oa-org resolve.rs::resolve_role 口径一致：sys_user_role.role_code 直存角色 code。
    let cc_role_codes: Vec<String> = body
        .get("ccRoleCodes")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|x| x.as_str().map(|s| s.to_string()))
                .collect()
        })
        .unwrap_or_default();
    for code in &cc_role_codes {
        // 角色 code → 该角色全部启用用户 id（与 candidate.role 解析口径一致）。
        let ids: Vec<i64> = sqlx::query_scalar(
            "SELECT u.id FROM sys_user u
             INNER JOIN sys_user_role ur ON u.id = ur.user_id
             WHERE ur.role_code = ? AND u.status = 1 AND u.deleted_at IS NULL",
        )
        .bind(code)
        .fetch_all(&st.pool)
        .await
        .unwrap_or_default();
        cc_user_ids.extend(ids);
    }
```
并在 `if let Some(obj) = body.as_object_mut()` 块内(已 `obj.remove("ccUserIds");` 处,L269)同步移除,避免转发给 Java:
```rust
        obj.remove("ccUserIds");
        obj.remove("ccRoleCodes");
```
期望:`cc_user_ids` 经原有 `sort_unstable/dedup/truncate(50)` 统一规整后写 `flow_cc`。Step 1 的 grep 仅作复核(若 resolve.rs 已改动以其为准);上面 SQL 即当前真实 schema。

- [ ] **Step 3:** 编译 + 格式 + clippy:
```bash
cd /home/karl/Working/TianXing/OA/oa-server && cargo build -p oa-flow-proxy 2>&1 | tail -5 && cargo fmt -p oa-flow-proxy && cargo clippy -p oa-flow-proxy --all-targets 2>&1 | tail -15
```
期望:编译通过,fmt 无 diff,clippy 无 warning(README 红线 `-D warnings`)。

- [ ] **Step 4:** 端到端验证发起合并抄送落 `flow_cc`(restart 后,`dangerouslyDisableSandbox`)。用已有流程发起,传 `ccUserIds` + `ccRoleCodes`:
```bash
TOK=$(curl -s -X POST http://127.0.0.1:8080/api/v1/auth/login -H 'Content-Type: application/json' -d '{"username":"admin","password":"Admin@123456"}' | python3 -c 'import sys,json;print(json.load(sys.stdin)["data"]["accessToken"])')
curl -s -X POST http://127.0.0.1:8080/api/v1/flow/instances -H "Authorization: Bearer $TOK" -H 'Content-Type: application/json' -d '{"processKey":"leave","variables":{"days":1,"reason":"cc测试"},"ccUserIds":[1],"ccRoleCodes":["admin"]}' | python3 -m json.tool | head
sqlite3 /home/karl/Working/TianXing/OA/oa-server/data/oa-dev.sqlite "SELECT cc_user_id, process_key, title FROM flow_cc ORDER BY id DESC LIMIT 5;"
```
期望:`flow_cc` 出现新行,`cc_user_id` 含 1 及 `admin` 角色下的用户 id(去重),`process_key=leave`。

- [ ] **Step 5:** 不回归 smoke(基线见 memory「security-hardening-progress」记为 359/0;CLAUDE.md 的 273 已过时,以实跑为准):
```bash
cd /home/karl/Working/TianXing/OA && ./scripts/oa-dev.sh smoke 2>&1 | tail -15
```
期望:全过,退出码 0(`dangerouslyDisableSandbox`)。

---

### Task 5: 提交(Conventional Commits,精确 git add,按任务分提交)
**Files:** 仅 add 本分片产物;Test: `git status` 干净度自检

- [ ] **Step 1:** 迁移 + draft.rs(Task 1+2)一提交:
```bash
cd /home/karl/Working/TianXing/OA && git add oa-server/migrations/20260603009000_flow_draft_wizard.sql oa-server/migrations-mysql/20260603009000_flow_draft_wizard.sql oa-server/crates/oa-flow-proxy/src/draft.rs && git commit -m "feat(flow): persist wizard_model on flow_definition_draft (spec#2)"
```
期望:提交含 2 迁移 + 1 rs。

- [ ] **Step 2:** Java *List + 测试(Task 3)一提交:
```bash
cd /home/karl/Working/TianXing/OA && git add oa-flow-service/src/main/java/com/tianxing/oa/flow/extension/CandidateResolverBean.java oa-flow-service/src/test/java/com/tianxing/oa/flow/extension/CandidateResolverBeanTest.java && git commit -m "feat(flow): add candidate *List resolvers for multi-instance (spec#2)"
```
期望:提交含 1 主类 + 1 测试。

- [ ] **Step 3:** 办结抄送硬化(Task 4)一提交:
```bash
cd /home/karl/Working/TianXing/OA && git add oa-server/crates/oa-flow-proxy/src/lib.rs && git commit -m "feat(flow): expand ccRoleCodes to flow_cc at start (node-cc P1 via start-time merge, spec#2)"
```
期望:提交含 1 rs;commit message 注明 P1 取舍(发起时合并)。

- [ ] **Step 4:** 自检不夹带无关文件(`.omc/*`、前端分片文件勿入本分片提交):
```bash
cd /home/karl/Working/TianXing/OA && git status --short && git log --oneline -3
```
期望:工作区无本分片遗留未提交源码;近 3 提交为上述 3 条。

---

## 关键发现 / 注意事项(交给汇总者)
- **`flow_definition_draft` 现有列**(`migrations/20260527000500_flow_module.sql` L20-34):`id, process_key, name, category, bpmn_xml, form_schema_json, status, version_hint, remark, created_by, created_at, updated_at, deleted_at` —— 新增 `wizard_model TEXT` 紧随 `form_schema_json` 语义最自然(均为草稿附存 JSON)。
- **`flow_cc` 写路径已存在**(`oa-flow-proxy/src/lib.rs::start_instance` L253-347):去重(`sort/dedup`)+ 限量(`truncate(50)`)+ 逐条 `INSERT INTO flow_cc(...)`,失败仅 warn 不阻断发起。Task 4 在此基础上叠加角色展开,**不新建链路**。
- **outbox 消费现状**(`oa-web/src/outbox_consumer.rs`):`dispatch_business` 仅在 `routing_key == "flow.approved"` 时动作,`flow.task.completed` 当前**只归档进 `flow_event_log`、不触发任何业务写**——这正是方案 A 成本高的根因(要新增分支 + Java 端补 `oa:cc` 解析与 title 元数据)。已据此选方案 B。
- **bean 单值 vs List 语义**:`supervisor()`/`deptLeader()` 用 `resolveFirst`(单主管),故 `*List` 版亦为单元素;`topLeader`/`role` 取 `org.resolve` 全量(多候选会签/或签)。Rust resolve 侧 `dept_leader` 与 `supervisor` 同实现(`resolve.rs` L48/L50),与 bean 一致,无歧义。
- **Task 4 Step 1 必须先 grep 角色-用户表真实命名**再落 SQL(我给的 `sys_user_role`/`sys_role`/`code` 是本仓常见命名的占位,需以 `resolve.rs` 的角色解析 SQL 为准),否则运行期会 `no such table/column`。
- **smoke 基线口径**:CLAUDE.md 写 273/0 已过时;memory 记双轨实跑 359/0。验证步骤以实跑退出码为准,勿硬比数字。
- 迁移新增后**必须 touch `oa-infra/src/db.rs`**(内嵌 `migrate!` 重编),否则运行期 `no such column: wizard_model`(memory 已有此坑记录)。

## 阶段B — 共享类型 + BPMN生成器

> **本阶段关键约束(浓缩自分片前置事实):** `bpmn-js@18.16.1` 已在 package.json 但其捆绑的 `bpmn-moddle@10.0.0` **不是 oa-web 直接依赖**——**禁止** `import BpmnModdle from 'bpmn-moddle'`(vue-tsc/vite 解析不到会红),校验改用 bpmn-js 自带 Modeler 的 headless `importXML`(对致命错误抛异常、对 `flowable:`/`oa:` 命名空间宽容)。生成器主链已实测 4 模型经 bpmn-moddle `fromXML` **0 warnings**、连通性+DI 齐全;已修一处真实 bug——条件节点后接普通节点会产生 `node_i→node_{i+1}` 重复连线,用"入边归前驱所有(`prevWasConditioned` 标志)"消除(链式网关亦验证通过)。`generateBpmn` 为 **async**(headless importXML 异步);即时预览用同步 `generateBpmnSync`。会签/或签 collection 依赖阶段A 的 `*List` 候选人方法。

### Task 6: 新建共享契约类型 `types/flowWizard.ts`
**Files:** Create `/home/karl/Working/TianXing/OA/oa-web/src/types/flowWizard.ts` / Test: 被 Task2 与后续 UI/flow.ts import,`pnpm build` vue-tsc 严格不红。

- [ ] **Step 1:** 创建目录与文件,写入与 spec#2 §统一契约逐字一致的类型(供 UI 与生成器共用,**唯一权威定义**):

```bash
mkdir -p /home/karl/Working/TianXing/OA/oa-web/src/types
```

```ts
// /home/karl/Working/TianXing/OA/oa-web/src/types/flowWizard.ts
// spec#2 P1 向导式建流程：共享契约类型（UI 与 BPMN 生成器共用，唯一权威定义）

/** 跳过条件：绑定表单字段 + 比较 + 值。空 = 该节点必经。 */
export interface WizardCondition {
  field: string
  op: 'gt' | 'ge' | 'lt' | 'le' | 'eq' | 'ne'
  value: string | number
}

/** 办结抄送：role=角色 code，user=用户 id（字符串）。 */
export interface WizardCc {
  type: 'role' | 'user'
  value: string
}

/** 单个审批节点。 */
export interface WizardNode {
  id: string                                                          // 前端生成的稳定 key（非 BPMN id）
  name: string                                                        // 如 "总经理审批"
  approverType: 'supervisor' | 'deptLeader' | 'topLeader' | 'role' | 'user'
  approverValue?: string                                             // role→角色 code；user→用户 id；其余留空
  mode: 'single' | 'and' | 'or'                                      // 单人 / 会签(全部通过) / 或签(一人即过)
  condition?: WizardCondition                                        // 跳过条件（空=必经）
  cc?: WizardCc[]                                                    // 办结抄送
  readonlyFields?: string[]                                          // 该节点只读的表单字段 key
}

/** 向导整体模型；也是草稿附存的 JSON（wizard_model 列）。 */
export interface FlowWizardModel {
  processKey: string
  name: string
  category: string
  formKey: string
  nodes: WizardNode[]
}
```

- [ ] **Step 2:** 类型自检(无运行期代码,靠 build):
```bash
cd /home/karl/Working/TianXing/OA/oa-web && npx vue-tsc --noEmit 2>&1 | grep -i "flowWizard" || echo "flowWizard.ts: no type errors"
```
期望:无 flowWizard 相关报错。

---

### Task 7: 新建生成器 `composables/useBpmnGenerator.ts`(validateModel + generateBpmn,核心产物)
**Files:** Create `/home/karl/Working/TianXing/OA/oa-web/src/composables/useBpmnGenerator.ts` / Test: Step3 Node 离线 harness 经 bpmn-moddle `fromXML` 0 warnings；Step4 `pnpm build` 严格通过。

- [ ] **Step 1:** 写入完整生成器。以下代码块为**逐字可粘贴的最终实现**(已对 4 个模型实测:0 warnings、无重复连线、连通性+DI 齐全):

```ts
// /home/karl/Working/TianXing/OA/oa-web/src/composables/useBpmnGenerator.ts
// spec#2 P1 BPMN 生成器：FlowWizardModel → 合法 BPMN 2.0 XML（含 bpmndi DI）。
// 纯字符串/模板拼装 + 转义；生成后用 bpmn-js 自带 moddle 解析校验合法性。
import type { FlowWizardModel, WizardCondition, WizardNode } from '@/types/flowWizard'

// ───────────────────────── 工具 ─────────────────────────

/** XML 文本/属性转义。注意 ${...} 表达式里的 > < 也必须转义成实体。 */
function esc(s: unknown): string {
  return String(s ?? '')
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;')
    .replace(/'/g, '&apos;')
}

const PROCESS_KEY_RE = /^[a-zA-Z][a-zA-Z0-9_-]*$/

/** op → SpEL 运算符（用 XML 实体，因将嵌入 ${...} 文本节点/属性）。 */
const OP_MAP: Record<WizardCondition['op'], string> = {
  gt: '&gt;', ge: '&gt;=', lt: '&lt;', le: '&lt;=', eq: '==', ne: '!=',
}

/** 数值不加引号；字符串加单引号（值本身仍走 esc）。 */
function renderConditionValue(value: string | number): string {
  const isNum = typeof value === 'number' || /^-?\d+(\.\d+)?$/.test(String(value).trim())
  return isNum ? String(value).trim() : `'${esc(String(value))}'`
}

/** 生成 conditionExpression 文本：${field op value}。 */
function conditionExpr(c: WizardCondition): string {
  return `\${${esc(c.field)} ${OP_MAP[c.op]} ${renderConditionValue(c.value)}}`
}

/** 单人审批的 assignee 表达式（supervisor/deptLeader/topLeader/user）。 */
function singleAssigneeExpr(n: WizardNode): string {
  switch (n.approverType) {
    case 'supervisor': return '${candidate.supervisor(applicantId)}'
    case 'deptLeader': return '${candidate.deptLeader(applicantId)}'
    case 'topLeader':  return '${candidate.topLeader(applicantId)}'
    case 'user':       return `\${candidate.user(${n.approverValue ?? ''})}`
    default:           return ''
  }
}

/** multiInstance collection 表达式（会签/或签用，后端契约新增的 *List 方法）。 */
function collectionExpr(n: WizardNode): string {
  switch (n.approverType) {
    case 'supervisor': return '${candidate.supervisorList(applicantId)}'
    case 'deptLeader': return '${candidate.deptLeaderList(applicantId)}'
    case 'topLeader':  return '${candidate.topLeaderList(applicantId)}'
    case 'user':       return `\${candidate.userList(${n.approverValue ?? ''})}`
    case 'role':       return `\${candidate.roleList('${n.approverValue ?? ''}')}`
    default:           return ''
  }
}

// ───────────────────────── 校验 ─────────────────────────

/** 校验向导模型；返回中文错误数组，空数组=通过。 */
export function validateModel(m: FlowWizardModel): string[] {
  const errs: string[] = []
  if (!m.processKey?.trim()) errs.push('流程标识（processKey）不能为空')
  else if (!PROCESS_KEY_RE.test(m.processKey.trim())) errs.push('流程标识只能用英文字母开头，含字母/数字/下划线/连字符（防中文导致部署失败）')
  if (!m.name?.trim()) errs.push('流程名称不能为空')
  if (!m.formKey?.trim()) errs.push('请选择绑定的表单')
  if (!Array.isArray(m.nodes) || m.nodes.length === 0) errs.push('至少需要一个审批节点')

  ;(m.nodes || []).forEach((n, i) => {
    const tag = `第 ${i + 1} 个节点（${n.name || '未命名'}）`
    if (!n.name?.trim()) errs.push(`${tag}：节点名称不能为空`)
    if (!n.approverType) errs.push(`${tag}：未选择审批人类型`)
    if ((n.approverType === 'role' || n.approverType === 'user') && !n.approverValue?.trim()) {
      errs.push(`${tag}：${n.approverType === 'role' ? '请选择审批角色' : '请指定审批人'}`)
    }
    if (n.condition) {
      if (!n.condition.field?.trim()) errs.push(`${tag}：跳过条件未选择表单字段`)
      if (!OP_MAP[n.condition.op]) errs.push(`${tag}：跳过条件比较符非法`)
      if (n.condition.value === '' || n.condition.value === undefined || n.condition.value === null) {
        errs.push(`${tag}：跳过条件未填写比较值`)
      }
    }
    ;(n.cc || []).forEach((c, j) => {
      if (!c.value?.trim()) errs.push(`${tag}：第 ${j + 1} 个抄送对象未选择`)
    })
  })
  return errs
}

// ───────────────────────── 生成 ─────────────────────────

interface DiShape { id: string; w: number; h: number; x: number; y: number; cy: number }

/** 单个 userTask 的 XML（含 extensionElements: oa:fieldPerm / oa:cc，及会签/或签 multiInstance）。 */
function buildUserTask(n: WizardNode, idx: number, formKey: string): string {
  const id = `node_${idx}`
  const multi = n.mode === 'and' || n.mode === 'or'
  const lines: string[] = []

  let attrs = `id="${id}" name="${esc(n.name)}" flowable:formKey="${esc(formKey)}"`
  if (!multi) {
    if (n.approverType === 'role') {
      attrs += ` flowable:candidateUsers="${esc(`\${candidate.role('${n.approverValue ?? ''}')}`)}"`
    } else {
      attrs += ` flowable:assignee="${esc(singleAssigneeExpr(n))}"`
    }
  } else {
    // 会签/或签：assignee 取 multiInstance 的逐实例变量
    attrs += ` flowable:assignee="${esc('${assignee_var}')}"`
  }
  lines.push(`    <userTask ${attrs}>`)

  const ro = n.readonlyFields ?? []
  const cc = n.cc ?? []
  if (ro.length || cc.length) {
    lines.push('      <extensionElements>')
    for (const f of ro) lines.push(`        <oa:fieldPerm field="${esc(f)}" mode="readonly"/>`)
    for (const c of cc) lines.push(`        <oa:cc type="${esc(c.type)}" value="${esc(c.value)}"/>`)
    lines.push('      </extensionElements>')
  }

  if (multi) {
    const completion = n.mode === 'and'
      ? esc('${nrOfCompletedInstances == nrOfInstances}')   // 会签：全部完成
      : esc('${nrOfCompletedInstances >= 1}')               // 或签：一人即过
    lines.push(`      <multiInstanceLoopCharacteristics isSequential="false" flowable:collection="${esc(collectionExpr(n))}" flowable:elementVariable="assignee_var">`)
    lines.push(`        <completionCondition>${completion}</completionCondition>`)
    lines.push('      </multiInstanceLoopCharacteristics>')
  }

  lines.push('    </userTask>')
  return lines.join('\n')
}

/** 向导模型 → BPMN 2.0 XML 字符串（含 DI）。同步生成，非法不在此抛错（交由 validateBpmnXml）。 */
function renderBpmn(m: FlowWizardModel): string {
  const nodes = m.nodes
  const proc: string[] = []
  const flows: { id: string; src: string; tgt: string; cond?: string }[] = []
  let flowIdx = 0
  const addFlow = (src: string, tgt: string, cond?: string) => {
    flows.push({ id: `f${flowIdx++}`, src, tgt, cond })
  }

  const nodeId = (i: number) => `node_${i}`
  const gwId = (i: number) => `gw_${i}`
  // 到达节点 i 的"入口元素"：有条件→其网关，否则→节点本身；越界→end
  const entryRef = (i: number) => (i >= nodes.length ? 'end' : (nodes[i].condition ? gwId(i) : nodeId(i)))

  proc.push('    <startEvent id="start" name="发起" flowable:initiator="applicantUsername"/>')

  // 入边归"前驱"所有：条件节点负责 gw->node / gw->skip / node->next；
  // 普通节点仅当其前驱"非条件节点"时才补一条 prev->node（否则前驱已连过来，避免重复连线）。
  let prevRef = 'start'
  let prevWasConditioned = false
  for (let i = 0; i < nodes.length; i++) {
    const n = nodes[i]
    const nextEntry = entryRef(i + 1)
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
      if (!prevWasConditioned) addFlow(prevRef, nodeId(i))
      proc.push(buildUserTask(n, i, m.formKey))
      prevRef = nodeId(i)
      prevWasConditioned = false
    }
  }
  if (nodes.length === 0) addFlow('start', 'end')
  else if (!prevWasConditioned) addFlow(prevRef, 'end')      // 末节点若为条件节点，其 node->end 已连
  proc.push('    <endEvent id="end" name="结束"/>')

  const flowXml = flows.map((f) =>
    f.cond
      ? `    <sequenceFlow id="${f.id}" sourceRef="${f.src}" targetRef="${f.tgt}"><conditionExpression xsi:type="tFormalExpression">${f.cond}</conditionExpression></sequenceFlow>`
      : `    <sequenceFlow id="${f.id}" sourceRef="${f.src}" targetRef="${f.tgt}"/>`,
  )

  // ── 线性 DI 布局：从左到右，元素中线对齐 ──
  const Y = 160, TASK_W = 110, TASK_H = 70, EV = 36, GW = 50, GAP = 70
  const shapes: DiShape[] = []
  let x = 150
  const place = (id: string, w: number, h: number) => {
    const y = Y + (TASK_H - h) / 2
    shapes.push({ id, w, h, x, y, cy: y + h / 2 })
    x += w + GAP
  }
  place('start', EV, EV)
  for (let i = 0; i < nodes.length; i++) {
    if (nodes[i].condition) place(gwId(i), GW, GW)
    place(nodeId(i), TASK_W, TASK_H)
  }
  place('end', EV, EV)
  const byId = Object.fromEntries(shapes.map((s) => [s.id, s]))

  const diShapes = shapes.map((s) =>
    `      <bpmndi:BPMNShape id="Shape_${s.id}" bpmnElement="${s.id}"><omgdc:Bounds x="${s.x}" y="${s.y}" width="${s.w}" height="${s.h}"/></bpmndi:BPMNShape>`)
  const diEdges = flows.map((f) => {
    const a = byId[f.src]; const b = byId[f.tgt]
    if (!a || !b) return ''
    return `      <bpmndi:BPMNEdge id="Edge_${f.id}" bpmnElement="${f.id}"><omgdi:waypoint x="${a.x + a.w}" y="${a.cy}"/><omgdi:waypoint x="${b.x}" y="${b.cy}"/></bpmndi:BPMNEdge>`
  }).filter(Boolean)

  return `<?xml version="1.0" encoding="UTF-8"?>
<definitions xmlns="http://www.omg.org/spec/BPMN/20100524/MODEL"
             xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"
             xmlns:flowable="http://flowable.org/bpmn"
             xmlns:oa="http://tianxing-oa.com/bpmn"
             xmlns:bpmndi="http://www.omg.org/spec/BPMN/20100524/DI"
             xmlns:omgdc="http://www.omg.org/spec/DD/20100524/DC"
             xmlns:omgdi="http://www.omg.org/spec/DD/20100524/DI"
             targetNamespace="http://tianxing-oa.com/processes">
  <process id="${esc(m.processKey)}" name="${esc(m.name)}" isExecutable="true">
${proc.join('\n')}
${flowXml.join('\n')}
  </process>
  <bpmndi:BPMNDiagram id="BPMNDiagram_${esc(m.processKey)}">
    <bpmndi:BPMNPlane id="BPMNPlane_${esc(m.processKey)}" bpmnElement="${esc(m.processKey)}">
${diShapes.join('\n')}
${diEdges.join('\n')}
    </bpmndi:BPMNPlane>
  </bpmndi:BPMNDiagram>
</definitions>`
}

/**
 * 用 bpmn-js 自带 moddle 解析校验合法性（headless：不挂 DOM、不渲染）。
 * 致命解析错误会 throw；未注册命名空间（flowable:/oa:）按现网范本一样宽容放行。
 * 注意：不直接 import 'bpmn-moddle'（非 oa-web 直接依赖，vite/vue-tsc 解析不到）。
 */
async function validateBpmnXml(xml: string): Promise<void> {
  // 动态 import，避免在不需要校验时把 bpmn-js 全量打进首屏
  const { default: BpmnModeler } = await import('bpmn-js/lib/Modeler')
  const headless = new BpmnModeler()
  try {
    await headless.importXML(xml) // 失败抛异常；warnings 不致命
  } finally {
    try { headless.destroy() } catch { /* ignore */ }
  }
}

/**
 * 主入口：向导模型 → BPMN XML。先 validateModel；再渲染；再 moddle 解析校验。任一不过则抛错。
 */
export async function generateBpmn(m: FlowWizardModel): Promise<string> {
  const errs = validateModel(m)
  if (errs.length) throw new Error('流程配置不合法：\n' + errs.join('\n'))
  const xml = renderBpmn(m)
  try {
    await validateBpmnXml(xml)
  } catch (e: unknown) {
    const msg = e instanceof Error ? e.message : String(e)
    throw new Error('生成的 BPMN 未通过解析校验：' + msg)
  }
  return xml
}

/** 同步版（不做 moddle 校验，仅 validateModel + 渲染）。预览/草稿暂存等无需异步场景用。 */
export function generateBpmnSync(m: FlowWizardModel): string {
  const errs = validateModel(m)
  if (errs.length) throw new Error('流程配置不合法：\n' + errs.join('\n'))
  return renderBpmn(m)
}

export function useBpmnGenerator() {
  return { validateModel, generateBpmn, generateBpmnSync }
}
```

> 关键设计说明(供后续 UI/backend 分片对齐):
> - `generateBpmn` 是 **async**(headless `importXML` 异步)。UI 发布/转高级时 `await generateBpmn(model)`;若只需即时预览(喂 `BpmnViewer`)用同步的 `generateBpmnSync`(BpmnViewer 仅靠 DI 渲染,无需 moddle 复校)。
> - multiInstance collection 用 `${candidate.{type}List(...)}`/`roleList('code')`/`userList(id)` —— **依赖 backend 分片在 `CandidateResolverBean` 新增 `supervisorList/deptLeaderList/topLeaderList/roleList/userList` 返回 `List<String>`**(单值方法包成单元素 List)。
> - `oa:cc` 仅作扩展标记入 XML,真正写 `flow_cc` 由 backend 分片消费(complete 事件回流 / 发起时合并,二选一在 backend 分片裁定)。生成器侧只负责把每个节点的 cc 标进对应 userTask 的 extensionElements。

- [ ] **Step 2:** 类型与导入自检:
```bash
cd /home/karl/Working/TianXing/OA/oa-web && npx vue-tsc --noEmit 2>&1 | grep -iE "useBpmnGenerator|flowWizard" || echo "generator: no type errors"
```
期望:无报错。(`import('bpmn-js/lib/Modeler')` 动态导入与现网 `import BpmnJS from 'bpmn-js/lib/Modeler'` 同源,Vite 可解析。)

- [ ] **Step 3:** 离线生成器正确性 harness(临时 `.mjs`,直接调 bpmn-moddle 校验,**已实测 4 模型 0 warnings**)。此步把生成逻辑等价拷进 Node 脚本验证(因 `import('bpmn-js/lib/Modeler')` 需浏览器环境,Node 端用其捆绑的 `bpmn-moddle/dist/index.esm.js` 默认导出工厂校验,等价覆盖 XML 合法性):
```bash
# 校验路径（pnpm 扁平化后实际路径，按需 ls 确认）
ls /home/karl/Working/TianXing/OA/oa-web/node_modules/.pnpm/bpmn-moddle@10.0.0/node_modules/bpmn-moddle/dist/index.esm.js
```
harness 断言:① `moddle.fromXML` 返回 `warnings.length === 0`;② 无重复 `src->tgt` 连线;③ 每个 node/gateway 均有入边(start 除外)、出边(end 除外)、对应 `BPMNShape`。覆盖模型:单人+只读、或签+条件+抄送、会签角色、user 指定人+字符串条件(`eq`)、**连续两个条件节点(链式网关)**。(上述断言在本任务交付前均已跑通,见交付说明。)

- [ ] **Step 4:** 整体构建(最终验证门):
```bash
cd /home/karl/Working/TianXing/OA/oa-web && pnpm build 2>&1 | tail -15
```
期望:`vue-tsc --noEmit` 与 `vite build` 均成功(生成器与新类型不引入类型错)。

---

### Task 8: 端到端渲染冒烟(生成的 XML 能被 BpmnViewer 渲染 + 转高级模式可编辑)
**Files:** Test only(不改文件)/ Modify: 无 — 本任务是联调验证点,真正接线在 UI 分片。

- [ ] **Step 1:** `BpmnViewer` 渲染验证(手测/Playwright 思路,UI 分片接入后执行):在 `FlowWizard.vue` 把 `generateBpmnSync(model)` 的输出喂给 `<BpmnViewer :xml="..."/>`。期望:左→右线性图,start 圆 → userTask 圆角矩形 → 条件节点前出现菱形网关(`exclusiveGateway` → `n.kind==='gateway'` 菱形)→ end 圆;连线带箭头;条件流可见网关分叉(命中/跳过两条边)。**理由 BpmnViewer 只读 `BPMNShape/BPMNEdge/Bounds/waypoint`,生成器 DI 已逐一对齐(实测 connectivity+DI ALL OK)。**

- [ ] **Step 2:** 转高级模式验证:把同一 XML 传给 `BpmnModeler.vue` 的 `setXml`(其 `importXML` 用 bpmn-js Modeler)。期望:画布正常渲染、选中 userTask 能在属性面板看到 `flowable:assignee`/`candidateUsers`/`formKey` 及 `oa:fieldPerm` 只读字段(`collectReadonlyFields` 读 `oa:fieldPerm`)。**这同时复证生成 XML 的 moddle 合法性(与 `generateBpmn` 内 headless 校验同源)。**

- [ ] **Step 3:** 真发布端到端(由 backend+UI 联调时执行,本分片只给判据):向导建"金额>5000 走总经理(或签)+ 抄送财务"流程 → `await generateBpmn(model)` → `draftApi.create({...bpmnXml, wizardModel})` → `draftApi.publish` → 流程目录发起。期望:金额>5000 进总经理节点(`gw` 命中 `${amount > 5000}`)、否则跳过;或签语义(`nrOfCompletedInstances >= 1`)一人审批即过;`oa:cc` 经 backend 链路落 `flow_cc`(财务可见抄送)。**依赖:① backend 分片的 `*List` 候选人方法;② 草稿表 `wizard_model` 列;③ UI 分片的 FlowWizard 页。** 三者就绪后此步才能完整跑通。

- [ ] **Step 4:** 回归不破:
```bash
cd /home/karl/Working/TianXing/OA && ./scripts/oa-dev.sh smoke
```
(起常驻服务须 `dangerouslyDisableSandbox`)期望:基线 359/0 不回归(本分片仅新增前端文件,不改路由/接口,smoke 不应变化)。

---

### Task 9: 提交(Conventional Commits,精确 git add)
**Files:** Modify: 仅本分片新增的两个文件。

- [ ] **Step 1:** 精确提交生成器与类型(不裹挟其它分片改动):
```bash
cd /home/karl/Working/TianXing/OA && git add oa-web/src/types/flowWizard.ts oa-web/src/composables/useBpmnGenerator.ts && git commit -m "feat(flow): wizard model contract types + BPMN generator (spec#2 P1)

- types/flowWizard.ts: FlowWizardModel/WizardNode/WizardCondition/WizardCc 共享契约
- composables/useBpmnGenerator.ts: validateModel(中文校验) + generateBpmn(模型→BPMN2.0 含DI)
  候选人表达式/会签或签 multiInstance/exclusiveGateway 跳过条件/oa:fieldPerm/oa:cc/线性DI
  生成后经 bpmn-js 自带 moddle headless importXML 校验合法性
- 实测 4 模型 bpmn-moddle fromXML 0 warnings、无重复连线、连通性+DI 齐全"
```
期望:提交成功,`git show --stat HEAD` 仅含这两个文件。

---

## 交付说明(给汇总/编排)

- **核心产物已实测正确**:`generateBpmn` 生成的 XML 经 `bpmn-moddle@10.0.0`(bpmn-js 捆绑)`fromXML` 解析,4 个模型(含或签/会签/条件网关/链式网关/user+字符串条件)**均 0 warnings、无重复 `src->tgt` 连线、每元素入边/出边/DI 形状齐全**。
- **一处真实 bug 已在生成器内修复**:条件节点后接普通节点会产生 `node_i→node_{i+1}` 重复连线;以"入边归前驱所有(`prevWasConditioned` 标志)"消除,连续条件网关亦验证通过。
- **依赖关系(给 backend/UI 分片)**:
  1. 会签/或签 collection 调 `${candidate.{supervisor|deptLeader|topLeader}List(applicantId)}` / `roleList('code')` / `userList(id)` → **backend 分片须在 `CandidateResolverBean` 新增这 5 个返回 `List<String>` 的方法**(单值方法包成单元素 List)。
  2. `oa:cc` 仅入 XML 标记 → **真正写 `flow_cc` 由 backend 分片消费**(complete 回流 或 发起时合并,二选一)。
  3. 草稿附存 `wizardModel` JSON → **依赖草稿表 `wizard_model` 列 + flow.ts `draftApi`/`DraftDetail` 加 `wizardModel` 字段**(UI/backend 分片)。
- **校验路径选型(重要)**:**禁止** `import BpmnModdle from 'bpmn-moddle'`(非 oa-web 直接依赖,vue-tsc/vite 解析失败);用 `await import('bpmn-js/lib/Modeler')` 的 headless `importXML` 校验(与现网 `BpmnModeler.vue` 同源)。
- **关键文件路径**:
  - `/home/karl/Working/TianXing/OA/oa-web/src/types/flowWizard.ts`(新建)
  - `/home/karl/Working/TianXing/OA/oa-web/src/composables/useBpmnGenerator.ts`(新建)

## 阶段C — 前端API与角色下拉

> **本阶段已确认事实(浓缩自分片实测):** 草稿明细类型在本仓实际叫 **`FlowDraft`**(非设计文档口径的 `DraftDetail`),payload 为 `CreateDraft`/`UpdateDraft`——改动落这三处加 `wizardModel?: string`(JSON字符串,与后端 `wizard_model TEXT` 对齐)。`GET /org/roles`(`list_roles`→`Vec<RoleDTO>`,camelCase `roleCode`/`roleName`)与 `orgApi.listRoles()` **均已存在**,**不新增后端端点**,仅加 `roleOptions()` 映射便捷方法(label=roleName,value=roleCode)+ `RoleOption` 类型。`flowWizard.ts` 由阶段B新建,本阶段只 import 不重定义。

### Task 10: flow.ts —— 草稿 payload 与明细类型增加 `wizardModel?` 字段

**Files:**
- Modify: `/home/karl/Working/TianXing/OA/oa-web/src/api/flow.ts`
  - `FlowDraft` interface(行 280-283)
  - `CreateDraft` interface(行 285-292)
  - `UpdateDraft` interface(行 294-300)
- Test: `cd /home/karl/Working/TianXing/OA/oa-web && pnpm build`(vue-tsc 严格,见 Task 13)

- [ ] **Step 1:** 给草稿明细类型 `FlowDraft` 增 `wizardModel?:string`。把(行 280-283):

  ```ts
  export interface FlowDraft extends FlowDraftSummary {
    bpmnXml: string
    formSchemaJson?: string
  }
  ```

  替换为:

  ```ts
  export interface FlowDraft extends FlowDraftSummary {
    bpmnXml: string
    formSchemaJson?: string
    /** 向导模型 JSON 字符串（FlowWizardModel 序列化）；高级模式存空。与后端 flow_definition_draft.wizard_model 对齐。 */
    wizardModel?: string
  }
  ```

  期望:类型多一个可选字段,无 vue-tsc 报错。

- [ ] **Step 2:** 给 `CreateDraft` payload 增 `wizardModel?:string`。把(行 285-292):

  ```ts
  export interface CreateDraft {
    processKey: string
    name: string
    category?: string
    bpmnXml: string
    formSchemaJson?: string
    remark?: string
  }
  ```

  替换为:

  ```ts
  export interface CreateDraft {
    processKey: string
    name: string
    category?: string
    bpmnXml: string
    formSchemaJson?: string
    remark?: string
    /** 向导模型 JSON 字符串（JSON.stringify(FlowWizardModel)）；向导模式必传，高级模式可省。 */
    wizardModel?: string
  }
  ```

  期望:`draftApi.create(req)` 现在可携带 `wizardModel`,后端 draft.rs 落库。

- [ ] **Step 3:** 给 `UpdateDraft` payload 增 `wizardModel?:string`。把(行 294-300):

  ```ts
  export interface UpdateDraft {
    name?: string
    category?: string
    bpmnXml?: string
    formSchemaJson?: string
    remark?: string
  }
  ```

  替换为:

  ```ts
  export interface UpdateDraft {
    name?: string
    category?: string
    bpmnXml?: string
    formSchemaJson?: string
    remark?: string
    /** 向导模型 JSON 字符串；置空字符串表示清除（转为高级模式）。 */
    wizardModel?: string
  }
  ```

  期望:`draftApi.update(id, p)` 可携带 `wizardModel`。`draftApi.create/update/get/publish` 方法体本身无需改动(它们直接透传 payload 对象、`get` 返回 `FlowDraft`),仅类型扩展即可。

---

### Task 11: org.ts —— 确认 `listRoles()` 并补角色下拉便捷封装

**Files:**
- Modify: `/home/karl/Working/TianXing/OA/oa-web/src/api/org.ts`
  - 在 `orgApi` 的 Role 区块(行 189-193)后追加 `roleOptions()`
  - 在文件类型区(`RoleDTO` 之后,如行 113 后)新增轻量 `RoleOption` 类型
- Test: `cd /home/karl/Working/TianXing/OA/oa-web && pnpm build`

- [ ] **Step 1:** 确认结论(无需新增后端端点):`orgApi.listRoles()`(行 190)已封装 `GET /org/roles` 返回 `RoleDTO[]`,Rust `list_roles` handler 实测返回 `Vec<RoleDTO>`,字段 `roleCode` / `roleName`(camelCase)。向导审批人/抄送下拉直接复用此端点,**不新建 `roles()` 方法、不动后端**。本步骤仅做认知确认,无代码改动。

- [ ] **Step 2:** 新增下拉选项类型 `RoleOption`。在 `RoleUpdateReq` 定义之后(行 113 之后)插入:

  ```ts
  /** 角色下拉选项（向导审批人=role / 抄送=role 用）：label=role_name, value=role_code。 */
  export interface RoleOption {
    label: string   // 角色名称 role_name
    value: string   // 角色编码 role_code（WizardNode.approverValue / WizardCc.value 使用）
  }
  ```

  期望:与 spec 契约 `WizardNode.approverValue`(role 时为 role_code)、`WizardCc.value`(role 时为 role_code)对齐。

- [ ] **Step 3:** 在 `orgApi` 的 Role 区块(行 190-193)的 `deleteRole` 行之后追加便捷方法 `roleOptions()`。把(行 189-193):

  ```ts
    // Role
    listRoles()                                        { return http.get<any, RoleDTO[]>('/org/roles') },
    createRole(req: RoleCreateReq)                     { return http.post<any, { id: string }>('/org/roles', req) },
    updateRole(id: string, req: RoleUpdateReq)         { return http.put<any, { ok: boolean }>(`/org/roles/${id}`, req) },
    deleteRole(id: string)                             { return http.delete<any, { ok: boolean }>(`/org/roles/${id}`) },
  ```

  替换为:

  ```ts
    // Role
    listRoles()                                        { return http.get<any, RoleDTO[]>('/org/roles') },
    createRole(req: RoleCreateReq)                     { return http.post<any, { id: string }>('/org/roles', req) },
    updateRole(id: string, req: RoleUpdateReq)         { return http.put<any, { ok: boolean }>(`/org/roles/${id}`, req) },
    deleteRole(id: string)                             { return http.delete<any, { ok: boolean }>(`/org/roles/${id}`) },
    /** 角色下拉选项（label=role_name, value=role_code）；复用 GET /org/roles，向导审批人/抄送下拉用。 */
    async roleOptions(): Promise<RoleOption[]> {
      const roles = await http.get<any, RoleDTO[]>('/org/roles')
      return roles.map(r => ({ label: r.roleName, value: r.roleCode }))
    },
  ```

  期望:向导 UI 调 `orgApi.roleOptions()` 即得 `[{label,value}]`,直接喂 `el-select`/`el-option`。响应拦截器在 `code===0` 时已取出 `data`(`RoleDTO[]`),故 `await http.get(...)` 拿到的就是数组,`.map` 安全。

---

### Task 12: 一致性自检 —— 不重复定义 flowWizard 类型 / 字段三处对齐

**Files:**
- Read-only verify: `/home/karl/Working/TianXing/OA/oa-web/src/types/flowWizard.ts`(generator 分片产出)
- Test: grep 断言

- [ ] **Step 1:** 确认本分片**未**新建或重定义 `flowWizard.ts`。运行:

  ```bash
  grep -rn "interface FlowWizardModel\|interface WizardNode\|interface WizardCondition\|interface WizardCc" /home/karl/Working/TianXing/OA/oa-web/src/api/flow.ts /home/karl/Working/TianXing/OA/oa-web/src/api/org.ts
  ```

  期望:**无任何输出**(这些类型只许在 `types/flowWizard.ts` 由 generator 分片定义)。本分片若需引用,统一 `import type { FlowWizardModel } from '@/types/flowWizard'`。

- [ ] **Step 2:** 确认 `wizardModel` 三处命名/类型一致(前端 `string` JSON ↔ 后端 `wizard_model TEXT`):

  ```bash
  grep -n "wizardModel" /home/karl/Working/TianXing/OA/oa-web/src/api/flow.ts
  ```

  期望:在 `FlowDraft`、`CreateDraft`、`UpdateDraft` 各出现一次,均为 `wizardModel?: string`。与 backend 分片 draft.rs 的 `wizard_model: Option<String>`(序列化 camelCase `wizardModel`)对齐。

---

### Task 13: 构建验证(vue-tsc 严格)

**Files:** Test only

- [ ] **Step 1:** 若 generator 分片尚未产出 `types/flowWizard.ts` 且本分片代码已 `import` 它,则会因缺文件报错。本分片当前**不** import 该文件(仅 org.ts/flow.ts 自有类型),故可独立构建。运行:

  ```bash
  cd /home/karl/Working/TianXing/OA/oa-web && pnpm build
  ```

  期望:`vue-tsc --noEmit` 通过、`vite build` 成功、退出码 0。新增的 `wizardModel?`、`RoleOption`、`roleOptions()` 均不破坏现有类型。

- [ ] **Step 2:** 端到端口径(留给集成阶段,本分片仅保证类型/封装就绪):向导建流程 → 草稿带 `wizardModel` 落库 → 发布 → 流程目录发起,角色下拉 `roleOptions()` 选项 value=role_code 能被生成器写入候选人表达式 `${candidate.role('{role_code}')}`。此步依赖 generator + backend + UI 分片合并后,经 `oa-dev.sh restart`(须 dangerouslyDisableSandbox)+ 手测/Playwright 验证。

---

### Task 14: 提交(Conventional Commits,精确 git add)

**Files:** Test/commit only

- [ ] **Step 1:** 仅提交本分片改动的两文件:

  ```bash
  cd /home/karl/Working/TianXing/OA && git add oa-web/src/api/flow.ts oa-web/src/api/org.ts && git commit -m "feat(flow-wizard): draft wizardModel field + role select helper (spec#2 P1 frontend-api)"
  ```

  期望:仅 `flow.ts`、`org.ts` 进入提交;不夹带其它分片文件。

---

## 交接给其它分片的契约摘要

- **给 generator 分片:** `wizardModel` 是 `JSON.stringify(model)` 的字符串;角色 value 用 role_code(对应 `${candidate.role('{value}')}`)。`types/flowWizard.ts` 由你新建,我只 import。
- **给 backend 分片:** 草稿 payload 新增可选 `wizardModel: string`(JSON);`draftApi.get` 期望 `FlowDraft.wizardModel?: string`。须与 draft.rs 的 `wizard_model: Option<String>`(camelCase 序列化)对齐。
- **给 UI 分片:** 审批人/抄送角色下拉调 `orgApi.roleOptions()` → `RoleOption[] = {label: role_name, value: role_code}`;无需新后端端点。

## 关键事实(影响验收,务必知悉)
1. 草稿明细类型实际名为 **`FlowDraft`**(设计文档写的 `DraftDetail` 在本仓不存在),改动落在 `FlowDraft`/`CreateDraft`/`UpdateDraft` 三处。文件:`/home/karl/Working/TianXing/OA/oa-web/src/api/flow.ts`。
2. `GET /org/roles` 端点与 `orgApi.listRoles()` **均已存在**,Rust 返回 `Vec<RoleDTO>`(camelCase `roleCode`/`roleName`,实测自 `oa-org/src/dto.rs:220-223`)。所以本分片**不新增** `roles()` 端点,只加 `roleOptions()` 映射便捷方法 + `RoleOption` 类型。文件:`/home/karl/Working/TianXing/OA/oa-web/src/api/org.ts`。
3. `oa-web/src/types/flowWizard.ts` 当前**不存在**,由 generator 分片新建;本分片严格只 import、不重定义(Task 12 grep 守卫)。
4. 主验证 = `cd /home/karl/Working/TianXing/OA/oa-web && pnpm build`(vue-tsc 严格),无单测框架,不引入 vitest。

## 阶段D — 向导UI(竖向流程构建器)

> **本阶段已确认事实(浓缩自分片):** 角色下拉用 `orgApi.listRoles()`→`RoleDTO[]`(或阶段C的 `roleOptions()`);选人复用 `@/components/flow/UserPicker.vue`(dialog,props visible/multiple,emit confirm),姓名用 `@/composables/useUserNames` 的 `nameOf`;表单字段来源 `formSchemaApi.list()`(取 formKey)+ `formSchemaApi.active(formKey)`(`schemaJson`→`FormSchemaObj.fields[]`,每个 `FormField` 有 key/label/type/options);草稿/发布链复用 `draftApi.create/update/get/publish` + `flowApi.deploy`;高级模式门控 `auth.hasPerm('flow.definition.write') || auth.hasPerm('*')`。路由改造:`flow/designer` 与 `flow/designer/:id` 由直接 import Designer.vue 改为分发壳 `DesignerEntry.vue`(默认向导,`?mode=advanced` 或带 `?key`(从已部署定义来)走高级,保留 Designer.vue 不动)。本阶段 Task 17/19 依赖阶段B/C 产物,Task 15/16/18 可独立先行。

### Task 15: 新建竖向链子组件 WizardChain + WizardNodeCard

**Files:**
- Create: `/home/karl/Working/TianXing/OA/oa-web/src/components/flow/wizard/WizardNodeCard.vue`
- Create: `/home/karl/Working/TianXing/OA/oa-web/src/components/flow/wizard/WizardChain.vue`
- Test: `cd /home/karl/Working/TianXing/OA/oa-web && pnpm build`(本任务结束时整体编译,允许暂引用尚未建的 `flowWizard.ts` 类型——若该类型未就绪,本地临时内联类型 stub,联调切真实 import)

- [ ] **Step 1:** 建 `WizardNodeCard.vue`。props `{ node: WizardNode; index: number; fieldLabelMap: Record<string,string> }`,emit `{ edit:[]; remove:[] }`。展示:节点序号徽标、`node.name`、审批人摘要(`approverType` 中文映射: supervisor→直接主管 / deptLeader→部门负责人 / topLeader→顶级负责人 / role→角色 / user→指定人;role/user 显示 `approverValue` 经 `nameOf`/角色名解析)、审批方式标签(single→单人 / and→会签 / or→或签)、若有 `condition` 顶部显示 "仅当 {字段label} {op中文} {value}" 标签(op 映射 gt→大于/ge→不小于/lt→小于/le→不大于/eq→等于/ne→不等于),若有 `cc` 显示 "抄送 N 人/角色",若有 `readonlyFields` 显示 "只读 N 字段"。右侧两按钮:编辑(`@click="emit('edit')"`)、删除(`@click="emit('remove')"`,带 `ElMessageBox.confirm`)。卡片整体 `@click="emit('edit')"`。审批人 role 名用 props 传入或内部 `orgApi.listRoles` 缓存解析;user 名用 `useUserNames().nameOf(approverValue)`。

- [ ] **Step 2:** 建 `WizardChain.vue`。props `{ nodes: WizardNode[]; fieldLabelMap: Record<string,string> }`,emit `{ add:[insertAt:number]; edit:[index:number]; remove:[index:number] }`。竖向布局:顶部固定 "发起人" 节点(图标 + 当前用户名,只读不可编辑),其后 `v-for` 渲染 `WizardNodeCard`(透传 node/index/fieldLabelMap,转发 edit/remove),每两节点之间及发起人后、末节点后渲染一个竖向连接线 + 居中 "+" 圆按钮(`@click="emit('add', i)"` 其中 i 为插入位置),末尾固定 "结束" 节点(只读)。竖线用 CSS(参考 Apply.vue 的 scss 变量 `@use '@/styles/variables.scss' as *`)。

- [ ] **Step 3:** `cd /home/karl/Working/TianXing/OA/oa-web && pnpm build` 期望通过(vue-tsc 严格)。

---

### Task 16: 新建节点属性编辑器 WizardNodeEditor

**Files:**
- Create: `/home/karl/Working/TianXing/OA/oa-web/src/components/flow/wizard/WizardNodeEditor.vue`
- Test: `cd /home/karl/Working/TianXing/OA/oa-web && pnpm build`

- [ ] **Step 1:** 建 `WizardNodeEditor.vue`,`el-drawer` 形态(`size="480px"`,append-to-body)。props `{ visible: boolean; node: WizardNode | null; formFields: FormField[] }`(`formFields` 由父组件解析当前绑定表单的 `schemaJson` 传入);emit `{ 'update:visible':[v:boolean]; save:[node:WizardNode] }`。内部 `reactive` 一份 `draft` 拷贝,`watch(() => props.node, ...)` 深拷贝同步(用 `JSON.parse(JSON.stringify(node))`,node 为 null 时不处理)。

- [ ] **Step 2:** 表单项(`el-form` label-width 100px):
  - 节点名称: `el-input` 绑 `draft.name`(必填)。
  - 审批人类型: `el-select` 绑 `draft.approverType`,5 选项(supervisor/deptLeader/topLeader/role/user 中文标签);切换类型时清空 `draft.approverValue`。
  - 条件渲染审批人取值: `approverType==='role'` → `el-select` 绑 `draft.approverValue`,options 来自 `orgApi.listRoles()`(label `roleName`,value `roleCode`);`approverType==='user'` → 一个只读 `el-input`(显示 `nameOf(draft.approverValue)`)+ "选择" 按钮打开内嵌 `UserPicker`(`:visible`/`@confirm` 设 `draft.approverValue`,单选);其余三类无取值控件。
  - 审批方式: `el-radio-group`(段选样式 `el-radio-button`)绑 `draft.mode`,三项 single/and(会签)/or(或签)。
  - 跳过条件: `el-checkbox` "设置跳过条件" 开关(关时 `draft.condition=undefined`);开时 3 控件一行:字段 `el-select`(options `props.formFields` label `f.label||f.key` value `f.key`)→ `draft.condition.field`;比较 `el-select`(gt/ge/lt/le/eq/ne 中文)→ `draft.condition.op`;值 `el-input` → `draft.condition.value`。
  - 办结抄送: 区块,支持多条 `WizardCc`。两个添加入口:"加角色"(`el-select` 选 role,push `{type:'role',value:roleCode}`)、"加人员"(UserPicker 多选,push 多条 `{type:'user',value:id}`);已加项以可删 `el-tag` 列表展示(role 显角色名、user 显 `nameOf`)。绑 `draft.cc`。
  - 只读字段: `el-select` multiple 绑 `draft.readonlyFields`,options `props.formFields`(label/value 同上)。

- [ ] **Step 3:** 底部 footer:取消(`emit('update:visible', false)`) / 确定(校验 name 非空、role/user 类型必须有 approverValue、若开条件则 field/op/value 齐全,否则 `ElMessage.error`;通过则 `emit('save', draft)` + 关闭)。`UserPicker` 注意 visible 用本组件内 `ref` 管理(避免与 drawer visible 冲突)。

- [ ] **Step 4:** `pnpm build` 期望通过。

---

### Task 17: 新建 FlowWizard.vue 主页面(基本信息 + 链 + 保存/发布/转高级)

**Files:**
- Create: `/home/karl/Working/TianXing/OA/oa-web/src/pages/flow/FlowWizard.vue`
- Test: `cd /home/karl/Working/TianXing/OA/oa-web && pnpm build`;端到端见 Task 19

- [ ] **Step 1:** 顶栏(参考 Designer.vue 结构):标题 "流程设计器(向导)" + 副标 "无需懂 BPMN,逐级配置审批流"。右侧按钮组:返回定义、保存草稿(`saving`)、发布(`publishing`,需先有 draftId)、转高级模式(仅 `canAdvanced` 显示)。

- [ ] **Step 2:** 基本信息卡(`el-form` inline):
  - processKey: `el-input` 绑 `model.processKey`,`:disabled="!!draftId"`(编辑态锁 key,同 Designer),placeholder "英文起头,如 my-flow"。
  - 名称: `el-input` 绑 `model.name`。
  - 绑定表单: `el-select` 绑 `model.formKey`,options 来自 `formSchemaApi.list()`(去重 `formKey`,label = formKey);`@change` 触发 `loadFormFields(formKey)`(调 `formSchemaApi.active(formKey,{silent:true})` 解析 `schemaJson` 存 `formFields: FormField[]`,失败置空)。
  - 分类: `el-select` 绑 `model.category`,选项 `[hr人事, fin财务, adm行政, biz业务, common通用]`(对齐 Apply.vue 分类码),默认 `biz`。

- [ ] **Step 3:** 主体:`WizardChain :nodes="model.nodes" :field-label-map="fieldLabelMap"` ,处理 `@add`/`@edit`/`@remove`。`fieldLabelMap` = `computed` 从 `formFields` 生成 `{key:label}`。`@add(i)`:`openEditor(null, i)` 新建空节点(默认 `{id: 'node_'+Date.now(), name:'审批节点', approverType:'supervisor', mode:'single'}`)记录插入位 `pendingInsertAt`;`@edit(i)`:`openEditor(model.nodes[i], i)`;`@remove(i)`:`model.nodes.splice(i,1)`。挂 `WizardNodeEditor`,`@save(node)`:若 `editIndex` 为新建则 `splice(pendingInsertAt,0,node)` 否则 `model.nodes[editIndex]=node`。

- [ ] **Step 4:** `validateAndGen()`:调 `validateModel(model)`(来自 useBpmnGenerator),非空错误数组则 `ElMessage.error(errs[0])` 返回 null;否则 `generateBpmn(model)`(try/catch,失败 toast)返回 xml。保存草稿:复用 Designer 逻辑——有 draftId 走 `draftApi.update(id,{name,category,bpmnXml:xml, wizardModel: JSON.stringify(model)})`,否则 `draftApi.create({processKey,name,category,bpmnXml:xml, wizardModel: JSON.stringify(model)})` 拿 id 后 `router.replace('/flow/designer/'+id)`。**`wizardModel` 字段依赖草稿持久化分片**;联调前若 `CreateDraft`/`UpdateDraft` 无该字段,先省略该键(用 `as any` 注释 TODO),切真实类型时补上。

- [ ] **Step 5:** 发布:`publish()` 同 Designer——需先保存草稿(无 draftId 提示先保存),`ElMessageBox.confirm` 后 `draftApi.publish(draftId)`,成功 toast。转高级:`goAdvanced()` 先确保已保存草稿(有 draftId),`ElMessageBox.confirm`("转高级模式后将无法用向导继续编辑此流程,确定?")后 `router.push('/flow/designer/'+draftId+'?mode=advanced')`。

- [ ] **Step 6:** `onMounted`:读 `route.params.id`,若有则 `draftApi.get(id)` 回填 meta + 解析 `d.wizardModel`(若有)还原 `model.nodes`/`model.formKey` 并 `loadFormFields`;若该草稿无 `wizardModel`(说明已转高级)则 `ElMessage.warning('该流程已转高级模式编辑,无法用向导')` + 跳 `?mode=advanced`。`canAdvanced = auth.hasPerm('flow.definition.write') || auth.hasPerm('*')`。

- [ ] **Step 7:** `pnpm build` 期望通过。

---

### Task 18: 路由/Designer 改造(designer 默认向导,?mode=advanced 走高级)

**Files:**
- Create: `/home/karl/Working/TianXing/OA/oa-web/src/pages/flow/DesignerEntry.vue`
- Modify: `/home/karl/Working/TianXing/OA/oa-web/src/router/index.ts`(行 38-39)
- Test: `cd /home/karl/Working/TianXing/OA/oa-web && pnpm build`

- [ ] **Step 1:** 建 `DesignerEntry.vue` 作分发壳:`<script setup>` 读 `useRoute()`,`computed isAdvanced = route.query.mode === 'advanced'`;模板 `<FlowWizard v-if="!isAdvanced" /> <Designer v-else />`(两者均 `import`)。`:key` 绑 `route.fullPath` 确保切 mode 时重建。这样保留 Designer.vue 现状不动(高级模式直接复用),且 `:id`/`?key`/`?mode` 全透传(子组件各自从 route 读)。

- [ ] **Step 2:** 改 `router/index.ts` 行 38-39,把两条 designer 路由的 `component` 由 `() => import('@/pages/flow/Designer.vue')` 改为 `() => import('@/pages/flow/DesignerEntry.vue')`,title/icon/hideInMenu 不变。

- [ ] **Step 3:** 核对 Definitions.vue 跳转(行 374/377)无需改:`router.push({path:'/flow/designer', query:{key}})`(从已部署定义编辑——这类无 wizardModel,DesignerEntry 默认进向导但 onMounted 检测无 wizardModel 会提示并跳 advanced;或更稳妥:在 DesignerEntry 中若有 `route.query.key` 也直接走高级)。在 DesignerEntry 的 `isAdvanced` 加 `|| !!route.query.key` 即:从已部署定义来的一律高级模式。

- [ ] **Step 4:** `pnpm build` 期望通过。

---

### Task 19: Apply.vue 发起时注入 `oa:cc` 抄送(闭合方案B,控制者自审补)

> **为何需要(控制者自审发现):** 方案B 让后端 `start_instance` 能接收 `ccUserIds`/`ccRoleCodes` 并写 `flow_cc`,生成器把节点"办结抄送"写进 BPMN 的 `<oa:cc>`,但**没有任何环节在"员工发起实例"时把定义里的 `oa:cc` 取出来传给后端**——spec#1 起 `ccUserIds` 在 UI 侧也一直没接(只有手动 curl 验过)。本任务在流程目录发起页 `Apply.vue` 闭合:发起时读定义 BPMN 的 `oa:cc`,role→`ccRoleCodes`、user→`ccUserIds`,随 `startInstance` 传给后端。

**Files:**
- Modify: `/home/karl/Working/TianXing/OA/oa-web/src/api/flow.ts`(`StartInstanceRequest` 增 `ccRoleCodes?: string[]`;`ccUserIds?` spec#1 已有)
- Modify: `/home/karl/Working/TianXing/OA/oa-web/src/pages/flow/Apply.vue`(`onStart`)
- Test: `cd /home/karl/Working/TianXing/OA/oa-web && pnpm build`

- [ ] **Step 1:** `flow.ts` 的 `StartInstanceRequest` 接口补 `ccRoleCodes?: string[]`(若 `ccUserIds?: number[]` 尚无也补)。这两字段后端 `start_instance` 取出后 `remove`、不转发 Java(见 Task 4)。

- [ ] **Step 2:** `Apply.vue` 读懂现有 `onStart`(它已知 `processKey`,且通常已 `getDefinition(processKey)` 取 bpmnXml 或可新增一次)。在调 `flowApi.startInstance(...)` 前,从该流程定义的 bpmnXml 解析 `oa:cc` 标记(纯正则即可,无需引 moddle):
```ts
// 从定义 BPMN 提取节点级"办结抄送"(P1 方案B:发起时一次性合并抄送)。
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

- [ ] **Step 3:** 在 `onStart` 里:取到该流程的 bpmnXml(`const def = await flowApi.getDefinition(processKey)` → `def.bpmnXml`;若本页已有定义对象复用之),`const { ccUserIds, ccRoleCodes } = extractCc(def.bpmnXml || '')`,把非空者并入 `startInstance` 请求体:
```ts
await flowApi.startInstance({
  processKey,
  formData,
  ...(ccUserIds.length ? { ccUserIds } : {}),
  ...(ccRoleCodes.length ? { ccRoleCodes } : {}),
})
```
(formData/其余参数按 Apply.vue 现状保留不动。)

- [ ] **Step 4:** `pnpm build` 期望通过。运行期验证并入 Task 20 端到端(发起带 `oa:cc` 的流程后,被抄送人在「抄送给我」可见)。

- [ ] **Step 5:** 提交:
```bash
cd /home/karl/Working/TianXing/OA && git add oa-web/src/api/flow.ts oa-web/src/pages/flow/Apply.vue && git commit -m "feat(flow): 发起时从定义oa:cc注入ccUserIds/ccRoleCodes,闭合向导办结抄送(spec#2 P1方案B)"
```

---

### Task 20: 端到端联调验证 + 提交

**Files:**
- Test: `oa-dev.sh restart` + `smoke` + 浏览器手测;`git commit`

- [ ] **Step 1:** 确认依赖分片已合并(`flowWizard.ts`、`useBpmnGenerator.ts` 的 `validateModel`/`generateBpmn`、`flow.ts` 的 `wizardModel` 字段)。把 Task 17 Step 4 中的临时 stub/`as any` 切为真实导入,`pnpm build` 全绿。

- [ ] **Step 2:** 起服务(须 `dangerouslyDisableSandbox`):
```bash
cd /home/karl/Working/TianXing/OA && ./scripts/oa-dev.sh restart
```
期望三服务健康。

- [ ] **Step 3:** 浏览器手测(admin/Admin@123456):进 `/flow/designer` → 应见向导(非画布)→ 填 processKey/名称/绑表单/分类 → "+" 加节点 → 编辑器配审批人(role 选下拉、user 选 UserPicker)、审批方式、跳过条件(字段下拉来自所绑表单)、抄送、只读字段 → 保存草稿(URL 变 `/flow/designer/{id}`)→ 发布 → 到 `/flow/apply` 流程目录发起该流程 → 验证分流/会签或签语义/抄送落 `flow/cc`。管理员点 "转高级" 应跳 `?mode=advanced` 渲染原 BpmnModeler。

- [ ] **Step 4:** `./scripts/oa-dev.sh smoke` 期望不回归(基线 359/0,见 security-hardening-progress 记录)。

- [ ] **Step 5:** 精确提交(仅本分片文件):
```bash
cd /home/karl/Working/TianXing/OA && git add \
  oa-web/src/pages/flow/FlowWizard.vue \
  oa-web/src/pages/flow/DesignerEntry.vue \
  oa-web/src/components/flow/wizard/WizardChain.vue \
  oa-web/src/components/flow/wizard/WizardNodeCard.vue \
  oa-web/src/components/flow/wizard/WizardNodeEditor.vue \
  oa-web/src/router/index.ts
git commit -m "feat(flow): 向导式流程构建器 UI(竖向链+节点编辑器+双模式入口) (spec#2)"
```
期望提交成功(Conventional Commits)。

---

相关文件路径(全绝对):
- 设计文档: `/home/karl/Working/TianXing/OA/docs/superpowers/specs/2026-06-03-flow-designer-dual-mode-design.md`
- 复用件: `/home/karl/Working/TianXing/OA/oa-web/src/components/flow/UserPicker.vue`、`/home/karl/Working/TianXing/OA/oa-web/src/composables/useUserNames.ts`、`/home/karl/Working/TianXing/OA/oa-web/src/api/org.ts`(`orgApi.listRoles`)、`/home/karl/Working/TianXing/OA/oa-web/src/api/flow.ts`(`formSchemaApi.list/active`、`draftApi`、`flowApi.deploy`)、`/home/karl/Working/TianXing/OA/oa-web/src/components/DynamicForm.vue`(`FormField`/`FormSchemaObj` 类型)
- 高级模式复用(不改): `/home/karl/Working/TianXing/OA/oa-web/src/pages/flow/Designer.vue`、`/home/karl/Working/TianXing/OA/oa-web/src/components/BpmnModeler.vue`

跨分片依赖说明(给汇总重排用):本分片的 Task 17/19 依赖【生成器分片】(`flowWizard.ts`、`useBpmnGenerator.ts`)与【草稿持久化分片】(`flow.ts` 的 `wizardModel` 字段);Task 15/16/18 可独立先行(用本地 stub 类型),建议汇总时把生成器/类型分片排在本分片 Task 17 之前。

---

## 执行建议

- **阶段A(后端)先行落地并重启服务**:Task 1 新建迁移后**必须 `touch oa-infra/src/db.rs`**(内嵌 `migrate!` 重编,否则运行期 `no such column: wizard_model`),`cargo build -p oa-infra` 后 `./scripts/oa-dev.sh restart`(须 `dangerouslyDisableSandbox`)让迁移自动 migrate;Task 4 落 `ccRoleCodes` 展开 SQL **必须先 grep `resolve.rs` 确认角色-用户表真实表名/列名**(给的 `sys_user_role`/`sys_role`/`code` 为占位)再落,否则运行期 `no such table/column`。阶段A 完成后 `flow_cc` 写路径、`wizardModel` 存返、候选人 `*List` 方法均就绪。
- **阶段B/C 提供前端类型与生成器**:阶段B 产出 `types/flowWizard.ts`(唯一权威类型定义)+ `composables/useBpmnGenerator.ts`(`validateModel`/`generateBpmn`/`generateBpmnSync`);阶段C 给 `flow.ts` 的 `wizardModel` 字段 + `org.ts` 的 `roleOptions()`。二者可在阶段A 之后并行。
- **阶段D 依赖 B/C**:向导 UI 的 Task 17(FlowWizard 主页)与 Task 19(端到端联调)消费阶段B 的生成器/类型与阶段C 的 `wizardModel` 字段及角色下拉;Task 15/16/18(子组件/编辑器/路由壳)可用本地 stub 类型先行,联调时切真实 import。
- **每阶段末验证**:前端三阶段(B/C/D)各阶段末跑 `cd /home/karl/Working/TianXing/OA/oa-web && pnpm build`(vue-tsc 严格);全部合并后做关键端到端检查——**用向导建一个"金额>5000 走总经理(或签)+ 抄送财务"的流程 → 发布 → 流程目录发起**,验证:① 金额>5000 进总经理节点(`gw` 命中 `${amount > 5000}`)、否则跳过(分流正确);② 或签语义(`nrOfCompletedInstances >= 1`)一人审批即过、会签需全部;③ 抄送经方案B 落 `flow_cc`(财务可见)。最后 `./scripts/oa-dev.sh smoke`(`dangerouslyDisableSandbox`)确认不回归(基线 359/0)+ 截图。
