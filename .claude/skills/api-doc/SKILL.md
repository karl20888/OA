---
name: api-doc
description: 当 axum 或 Flowable 路由变动后,从代码反推并更新 docs/openapi.yaml,做到"代码即文档"。用于为某个端点或某个 crate 生成/更新 OpenAPI 文档:读取目标 handler,提取 path/method/参数/请求体/响应/鉴权,按既有结构与风格补写或更新 paths/components。关键词:openapi、openapi.yaml、API 文档、接口文档、活文档、axum 路由、Flowable、flow-proxy、端点文档、paths、bearerAuth、ApiResponse。
allowed-tools: Read, Edit, Write, Grep, Glob
---

# api-doc:为天行 OA 端点生成/更新 OpenAPI 文档

把 `$ARGUMENTS` 指定的"端点路径或 crate 名"作为目标。它可能是:

- 一个端点:如 `/api/v1/org/companies`、`POST /api/v1/flow/tasks/:id/transfer`
- 一个 crate:如 `oa-org`、`oa-flow-proxy`、`oa-web`(则把该 crate `router()` 注册的所有路由逐条文档化)
- 空值:若未给出,先 Grep 出近期变动/未文档化的路由,列出候选并选最相关的一组处理

本技能维护的是**手写活文档**,不是自动生成器(生产计划 W11 后改用 utoipa)。唯一目标文件:

- `/home/karl/Working/TianXing/OA/docs/openapi.yaml`

## 工作前必读:本项目的真实约定

### 路由注册模式(axum 0.7)

- 总装在 `/home/karl/Working/TianXing/OA/oa-server/crates/oa-web/src/lib.rs` 的 `build_app()`:`Router::new().nest("/api/v1", api_v1)`,外层挂 `CorsLayer` + `TraceLayer`。`api_v1` 再 `.nest("/auth", ...)`/`.nest("/system", ...)`/`.nest("/flow", ...)`/`.nest("/biz", ...)`/`.nest("/admin", ...)`/`.merge(audited)` 组合各子树。其中:
  - `/users`、`/org` 经 `.merge(audited)` 引入(分别来自 `oa-system`、`oa-org` crate,套了审计中间件)。
  - `/auth` 来自 `oa-auth` crate、`/flow` 来自 `oa-flow-proxy` crate(再合并本地 `delegates`/`drafts`/`forms`)。
  - `/biz`(`biz_leave`)、`/admin`(`admin_stats`)、`/healthz`/`/livez`/`/readyz` 是 `oa-web` 自身的内部模块路由,**没有同名独立 crate**,别去找 `oa-biz`/`oa-admin`。
  - `/internal/*` 是给 Java 流程服务回调的内部端点,**不进 openapi.yaml**。
- 各 crate 暴露 `pub fn router(...) -> Router` 或 `xxx_router(...)`,内部统一:
  ```rust
  Router::new()
      .route("/companies",     get(list_companies).post(create_company))
      .route("/companies/:id", axum::routing::put(update_company).delete(delete_company))
      .with_state(svc)
  ```
- **路径前缀**:文档里端点要拼全 nest 前缀,统一写成 `/api/v1/<子树>/<子路径>`。
- **路径参数**:代码里是 `:id` 风格,**写进 openapi 时必须转成 `{id}`**(全文档统一 `{id}`/`{key}`)。
- 同一路径多方法用链式 `get(..).post(..)` 或全限定 `axum::routing::put(..)`,逐 method 都要在文档里出现。

### handler 提取器 → OpenAPI 字段的对应关系

handler 统一返回 `AppResult<ApiResponse<T>>`,提取器顺序惯例:`State` → `AuthUser` → `Path/Query/Json`。逐个提取器映射:

| handler 里出现 | 含义 | 写进 openapi |
| --- | --- | --- |
| `u: AuthUser` 或 `_u: AuthUser` | **需登录**(注入即强制鉴权) | 走全局 `security`,不要写 `security: []` |
| 无 `AuthUser` 且属健康/登录/SSE | 公开端点 | 显式写 `security: []` |
| `Path(...)` / `:id` `:key` | 路径参数 | `parameters: [ { in: path, name: id, required: true, schema: { type: ... } } ]` |
| `Query(q): Query<XxxQuery>` | 查询参数(DTO 带 `#[serde(rename_all="camelCase")]`) | 逐字段 `{ in: query, name: <camelCase>, schema: {...} }` |
| `Json(req): Json<XxxReq>` | 请求体 | `requestBody.required: true` + `content.application/json.schema`,`required: [...]` 取自 validator 的非空字段 |
| 返回 `ApiResponse<T>` / `ApiResponse::ok(json!({"ok":true}))` | 成功响应 | `responses: { '200': { description: ok } }`(本项目几乎只写 description) |

