//! oa-integ: 集成对接模块（需求 §3.10 / 设计文档 19）MVP。
//!
//! 覆盖：开放 API 应用（AppKey/Secret + sha256 签名校验 + 调用计量）、Webhook 订阅、
//! 多通道通知（sms/email/wecom/dingtalk，mock 发送 + 流水）、SSO 账号绑定与免登解析。
//! 说明：真实企微/钉钉 OAuth、短信/邮件网关需外部凭证，此处发送为 mock 落流水、登录为绑定解析；
//! 签名校验是真实 sha256 计算。接入真实网关时替换 send/oauth 实现即可。
use std::sync::Arc;

use axum::{
    extract::{Extension, Path, Query, State},
    routing::{get, post, put},
    Json, Router,
};
use oa_auth::{AuthUser, JwtTokenProvider};
use oa_common::{ApiResponse, AppError, AppResult};
use oa_infra::DbPool;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use sqlx::FromRow;

pub mod channel;
pub mod esign;
pub use channel::{NotifyDispatcher, NotifyMsg};
pub use esign::{build_provider as build_esign_provider, ESignProvider};

#[derive(Clone)]
pub struct IntegState {
    pub pool: DbPool,
    /// 通知渠道分发器（NotifyChannel 适配器），由 build_app 据 [notify] 配置构造一次共享。
    pub dispatcher: Arc<NotifyDispatcher>,
    /// 电子签章 provider（诺慧签等），由 build_app 据 [esign] 配置构造一次共享。
    pub esign: Arc<dyn ESignProvider>,
}

/// 挂到 /api/v1/integ/* 下
pub fn integ_router(
    pool: DbPool,
    dispatcher: Arc<NotifyDispatcher>,
    esign: Arc<dyn ESignProvider>,
) -> Router {
    Router::new()
        .route("/apps", get(list_apps).post(create_app))
        .route("/apps/:id", axum::routing::delete(delete_app))
        .route("/apps/verify-sign", post(verify_sign))
        .route("/webhooks", get(list_webhooks).post(create_webhook))
        .route("/webhooks/:id", put(toggle_webhook).delete(delete_webhook))
        .route("/notify", post(send_notify))
        .route("/notify-logs", get(list_notify_logs))
        .route("/sso/bindings", get(list_bindings).post(create_binding))
        .route("/sso/bindings/:id", axum::routing::delete(delete_binding))
        .route("/sso/resolve", post(resolve_sso))
        .route("/sso/oauth/login-url", get(sso_oauth_url))
        .route("/sso/oauth/callback", post(sso_oauth_callback))
        .route("/esign/sign", post(esign_sign))
        .route("/esign-logs", get(list_esign_logs))
        .route("/stats", get(integ_stats))
        .with_state(IntegState {
            pool,
            dispatcher,
            esign,
        })
}

fn sha256_hex(s: &str) -> String {
    let mut h = Sha256::new();
    h.update(s.as_bytes());
    h.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

// ───────── 开放 API 应用 ─────────

/// 内部行：含 app_secret，仅 verify_sign 用它重算签名，**不直接序列化对外**。
#[derive(Debug, FromRow)]
pub struct AppRow {
    pub id: i64,
    pub app_key: String,
    pub app_secret: String,
    pub name: String,
    pub status: String,
    pub call_count: i64,
    pub remark: Option<String>,
    pub created_at: String,
}

/// 对外列表行：①-6 安全加固——**不含 app_secret**。
/// AppSecret 仅在创建时一次性返回，此后任何查询接口都不再回显。
#[derive(Debug, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct AppListRow {
    pub id: i64,
    pub app_key: String,
    pub name: String,
    pub status: String,
    pub call_count: i64,
    pub remark: Option<String>,
    pub created_at: String,
}

