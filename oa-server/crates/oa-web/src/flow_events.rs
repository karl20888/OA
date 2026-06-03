//! `/api/v1/internal/flow-events`：接收 Java 流程子服务推送的事件，写入 Rust `flow_outbox`。
//!
//! - 至少一次：Java 端按 routing_key + 唯一 payload 重试投递
//! - 幂等：本表按 (routing_key, payload-hash) 实质幂等；这里简化为直接 append + 状态机
//! - 消费：独立后台任务定时扫 status=0 的行，分发给业务模块（W6+ 落地）
use axum::{
    extract::{Query, State},
    routing::{get, post},
    Json, Router,
};
use chrono::Utc;
use oa_common::{ApiResponse, AppError, AppResult};
use oa_infra::DbPool;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::FromRow;

#[derive(Clone)]
pub struct FlowEventsState {
    pub pool: DbPool,
}

pub fn flow_events_router(pool: DbPool) -> Router {
    Router::new()
        .route("/", post(ingest)) // POST /internal/flow-events
        .route("/recent", get(list_recent)) // GET  /internal/flow-events/recent
        .route("/log", get(list_log)) // GET  /internal/flow-events/log  归档表
        .with_state(FlowEventsState { pool })
}

// ─── 入站 DTO ───

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IngestRequest {
    pub routing_key: String,
    pub payload: Value,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IngestResponse {
    pub id: i64,
    pub stored: bool,
}

#[derive(Debug, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct OutboxRow {
    pub id: i64,
    pub routing_key: String,
    pub payload: String,
    pub status: i32,
    pub retries: i32,
    pub last_error: Option<String>,
    pub created_at: String,
    pub consumed_at: Option<String>,
}

// ─── handlers ───

async fn ingest(
    State(st): State<FlowEventsState>,
    Json(req): Json<IngestRequest>,
) -> AppResult<ApiResponse<IngestResponse>> {
    if req.routing_key.is_empty() {
        return Err(AppError::BadRequest("routing_key 必填".into()));
    }
    let payload_str = serde_json::to_string(&req.payload)
        .map_err(|e| AppError::BadRequest(format!("payload 不是合法 JSON: {e}")))?;

    let id: i64 = oa_infra::insert_returning_id!(
        &st.pool,
        "INSERT INTO flow_outbox(routing_key, payload, status, created_at)
         VALUES (?, ?, 0, ?)",
        &req.routing_key,
        &payload_str,
        Utc::now().to_rfc3339(),
    )?;

    tracing::info!(routing_key = %req.routing_key, outbox_id = id, "flow-event ingested");

    Ok(ApiResponse::ok(IngestResponse { id, stored: true }))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RecentQuery {
    #[serde(default)]
    limit: Option<i64>,
    routing_key: Option<String>,
    status: Option<i32>,
}

#[derive(Debug, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct EventLogRow {
    pub id: i64,
    pub outbox_id: i64,
    pub routing_key: String,
    pub process_key: Option<String>,
    pub business_key: Option<String>,
    pub instance_id: Option<String>,
    pub task_id: Option<String>,
    pub payload: String,
    pub consumed_at: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct LogQuery {
    #[serde(default)]
    limit: Option<i64>,
    routing_key: Option<String>,
    process_key: Option<String>,
    business_key: Option<String>,
    instance_id: Option<String>,
}

async fn list_log(
    State(st): State<FlowEventsState>,
    Query(q): Query<LogQuery>,
) -> AppResult<ApiResponse<Vec<EventLogRow>>> {
    let limit = q.limit.unwrap_or(50).clamp(1, 500);
    // 简单：只支持单条件 OR 全量过滤，避免复杂 WHERE 拼接
    let rows: Vec<EventLogRow> = if let Some(i) = q.instance_id {
        sqlx::query_as(
            "SELECT id, outbox_id, routing_key, process_key, business_key, instance_id, task_id, payload, consumed_at
             FROM flow_event_log WHERE instance_id = ? ORDER BY id DESC LIMIT ?",
        ).bind(i).bind(limit).fetch_all(&st.pool).await?
    } else if let Some(b) = q.business_key {
        sqlx::query_as(
            "SELECT id, outbox_id, routing_key, process_key, business_key, instance_id, task_id, payload, consumed_at
             FROM flow_event_log WHERE business_key = ? ORDER BY id DESC LIMIT ?",
        ).bind(b).bind(limit).fetch_all(&st.pool).await?
    } else if let Some(p) = q.process_key {
        sqlx::query_as(
            "SELECT id, outbox_id, routing_key, process_key, business_key, instance_id, task_id, payload, consumed_at
             FROM flow_event_log WHERE process_key = ? ORDER BY id DESC LIMIT ?",
        ).bind(p).bind(limit).fetch_all(&st.pool).await?
    } else if let Some(r) = q.routing_key {
        sqlx::query_as(
            "SELECT id, outbox_id, routing_key, process_key, business_key, instance_id, task_id, payload, consumed_at
             FROM flow_event_log WHERE routing_key = ? ORDER BY id DESC LIMIT ?",
        ).bind(r).bind(limit).fetch_all(&st.pool).await?
    } else {
        sqlx::query_as(
            "SELECT id, outbox_id, routing_key, process_key, business_key, instance_id, task_id, payload, consumed_at
             FROM flow_event_log ORDER BY id DESC LIMIT ?",
        ).bind(limit).fetch_all(&st.pool).await?
    };
    Ok(ApiResponse::ok(rows))
}

async fn list_recent(
    State(st): State<FlowEventsState>,
    Query(q): Query<RecentQuery>,
) -> AppResult<ApiResponse<Vec<OutboxRow>>> {
    let limit = q.limit.unwrap_or(50).clamp(1, 500);

    // 动态 WHERE：sqlx 静态绑定不支持可选，所以分支
    let rows = match (q.routing_key.as_deref(), q.status) {
        (Some(rk), Some(s)) => sqlx::query_as::<_, OutboxRow>(
            "SELECT id, routing_key, payload, status, retries, last_error, created_at, consumed_at
             FROM flow_outbox WHERE routing_key = ? AND status = ?
             ORDER BY id DESC LIMIT ?",
        )
        .bind(rk)
        .bind(s)
        .bind(limit)
        .fetch_all(&st.pool)
        .await?,
        (Some(rk), None) => sqlx::query_as::<_, OutboxRow>(
            "SELECT id, routing_key, payload, status, retries, last_error, created_at, consumed_at
             FROM flow_outbox WHERE routing_key = ? ORDER BY id DESC LIMIT ?",
        )
        .bind(rk)
        .bind(limit)
        .fetch_all(&st.pool)
        .await?,
        (None, Some(s)) => sqlx::query_as::<_, OutboxRow>(
            "SELECT id, routing_key, payload, status, retries, last_error, created_at, consumed_at
             FROM flow_outbox WHERE status = ? ORDER BY id DESC LIMIT ?",
        )
        .bind(s)
        .bind(limit)
        .fetch_all(&st.pool)
        .await?,
        (None, None) => sqlx::query_as::<_, OutboxRow>(
            "SELECT id, routing_key, payload, status, retries, last_error, created_at, consumed_at
             FROM flow_outbox ORDER BY id DESC LIMIT ?",
        )
        .bind(limit)
        .fetch_all(&st.pool)
        .await?,
    };

    Ok(ApiResponse::ok(rows))
}