打开目标 handler 文件读真实签名,**字段名要照抄 DTO 的 serde 名**。范式见 `/home/karl/Working/TianXing/OA/oa-server/crates/oa-org/src/handler.rs`,鉴权提取器定义见 `/home/karl/Working/TianXing/OA/oa-server/crates/oa-auth/src/middleware.rs`。

### flow-proxy(反向网关)端点

`/home/karl/Working/TianXing/OA/oa-server/crates/oa-flow-proxy/src/lib.rs` 把 `/api/v1/flow/*` 代理到 Java 的 `/api/internal/v1/flow-engine/*`。文档化要点:

- 写**对外的 `/api/v1/flow/*`** 路径,不写内部 `/internal/*`(openapi 顶部注释明确不涵盖 `/internal/*`)。
- `Authorization` 头由 `forward_auth()` 原样透传 Java(共享 JWT secret),所以这些端点照样走全局 `security`。
- `start_instance` 会注入 `applicantId`/`applicantUsername`,文档无需把它们列进 requestBody(由后端补)。
- 注意别名:`/tasks/{id}/approve` 与 `/tasks/{id}/complete` 映射到同一 `complete_task` handler——两条都该出现在文档。
- Java 侧控制器(`oa-flow-service/.../api/*Controller.java`)统一 `@RequestMapping("/internal/v1/flow-engine")`,属内部端点,**不进 openapi.yaml**,仅作为反查请求体/参数形状的依据。

### 统一响应/错误体(写 description 时的口径)

- 成功体 `ApiResponse<T>`:`{ code: 0, message: "ok", data: <T|null>, timestamp: <i64毫秒> }`(`oa-common/src/response.rs`)。
- 错误体同形状,`data` 恒 null,业务码:`BadRequest=1001`、`Unauthorized=2001`、`Forbidden=3001`、`NotFound=4040`、`Business=4001`、`External=6001`、`Db=5001`、`Internal=5000`(`oa-common/src/error.rs`)。
- **HTTP 状态语义**:`Unauthorized→401`、`Forbidden→403`;`NotFound/BadRequest/Business/External` 一律 **HTTP 200 + 业务 code**(前端按 code 分发)。所以文档里**普通业务失败不要写成 4xx**,只在确实返回 401/403/503 时才写对应状态码(参照现有 `/auth/login` 写 `'401'`、`/readyz` 写 `'503'`)。
- 分页:请求 `PageQuery { pageNo(默认1), pageSize(默认20), sort?, keyword? }`(camelCase,上限 200);响应 `PageResult<T> { pageNo, pageSize, total, records }`(`oa-common/src/page.rs`)。新写分页参数**一律用 `pageNo`/`pageSize`**(文档历史遗留写了 `page`,属已知偏差,新增/更新时按代码 `pageNo` 对齐)。

## openapi.yaml 必须保持的骨架与风格

文件顶部 3 行注释保留。块顺序固定:`openapi: 3.0.3` → `info`(title 中文 / `version: "0.5.0"` 带引号 / `description` 用 `|` 块 / `contact`) → `servers`(本地 dev + 生产两条) → `components.securitySchemes.bearerAuth`(`type: http`/`scheme: bearer`/`bearerFormat: JWT`) → `components.schemas.ApiResponse`(`code/message/data/timestamp`) → 全局 `security: [ { bearerAuth: [] } ]` → `paths:`。

`paths:` 内按注释分区,新端点放进对应分区(不存在就新开一行中文注释分隔):

```yaml
  # ── 健康 / 鉴权 ──
  # ── 用户 / 组织 ──
  # ── 流程 ──
  # ── 业务回写查询 ──
  # ── 数据报表 + 大屏 ──
```

写法风格(照抄现有行,务必一致):

