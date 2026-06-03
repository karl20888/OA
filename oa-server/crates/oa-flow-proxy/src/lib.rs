//! oa-flow-proxy: Java 流程子服务（Flowable）的反向网关 + 客户端封装
//!
//! 设计：
//! - `FlowClient`：底层 reqwest 客户端，包装 Java 端 `/api/internal/v1/flow-engine/*`。
//! - `router(client)`：暴露 `/api/v1/flow/*` 给前端，做鉴权 + Authorization 透传。
//! - JWT：与 Java 共用 secret，因此把 Authorization 头原样转发 Java 即可识别 userId。
pub mod draft;

use axum::{
    extract::{Path, State},
    http::HeaderMap,
    routing::{get, post},
    Json, Router,
};
use oa_auth::AuthUser;
use oa_common::{ApiResponse, AppError, AppResult};
use reqwest::header::AUTHORIZATION;
use serde::Deserialize;
use serde_json::{json, Value};

pub use draft::{draft_router, DraftState};

#[derive(Clone)]
pub struct FlowClient {
    base_url: String,
    /// 服务间共享密钥（== flow.service_token）；随每个对 Java 的请求带 X-Internal-Token。
    service_token: String,
    http: reqwest::Client,
}

impl FlowClient {
    pub fn new(base_url: impl Into<String>, service_token: impl Into<String>) -> Self {
        Self {
            base_url: base_url.into(),
            service_token: service_token.into(),
            http: reqwest::Client::builder()
                .timeout(std::time::Duration::from_secs(15))
                // 独立建连超时：Java 不可达时 3s 内快速失败，而非拖到 15s 总超时才返回
                .connect_timeout(std::time::Duration::from_secs(3))
                .build()
                .expect("build reqwest client"),
        }
    }

    /// 探活 Java 服务
    pub async fn ping(&self) -> AppResult<Value> {
        self.get_json("/api/internal/v1/flow-engine/healthz", None)
            .await
    }

    fn url(&self, path: &str) -> String {
        format!("{}{}", self.base_url, path)
    }

    async fn get_json(&self, path: &str, auth: Option<&str>) -> AppResult<Value> {
        let mut req = self.http.get(self.url(path));
        if let Some(t) = auth {
            req = req.header(AUTHORIZATION, t);
        }
        // 服务间内部令牌：与透传的 Authorization 并存，Java 侧二选一即放行（①-4）
        if !self.service_token.is_empty() {
            req = req.header("X-Internal-Token", &self.service_token);
        }
        Self::send_and_parse(req).await
    }

    /// 给草稿发布用：直接调 Java /deployments，返回 Java 原始 JSON
    pub async fn post_deploy_bpmn(
        &self,
        name: &str,
        category: &str,
        bpmn_xml: &str,
        auth: Option<&str>,
    ) -> AppResult<Value> {
        self.post_json(
            "/api/internal/v1/flow-engine/deployments",
            json!({ "name": name, "category": category, "bpmnXml": bpmn_xml }),
            auth,
        )
        .await
    }

    pub async fn post_json(&self, path: &str, body: Value, auth: Option<&str>) -> AppResult<Value> {
        let mut req = self.http.post(self.url(path)).json(&body);
        if let Some(t) = auth {
            req = req.header(AUTHORIZATION, t);
        }
        // 服务间内部令牌：与透传的 Authorization 并存，Java 侧二选一即放行（①-4）
        if !self.service_token.is_empty() {
            req = req.header("X-Internal-Token", &self.service_token);
        }
        Self::send_and_parse(req).await
    }

    async fn send_and_parse(req: reqwest::RequestBuilder) -> AppResult<Value> {
        let resp = req
            .send()
            .await
            .map_err(|e| AppError::External(format!("调 Java 流程服务失败: {e}")))?;
        let status = resp.status();
        let text = resp
            .text()
            .await
            .map_err(|e| AppError::External(format!("读 Java 响应失败: {e}")))?;
        if !status.is_success() {
            return Err(AppError::External(format!(
                "Java 状态码 {status}: {}",
                text.chars().take(200).collect::<String>()
            )));
        }
        if text.is_empty() {
            return Ok(Value::Null);
        }
        serde_json::from_str(&text)
            .map_err(|e| AppError::External(format!("Java 返回非 JSON: {e}; body={text}")))
    }
}

// ───── 路由 ─────

pub fn router(client: FlowClient) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/definitions", get(list_definitions))
        .route("/definitions/:key", get(get_definition))
        .route("/definitions/deploy", post(deploy_definition))
        .route("/instances", post(start_instance))
        .route("/instances/search", post(search_instances))
        .route("/instances/:id", get(get_instance))
        .route("/instances/:id/history", get(instance_history))
        .route("/instances/:id/withdraw", post(withdraw_instance))
        .route("/instances/:id/terminate", post(terminate_instance))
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
        .with_state(client)
}