async fn list_apps(
    State(st): State<IntegState>,
    _u: AuthUser,
) -> AppResult<ApiResponse<Vec<AppListRow>>> {
    // 注意：SELECT 不取 app_secret，杜绝密钥经列表接口泄露。
    let rows = sqlx::query_as::<_, AppListRow>(
        "SELECT id, app_key, name, status, call_count, remark, created_at
         FROM integ_app ORDER BY id",
    )
    .fetch_all(&st.pool)
    .await?;
    Ok(ApiResponse::ok(rows))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppReq {
    pub name: String,
    pub remark: Option<String>,
}

async fn create_app(
    State(st): State<IntegState>,
    u: AuthUser,
    Json(req): Json<AppReq>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    oa_org::ensure_perm(&st.pool, u.user_id, "integ.app.write").await?;
    if req.name.trim().is_empty() {
        return Err(AppError::BadRequest("应用名称必填".into()));
    }
    let app_key = format!("ak_{}", uuid::Uuid::new_v4().simple());
    let app_secret = format!("sk_{}", uuid::Uuid::new_v4().simple());
    let id = oa_infra::insert_returning_id!(
        &st.pool,
        "INSERT INTO integ_app(app_key, app_secret, name, status, remark)
         VALUES (?, ?, ?, 'enabled', ?)",
        &app_key,
        &app_secret,
        &req.name,
        &req.remark,
    )?;
    // ①-6：AppSecret 仅此一次随创建返回，请妥善保存；之后任何查询接口都不再回显。
    // 注：secret 仍按原文存库（verify_sign 需用它重算签名，不能哈希存储）；
    //     DB at-rest 加密属更大改造，列为后续。
    Ok(ApiResponse::ok(serde_json::json!({
        "id": id,
        "appKey": app_key,
        "appSecret": app_secret,
        "notice": "appSecret 仅在创建时返回这一次，请立即保存；此后不再提供查询"
    })))
}

async fn delete_app(
    State(st): State<IntegState>,
    u: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    oa_org::ensure_perm(&st.pool, u.user_id, "integ.app.write").await?;
    sqlx::query("DELETE FROM integ_app WHERE id = ?")
        .bind(id)
        .execute(&st.pool)
        .await?;
    Ok(ApiResponse::ok(serde_json::json!({ "ok": true })))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VerifySignReq {
    pub app_key: String,
    pub timestamp: String,
    /// ①-6 防重放：客户端生成的一次性随机串，服务端校验通过后入库占用，重复即拒绝。
    pub nonce: String,
    pub sign: String,
}

/// 时间戳新鲜度窗口：±300 秒（5 分钟）。
const SIGN_FRESHNESS_SECS: i64 = 300;

/// 开放 API 签名校验：sign = sha256(appKey + timestamp + appSecret)。
/// ①-6 安全加固：
/// 1) timestamp 须在 ±5min 新鲜度窗口内（抗陈旧请求）；
/// 2) nonce 一次性（抗重放）：校验通过后写 integ_used_nonce，主键冲突即判定重放。
///
/// 校验通过则调用计量 +1。
async fn verify_sign(
    State(st): State<IntegState>,
    Json(req): Json<VerifySignReq>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    // 1) 基本字段
    if req.nonce.trim().is_empty() {
        return Err(AppError::BadRequest("缺少 nonce".into()));
    }
    // 2) 时间戳新鲜度（±5min）；timestamp 为 Unix 秒
    let ts: i64 = req
        .timestamp
        .parse()
        .map_err(|_| AppError::BadRequest("timestamp 非法".into()))?;
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    if (now - ts).abs() > SIGN_FRESHNESS_SECS {
        return Err(AppError::Business(
            "请求已过期(timestamp 超出 ±5min 新鲜度窗口)".into(),
        ));
    }

    // 3) 取 secret 并校验签名
    let app = sqlx::query_as::<_, AppRow>(
        "SELECT id, app_key, app_secret, name, status, call_count, remark, created_at
         FROM integ_app WHERE app_key = ? AND status = 'enabled'",
    )
    .bind(&req.app_key)
    .fetch_optional(&st.pool)
    .await?
    .ok_or_else(|| AppError::Business("AppKey 无效或已禁用".into()))?;

    let expect = sha256_hex(&format!(
        "{}{}{}",
        req.app_key, req.timestamp, app.app_secret
    ));
    if expect != req.sign {
        return Err(AppError::Business("签名校验失败".into()));
    }

    // 4) 防重放：签名通过后占用 nonce（主键冲突即重放）。放在签名校验之后，避免无效请求污染 nonce 表。
    let claimed = sqlx::query("INSERT INTO integ_used_nonce(nonce, app_key) VALUES (?, ?)")
        .bind(&req.nonce)
        .bind(&req.app_key)
        .execute(&st.pool)
        .await;
    if claimed.is_err() {
        // 唯一键冲突 → nonce 已用过 → 判定重放
        return Err(AppError::Business("nonce 已使用(疑似重放攻击)".into()));
    }

    // 5) 命中：调用计量 +1
    sqlx::query("UPDATE integ_app SET call_count = call_count + 1 WHERE id = ?")
        .bind(app.id)
        .execute(&st.pool)
        .await?;
    Ok(ApiResponse::ok(serde_json::json!({
        "verified": true, "callCount": app.call_count + 1
    })))
}

// ───────── Webhook 订阅 ─────────

#[derive(Debug, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct WebhookRow {
    pub id: i64,
    pub name: String,
    pub url: String,
    pub event: String,
    pub enabled: i64,
    pub created_at: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WebhookReq {
    pub name: String,
    pub url: String,
    pub event: String,
    pub enabled: Option<i64>,
}

async fn list_webhooks(
    State(st): State<IntegState>,
    _u: AuthUser,
) -> AppResult<ApiResponse<Vec<WebhookRow>>> {
    let rows = sqlx::query_as::<_, WebhookRow>(
        "SELECT id, name, url, event, enabled, created_at FROM integ_webhook ORDER BY id",
    )
    .fetch_all(&st.pool)
    .await?;
    Ok(ApiResponse::ok(rows))
}

async fn create_webhook(
    State(st): State<IntegState>,
    u: AuthUser,
    Json(req): Json<WebhookReq>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    oa_org::ensure_perm(&st.pool, u.user_id, "integ.webhook.write").await?;
    if req.name.trim().is_empty() || req.url.trim().is_empty() || req.event.trim().is_empty() {
        return Err(AppError::BadRequest("名称/URL/事件必填".into()));
    }
    let id = oa_infra::insert_returning_id!(
        &st.pool,
        "INSERT INTO integ_webhook(name, url, event, enabled) VALUES (?, ?, ?, ?)",
        &req.name,
        &req.url,
        &req.event,
        req.enabled.unwrap_or(1),
    )?;
    Ok(ApiResponse::ok(serde_json::json!({ "id": id })))
}

async fn toggle_webhook(
    State(st): State<IntegState>,
    u: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    oa_org::ensure_perm(&st.pool, u.user_id, "integ.webhook.write").await?;
    let n = sqlx::query("UPDATE integ_webhook SET enabled = 1 - enabled WHERE id = ?")
        .bind(id)
        .execute(&st.pool)
        .await?
        .rows_affected();
    if n == 0 {
        return Err(AppError::NotFound(format!("Webhook {id} 不存在")));
    }
    Ok(ApiResponse::ok(serde_json::json!({ "ok": true })))
}

async fn delete_webhook(
    State(st): State<IntegState>,
    u: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    oa_org::ensure_perm(&st.pool, u.user_id, "integ.webhook.write").await?;
    sqlx::query("DELETE FROM integ_webhook WHERE id = ?")
        .bind(id)
        .execute(&st.pool)
        .await?;
    Ok(ApiResponse::ok(serde_json::json!({ "ok": true })))
}

// ───────── 多通道通知（mock 发送 + 流水） ─────────

#[derive(Debug, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct NotifyLogRow {
    pub id: i64,
    pub channel: String,
    pub target: String,
    pub title: Option<String>,
    pub content: Option<String>,
    pub status: String,
    pub created_at: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NotifyReq {
    pub channel: String,
    pub target: String,
    pub title: Option<String>,
    pub content: Option<String>,
}

/// 多通道通知：inapp/email/sms/wecom/dingtalk。经 NotifyDispatcher 路由到各适配器，
/// inapp 真写站内信，外部渠道未配凭据时 mock；统一落 integ_notify_log 记录实际状态。
async fn send_notify(
    State(st): State<IntegState>,
    u: AuthUser,
    Json(req): Json<NotifyReq>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    oa_org::ensure_perm(&st.pool, u.user_id, "integ.notify.send").await?;
    if req.target.trim().is_empty() {
        return Err(AppError::BadRequest("接收目标必填".into()));
    }
    let msg = NotifyMsg {
        target: &req.target,
        title: req.title.as_deref(),
        content: req.content.as_deref(),
    };
    // 经适配器分发（未知通道由 dispatcher 返回 BadRequest）
    let status = st.dispatcher.dispatch(&st.pool, &req.channel, &msg).await?;
    let id = oa_infra::insert_returning_id!(
        &st.pool,
        "INSERT INTO integ_notify_log(channel, target, title, content, status)
         VALUES (?, ?, ?, ?, ?)",
        &req.channel,
        &req.target,
        &req.title,
        &req.content,
        &status,
    )?;
    Ok(ApiResponse::ok(
        serde_json::json!({ "id": id, "status": status }),
    ))
}

async fn list_notify_logs(
    State(st): State<IntegState>,
    _u: AuthUser,
) -> AppResult<ApiResponse<Vec<NotifyLogRow>>> {
    let rows = sqlx::query_as::<_, NotifyLogRow>(
        "SELECT id, channel, target, title, content, status, created_at
         FROM integ_notify_log ORDER BY id DESC LIMIT 200",
    )
    .fetch_all(&st.pool)
    .await?;
    Ok(ApiResponse::ok(rows))
}

// ───────── 电子签章（诺慧签联动，item8）─────────

#[derive(Debug, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct EsignLogRow {
    pub id: i64,
    pub provider: String,
    pub biz_type: Option<String>,
    pub biz_id: Option<String>,
    pub file_name: Option<String>,
    pub seal_name: Option<String>,
    pub status: String,
    pub sign_no: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EsignReq {
    pub file_name: String,
    pub seal_name: Option<String>,
    pub biz_type: Option<String>,
    pub biz_id: Option<String>,
}

/// 发起电子签章：经 provider（mock/诺慧签）签章，落 integ_esign_log。
async fn esign_sign(
    State(st): State<IntegState>,
    u: AuthUser,
    Json(req): Json<EsignReq>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    oa_org::ensure_perm(&st.pool, u.user_id, "integ.esign.sign").await?;
    if req.file_name.trim().is_empty() {
        return Err(AppError::BadRequest("待签文件名必填".into()));
    }
    let seal = req.seal_name.as_deref().unwrap_or("公章");
    let biz_type = req.biz_type.as_deref().unwrap_or("manual");
    let biz_id = req.biz_id.as_deref().unwrap_or("");
    let res = st
        .esign
        .sign(&esign::SignReq {
            file_name: &req.file_name,
            seal_name: seal,
            biz_type,
            biz_id,
        })
        .await?;
    let id = oa_infra::insert_returning_id!(
        &st.pool,
        "INSERT INTO integ_esign_log(provider, biz_type, biz_id, file_name, seal_name, status, sign_no, operator_id)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
        st.esign.name(),
        &req.biz_type,
        &req.biz_id,
        &req.file_name,
        &req.seal_name,
        &res.status,
        &res.sign_no,
        u.user_id,
    )?;
    Ok(ApiResponse::ok(serde_json::json!({
        "id": id, "status": res.status, "signNo": res.sign_no, "provider": st.esign.name()
    })))
}

async fn list_esign_logs(
    State(st): State<IntegState>,
    _u: AuthUser,
) -> AppResult<ApiResponse<Vec<EsignLogRow>>> {
    let rows = sqlx::query_as::<_, EsignLogRow>(
        "SELECT id, provider, biz_type, biz_id, file_name, seal_name, status, sign_no, created_at
         FROM integ_esign_log ORDER BY id DESC LIMIT 200",
    )
    .fetch_all(&st.pool)
    .await?;
    Ok(ApiResponse::ok(rows))
}

// ───────── SSO 账号绑定 / 免登解析 ─────────

#[derive(Debug, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct BindingRow {
    pub id: i64,
    pub provider: String,
    pub external_id: String,
    pub user_id: i64,
    pub user_name: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BindingReq {
    pub provider: String,
    pub external_id: String,
    pub user_id: i64,
    pub user_name: Option<String>,
}

async fn list_bindings(
    State(st): State<IntegState>,
    _u: AuthUser,
) -> AppResult<ApiResponse<Vec<BindingRow>>> {
    let rows = sqlx::query_as::<_, BindingRow>(
        "SELECT id, provider, external_id, user_id, user_name, created_at
         FROM integ_sso_binding ORDER BY id",
    )
    .fetch_all(&st.pool)
    .await?;
    Ok(ApiResponse::ok(rows))
}

async fn create_binding(
    State(st): State<IntegState>,
    u: AuthUser,
    Json(req): Json<BindingReq>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    oa_org::ensure_perm(&st.pool, u.user_id, "integ.sso.write").await?;
    if req.provider.trim().is_empty() || req.external_id.trim().is_empty() {
        return Err(AppError::BadRequest("provider/externalId 必填".into()));
    }
    let id = oa_infra::insert_returning_id!(
        &st.pool,
        "INSERT INTO integ_sso_binding(provider, external_id, user_id, user_name)
         VALUES (?, ?, ?, ?)",
        &req.provider,
        &req.external_id,
        req.user_id,
        &req.user_name,
    )?;
    Ok(ApiResponse::ok(serde_json::json!({ "id": id })))
}

async fn delete_binding(
    State(st): State<IntegState>,
    u: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    oa_org::ensure_perm(&st.pool, u.user_id, "integ.sso.write").await?;
    sqlx::query("DELETE FROM integ_sso_binding WHERE id = ?")
        .bind(id)
        .execute(&st.pool)
        .await?;
    Ok(ApiResponse::ok(serde_json::json!({ "ok": true })))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ResolveReq {
    pub provider: String,
    pub external_id: String,
}

/// 免登解析：第三方平台 userid → OA 用户（演示 SSO 作为 SP 的账号映射）。
/// ①-6 最低防线：不再可匿名调用，必须携带有效 JWT(`AuthUser`)。
/// 待 ①-4 改为基于 `X-Internal-Token` 的服务间鉴权(网关→内网子服务)后，
/// 此处可放宽为内部令牌而非终端用户令牌。
async fn resolve_sso(
    State(st): State<IntegState>,
    _u: AuthUser,
    Json(req): Json<ResolveReq>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    let b = sqlx::query_as::<_, BindingRow>(
        "SELECT id, provider, external_id, user_id, user_name, created_at
         FROM integ_sso_binding WHERE provider = ? AND external_id = ?",
    )
    .bind(&req.provider)
    .bind(&req.external_id)
    .fetch_optional(&st.pool)
    .await?
    .ok_or_else(|| AppError::Business("未绑定 OA 账号（需先完成账号绑定）".into()))?;
    Ok(ApiResponse::ok(serde_json::json!({
        "userId": b.user_id, "userName": b.user_name, "provider": b.provider
    })))
}

// ───────── 统计 ─────────

async fn integ_stats(
    State(st): State<IntegState>,
    _u: AuthUser,
) -> AppResult<ApiResponse<serde_json::Value>> {
    let apps: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM integ_app")
        .fetch_one(&st.pool)
        .await?;
    let webhooks: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM integ_webhook WHERE enabled = 1")
        .fetch_one(&st.pool)
        .await?;
    let notifies: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM integ_notify_log")
        .fetch_one(&st.pool)
        .await?;
    let bindings: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM integ_sso_binding")
        .fetch_one(&st.pool)
        .await?;
    Ok(ApiResponse::ok(serde_json::json!({
        "apps": apps,
        "webhooks": webhooks,
        "notifies": notifies,
        "ssoBindings": bindings,
    })))
}

// ───────── SSO OAuth 免登（item26）─────────
//
// 真实企微/钉钉 OAuth：login-url 生成厂商授权 URL → 用户授权 → 回调带 code →
// callback 用 code 换 token 再拉 userinfo 得 external_id。本实现默认 mock provider
// （external_id = code，自包含可演示，无需真实应用凭据）；配好凭据后替换 code→external_id 换取逻辑即可。

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OauthUrlQuery {
    pub provider: String,
}

/// 生成 OAuth 登录 URL（公开，登录页调用）。mock 直接给出可回调的 code。
async fn sso_oauth_url(
    Query(q): Query<OauthUrlQuery>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    let mock_code = format!(
        "mock-{}-{}",
        q.provider,
        &uuid::Uuid::new_v4().simple().to_string()[..8]
    );
    Ok(ApiResponse::ok(serde_json::json!({
        "provider": q.provider,
        "url": format!("/sso-callback?provider={}&code={}", q.provider, mock_code),
        "mockCode": mock_code,
        "mock": true,
    })))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OauthCallbackReq {
    pub provider: String,
    pub code: String,
}

/// OAuth 回调免登（公开）：code→external_id（mock=code）→查绑定→签发 access token。
/// 未绑定则返回 needBind，前端引导用户先用账号密码登录后绑定。
async fn sso_oauth_callback(
    State(st): State<IntegState>,
    Extension(jwt): Extension<JwtTokenProvider>,
    Json(req): Json<OauthCallbackReq>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    if req.code.trim().is_empty() {
        return Err(AppError::BadRequest("code 必填".into()));
    }
    // mock provider：external_id 直接取 code（真实 provider 在此用 code 换 token 再拉 userinfo）
    let external_id = req.code.clone();
    let bound: Option<(i64,)> = sqlx::query_as(
        "SELECT user_id FROM integ_sso_binding WHERE provider = ? AND external_id = ?",
    )
    .bind(&req.provider)
    .bind(&external_id)
    .fetch_optional(&st.pool)
    .await?;
    match bound {
        Some((uid,)) => {
            let (username, tv): (String, i64) =
                sqlx::query_as("SELECT username, token_version FROM sys_user WHERE id = ?")
                    .bind(uid)
                    .fetch_one(&st.pool)
                    .await?;
            let token = jwt
                .sign_access(uid, &username, tv)
                .map_err(|e| AppError::Internal(format!("签发 token 失败: {e}")))?;
            Ok(ApiResponse::ok(serde_json::json!({
                "accessToken": token,
                "userId": uid.to_string(),
                "username": username,
            })))
        }
        None => Ok(ApiResponse::ok(serde_json::json!({
            "needBind": true,
            "provider": req.provider,
            "externalId": external_id,
        }))),
    }
}