- **YAML 流式(inline)压缩单行**优先,如:`get: { summary: 角色列表, responses: { '200': { description: ok } } }`。
- 参数也用流式:`parameters: [ { in: path, name: key, required: true, schema: { type: string } } ]`。
- 公开端点显式 `security: []`(对照 `/healthz` `/livez` `/readyz` `/auth/login` `/admin/stats/stream`);需登录端点不写 security(吃全局)。
- 响应几乎只写 `description`(如 `{ description: ok }`),极少 `$ref` schema;`ApiResponse` 已定义但 paths 里不挂载,**保持不挂载**,别画蛇添足去 `$ref`。
- 枚举:`{ type: string, enum: [ mine, all ] }`。summary 用中文,简洁一句。
- 缩进/对齐风格沿用同分区相邻条目。

SSE 特例(参照现有 `/api/v1/admin/stats/stream`):写 `security: []` + query `token` 必填 + `'200': { description: SSE 流（text/event-stream） }` + `'401'`。

## 执行步骤

1. **定位目标**。把 `$ARGUMENTS` 解析为端点或 crate。用 Grep 在 `oa-server/crates/<crate>/src/` 里搜 `.route(` 找到路由表与对应 handler 函数名;crate 入口看其 `router()`/`xxx_router()`。
   - 例:`Grep "\.route\(" oa-server/crates/oa-org/src/handler.rs`;`Grep "fn create_company" oa-server/crates/oa-org/src`。
2. **读 handler 代码**。Read 命中的 handler 函数,逐个提取器按上表归类;Read 对应的 `XxxReq`/`XxxQuery` DTO 拿到真实 serde 字段名与 validator 必填项;flow-proxy 端点再回查 Java 控制器确认 requestBody 形状。
3. **拼全路径与方法**。把 crate 内相对路径加上 nest 前缀拼成 `/api/v1/...`,`:id`→`{id}`,逐 method(get/post/put/delete)整理出 path/method/参数/请求体/响应/鉴权清单。
4. **对齐既有结构**。Read `docs/openapi.yaml`,判断目标 path 是否已存在:
   - 已存在 → 用 Edit 在原条目上补全/修正(补缺失 method、补参数、把 `page`→`pageNo`、补 `security: []` 等),保持周围流式风格。
   - 不存在 → 用 Edit 把新条目插入对应分区(健康鉴权/用户组织/流程/业务回写/报表大屏)末尾,缩进与相邻条目一致。
5. **风格自检(落盘前逐项核对)**:
   - 路径前缀 `/api/v1/*`、参数用 `{}` 大括号占位、流式单行优先。
   - 需登录端点不写 security;公开端点写 `security: []`。
   - 业务失败用 200(不写 4xx),仅 401/403/503 写对应状态码。
   - 分页参数用 `pageNo`/`pageSize`(camelCase);Query 字段名照抄 DTO serde 名。
   - 不新增 `$ref` 挂载、不改顶部注释、不动 `info/servers/components` 骨架(除非端点确需新 securityScheme,本项目通常不需要)。
6. **报告**。简述新增/修改了哪些 path 与 method、对齐了哪些已知偏差(如 `page`→`pageNo`、补缺失的 `/flow/tasks/{id}/complete` 等),并提示 Java 侧内部端点未纳入(符合文档口径)。

## 已知文档↔代码偏差(同步时主动对齐)

更新到相关端点时顺手修正:

- 分页参数文档写 `page`/`pageSize`,代码 `PageQuery` 是 `pageNo`/`pageSize` → 以代码为准。(现存于 `/api/v1/users` 等条目,命中时改 `page`→`pageNo`。)
- 代码中存在但文档缺失的端点(命中时补上):`/flow/definitions/deploy`、`/flow/tasks/{id}/complete`、`/flow/tasks/{id}/claim`、`/system/*`、各 `{id}/enable|disable|reset-password`、org 下 positions/companies/depts/roles 的写操作(post/put/delete)。

## 鉴权口径核对项(防回归)

下面是写/审 security 字段时的正确预期(目前文档已对齐,顺手核对、别写错):

- `/api/v1/auth/me`:handler 签名是 `me(user: AuthUser)`,**需登录**,因此**不写 `security: []`**,吃全局 Bearer 即可(现有文档已正确,改它时勿误加 `security: []`)。
- 真正公开、需显式写 `security: []` 的只有:`/healthz`、`/livez`、`/readyz`、`/auth/login`、`/admin/stats/stream`(SSE 用 query `token` 鉴权)。