fn forward_auth(headers: &HeaderMap) -> Option<String> {
    headers
        .get(AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .map(|s| s.to_string())
}

// ───── handlers ─────

async fn health(State(client): State<FlowClient>) -> AppResult<ApiResponse<Value>> {
    Ok(ApiResponse::ok(client.ping().await?))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct DefinitionListQuery {
    category: Option<String>,
    keyword: Option<String>,
}

async fn list_definitions(
    State(client): State<FlowClient>,
    headers: HeaderMap,
    _user: AuthUser,
    axum::extract::Query(q): axum::extract::Query<DefinitionListQuery>,
) -> AppResult<ApiResponse<Value>> {
    let mut path = String::from("/api/internal/v1/flow-engine/definitions");
    let mut sep = '?';
    if let Some(c) = q.category.filter(|s| !s.is_empty()) {
        path.push(sep);
        path.push_str("category=");
        path.push_str(&urlencode(&c));
        sep = '&';
    }
    if let Some(k) = q.keyword.filter(|s| !s.is_empty()) {
        path.push(sep);
        path.push_str("keyword=");
        path.push_str(&urlencode(&k));
    }
    let body = client
        .get_json(&path, forward_auth(&headers).as_deref())
        .await?;
    Ok(ApiResponse::ok(body))
}

async fn get_definition(
    State(client): State<FlowClient>,
    headers: HeaderMap,
    _user: AuthUser,
    Path(key): Path<String>,
) -> AppResult<ApiResponse<Value>> {
    let body = client
        .get_json(
            &format!(
                "/api/internal/v1/flow-engine/definitions/{}",
                urlencode(&key)
            ),
            forward_auth(&headers).as_deref(),
        )
        .await?;
    Ok(ApiResponse::ok(body))
}

async fn deploy_definition(
    State(client): State<FlowClient>,
    headers: HeaderMap,
    _user: AuthUser,
    Json(body): Json<Value>,
) -> AppResult<ApiResponse<Value>> {
    let out = client
        .post_json(
            "/api/internal/v1/flow-engine/deployments",
            body,
            forward_auth(&headers).as_deref(),
        )
        .await?;
    Ok(ApiResponse::ok(out))
}

async fn start_instance(
    State(client): State<FlowClient>,
    headers: HeaderMap,
    user: AuthUser,
    Json(mut body): Json<Value>,
) -> AppResult<ApiResponse<Value>> {
    // 注入申请人信息 + 自动生成 businessKey（前端不再传这些）
    if !body.is_object() {
        body = json!({});
    }
    if let Some(obj) = body.as_object_mut() {
        // 申请人身份只能由 AuthUser(已鉴权的登录态)决定,**无条件覆盖**前端传入,
        // 否则任意登录用户可在 body 里塞 applicantId 冒充他人发起流程(越权伪造)。
        obj.insert("applicantId".into(), json!(user.user_id));
        obj.insert("applicantUsername".into(), json!(user.username.clone()));
        // businessKey 是「流程实例 ↔ 业务数据」的关联标识，应由后端按规则生成、用户无感，
        // 而非暴露给前端手填。规则：{processKey}:{username}:{毫秒}，可读且足够唯一。
        // 用 match 而非 map_or:既满足 clippy(避免 unnecessary_map_or),又兼容标称的 rustc 1.78
        // (is_none_or 需 1.82+,直接用会在旧工具链编译失败)。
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
    let out = client
        .post_json(
            "/api/internal/v1/flow-engine/instances",
            body,
            forward_auth(&headers).as_deref(),
        )
        .await?;
    Ok(ApiResponse::ok(out))
}

async fn search_instances(
    State(client): State<FlowClient>,
    headers: HeaderMap,
    _user: AuthUser,
    Json(body): Json<Value>,
) -> AppResult<ApiResponse<Value>> {
    let out = client
        .post_json(
            "/api/internal/v1/flow-engine/instances/search",
            body,
            forward_auth(&headers).as_deref(),
        )
        .await?;
    Ok(ApiResponse::ok(out))
}

async fn get_instance(
    State(client): State<FlowClient>,
    headers: HeaderMap,
    _user: AuthUser,
    Path(id): Path<String>,
) -> AppResult<ApiResponse<Value>> {
    let out = client
        .get_json(
            &format!("/api/internal/v1/flow-engine/instances/{}", urlencode(&id)),
            forward_auth(&headers).as_deref(),
        )
        .await?;
    Ok(ApiResponse::ok(out))
}

async fn instance_history(
    State(client): State<FlowClient>,
    headers: HeaderMap,
    _user: AuthUser,
    Path(id): Path<String>,
) -> AppResult<ApiResponse<Value>> {
    let out = client
        .get_json(
            &format!(
                "/api/internal/v1/flow-engine/instances/{}/history",
                urlencode(&id)
            ),
            forward_auth(&headers).as_deref(),
        )
        .await?;
    Ok(ApiResponse::ok(out))
}

async fn withdraw_instance(
    State(client): State<FlowClient>,
    headers: HeaderMap,
    _user: AuthUser,
    Path(id): Path<String>,
    Json(body): Json<Value>,
) -> AppResult<ApiResponse<Value>> {
    let out = client
        .post_json(
            &format!(
                "/api/internal/v1/flow-engine/instances/{}/withdraw",
                urlencode(&id)
            ),
            body,
            forward_auth(&headers).as_deref(),
        )
        .await?;
    Ok(ApiResponse::ok(out))
}

async fn terminate_instance(
    State(client): State<FlowClient>,
    headers: HeaderMap,
    _user: AuthUser,
    Path(id): Path<String>,
    Json(body): Json<Value>,
) -> AppResult<ApiResponse<Value>> {
    let out = client
        .post_json(
            &format!(
                "/api/internal/v1/flow-engine/instances/{}/terminate",
                urlencode(&id)
            ),
            body,
            forward_auth(&headers).as_deref(),
        )
        .await?;
    Ok(ApiResponse::ok(out))
}

async fn search_tasks(
    State(client): State<FlowClient>,
    headers: HeaderMap,
    _user: AuthUser,
    Json(body): Json<Value>,
) -> AppResult<ApiResponse<Value>> {
    let out = client
        .post_json(
            "/api/internal/v1/flow-engine/tasks/search",
            body,
            forward_auth(&headers).as_deref(),
        )
        .await?;
    Ok(ApiResponse::ok(out))
}

/// 便捷端点：直接查"我的待办"（自动注入 candidateUser = me）
async fn search_todo_tasks(
    State(client): State<FlowClient>,
    headers: HeaderMap,
    user: AuthUser,
    Json(mut body): Json<Value>,
) -> AppResult<ApiResponse<Value>> {
    if !body.is_object() {
        body = json!({});
    }
    if let Some(obj) = body.as_object_mut() {
        let me = user.user_id.to_string();
        obj.entry("assignee".to_string()).or_insert(json!(me));
        obj.entry("candidateUser".to_string()).or_insert(json!(me));
        obj.entry("includeFinished".to_string())
            .or_insert(json!(false));
    }
    let out = client
        .post_json(
            "/api/internal/v1/flow-engine/tasks/search",
            body,
            forward_auth(&headers).as_deref(),
        )
        .await?;
    Ok(ApiResponse::ok(out))
}

async fn complete_task(
    State(client): State<FlowClient>,
    headers: HeaderMap,
    _user: AuthUser,
    Path(id): Path<String>,
    Json(body): Json<Value>,
) -> AppResult<ApiResponse<Value>> {
    let out = client
        .post_json(
            &format!(
                "/api/internal/v1/flow-engine/tasks/{}/complete",
                urlencode(&id)
            ),
            body,
            forward_auth(&headers).as_deref(),
        )
        .await?;
    Ok(ApiResponse::ok(out))
}

async fn reject_task(
    State(client): State<FlowClient>,
    headers: HeaderMap,
    _user: AuthUser,
    Path(id): Path<String>,
    Json(body): Json<Value>,
) -> AppResult<ApiResponse<Value>> {
    let out = client
        .post_json(
            &format!(
                "/api/internal/v1/flow-engine/tasks/{}/reject",
                urlencode(&id)
            ),
            body,
            forward_auth(&headers).as_deref(),
        )
        .await?;
    Ok(ApiResponse::ok(out))
}

async fn transfer_task(
    State(client): State<FlowClient>,
    headers: HeaderMap,
    _user: AuthUser,
    Path(id): Path<String>,
    Json(body): Json<Value>,
) -> AppResult<ApiResponse<Value>> {
    let out = client
        .post_json(
            &format!(
                "/api/internal/v1/flow-engine/tasks/{}/transfer",
                urlencode(&id)
            ),
            body,
            forward_auth(&headers).as_deref(),
        )
        .await?;
    Ok(ApiResponse::ok(out))
}

async fn claim_task(
    State(client): State<FlowClient>,
    headers: HeaderMap,
    _user: AuthUser,
    Path(id): Path<String>,
    Json(body): Json<Value>,
) -> AppResult<ApiResponse<Value>> {
    let out = client
        .post_json(
            &format!(
                "/api/internal/v1/flow-engine/tasks/{}/claim",
                urlencode(&id)
            ),
            body,
            forward_auth(&headers).as_deref(),
        )
        .await?;
    Ok(ApiResponse::ok(out))
}

async fn countersign_task(
    State(client): State<FlowClient>,
    headers: HeaderMap,
    _user: AuthUser,
    Path(id): Path<String>,
    Json(body): Json<Value>,
) -> AppResult<ApiResponse<Value>> {
    let out = client
        .post_json(
            &format!(
                "/api/internal/v1/flow-engine/tasks/{}/countersign",
                urlencode(&id)
            ),
            body,
            forward_auth(&headers).as_deref(),
        )
        .await?;
    Ok(ApiResponse::ok(out))
}

async fn return_task(
    State(client): State<FlowClient>,
    headers: HeaderMap,
    _user: AuthUser,
    Path(id): Path<String>,
    Json(body): Json<Value>,
) -> AppResult<ApiResponse<Value>> {
    let out = client
        .post_json(
            &format!(
                "/api/internal/v1/flow-engine/tasks/{}/return",
                urlencode(&id)
            ),
            body,
            forward_auth(&headers).as_deref(),
        )
        .await?;
    Ok(ApiResponse::ok(out))
}

/// 工作台仪表盘聚合端点（一次返回所有 KPI + 待办预览）：
/// - todoCount     当前用户的待办数
/// - startedCount  当前用户发起的实例总数
/// - approvedCount 当前用户已审批通过的实例数
/// - definitionsCount  系统已部署的流程定义数
/// - recentTasks   我的最近 5 条待办
async fn dashboard(
    State(client): State<FlowClient>,
    headers: HeaderMap,
    user: AuthUser,
) -> AppResult<ApiResponse<Value>> {
    let auth = forward_auth(&headers);
    let me_str = user.user_id.to_string();

    // 并行调 4 个 Java 端点
    let todo_fut = client.post_json(
        "/api/internal/v1/flow-engine/tasks/search",
        json!({ "candidateUser": me_str, "assignee": me_str, "pageSize": 5 }),
        auth.as_deref(),
    );
    let started_fut = client.post_json(
        "/api/internal/v1/flow-engine/instances/search",
        json!({ "applicantId": user.user_id, "status": "all", "pageSize": 1 }),
        auth.as_deref(),
    );
    let approved_fut = client.post_json(
        "/api/internal/v1/flow-engine/instances/search",
        json!({ "applicantId": user.user_id, "status": "completed", "pageSize": 1 }),
        auth.as_deref(),
    );
    let defs_fut = client.get_json("/api/internal/v1/flow-engine/healthz", auth.as_deref());

    let (todo, started, approved, defs) =
        tokio::join!(todo_fut, started_fut, approved_fut, defs_fut);
    let todo = todo?;
    let started = started?;
    let approved = approved?;
    let defs = defs?;

    let dash = json!({
        "todoCount":         todo.get("total").cloned().unwrap_or(json!(0)),
        "startedCount":      started.get("total").cloned().unwrap_or(json!(0)),
        "approvedCount":     approved.get("total").cloned().unwrap_or(json!(0)),
        "definitionsCount":  defs.get("processDefinitions").cloned().unwrap_or(json!(0)),
        "recentTasks":       todo.get("items").cloned().unwrap_or(json!([])),
    });
    Ok(ApiResponse::ok(dash))
}

/// 「我的已审批」聚合端点：从 Java instances/search 拿我发起的 + 完成态实例。
/// 同时附带 vars（变量取自 instance 详情）便于业务展示。
async fn my_approved(
    State(client): State<FlowClient>,
    headers: HeaderMap,
    user: AuthUser,
) -> AppResult<ApiResponse<Value>> {
    let auth = forward_auth(&headers);
    let search_body = json!({
        "applicantId": user.user_id,
        "status":      "completed",
        "pageSize":    100,
    });
    let resp = client
        .post_json(
            "/api/internal/v1/flow-engine/instances/search",
            search_body,
            auth.as_deref(),
        )
        .await?;
    Ok(ApiResponse::ok(resp))
}

/// 简易 URL 编码（覆盖 path 段常见特殊字符，足够 Flowable id / process key 用）
fn urlencode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            'a'..='z' | 'A'..='Z' | '0'..='9' | '-' | '_' | '.' | '~' => out.push(c),
            _ => {
                let mut buf = [0u8; 4];
                for b in c.encode_utf8(&mut buf).bytes() {
                    out.push_str(&format!("%{:02X}", b));
                }
            }
        }
    }
    out
}
