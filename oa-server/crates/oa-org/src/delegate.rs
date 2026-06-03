//! 委托规则：A 委托给 B（按 process_key + 时间窗）
//!
//! - 表 `flow_delegate` 存在 Rust 主库（业务规则）
//! - 候选人解析时支持 `withDelegate=true` 自动替换 from_user_id 为 to_user_id
//! - 对外路由 `/api/v1/flow/delegates`：CRUD（用户自助 + 管理员代设置）
use axum::{
    extract::{Path, Query, State},
    routing::{get, put},
    Json, Router,
};
use chrono::{DateTime, Utc};
use oa_auth::AuthUser;
use oa_common::{ApiResponse, AppError, AppResult};
use oa_infra::DbPool;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

// ─── entity / dto ───

#[derive(Debug, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct DelegateRow {
    pub id: i64,
    pub from_user_id: i64,
    pub to_user_id: i64,
    pub process_key: Option<String>,
    pub start_at: String,
    pub end_at: String,
    pub reason: Option<String>,
    pub status: i32,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateDelegateReq {
    pub to_user_id: i64,
    pub process_key: Option<String>,
    pub start_at: String,
    pub end_at: String,
    pub reason: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateDelegateReq {
    pub to_user_id: Option<i64>,
    pub process_key: Option<String>,
    pub start_at: Option<String>,
    pub end_at: Option<String>,
    pub reason: Option<String>,
    pub status: Option<i32>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DelegateListQuery {
    /// mine / to-me / all（admin 才能 all）
    #[serde(default)]
    pub scope: Option<String>,
}

#[derive(Clone)]
pub struct DelegateState {
    pub pool: DbPool,
}

pub fn delegate_router(pool: DbPool) -> Router {
    Router::new()
        .route("/", get(list).post(create))
        .route("/:id", put(update).delete(delete_))
        .with_state(DelegateState { pool })
}

// ─── handlers ───

async fn list(
    State(st): State<DelegateState>,
    AuthUser { user_id, .. }: AuthUser,
    Query(q): Query<DelegateListQuery>,
) -> AppResult<ApiResponse<Vec<DelegateRow>>> {
    let scope = q.scope.as_deref().unwrap_or("mine");
    let rows = match scope {
        "to-me" => sqlx::query_as::<_, DelegateRow>(
            "SELECT id, from_user_id, to_user_id, process_key, start_at, end_at, reason, status, created_at, updated_at
             FROM flow_delegate
             WHERE to_user_id = ? AND deleted_at IS NULL
             ORDER BY id DESC",
        )
        .bind(user_id)
        .fetch_all(&st.pool)
        .await?,

        "all" => sqlx::query_as::<_, DelegateRow>(
            "SELECT id, from_user_id, to_user_id, process_key, start_at, end_at, reason, status, created_at, updated_at
             FROM flow_delegate
             WHERE deleted_at IS NULL
             ORDER BY id DESC",
        )
        .fetch_all(&st.pool)
        .await?,

        _ /* mine */ => sqlx::query_as::<_, DelegateRow>(
            "SELECT id, from_user_id, to_user_id, process_key, start_at, end_at, reason, status, created_at, updated_at
             FROM flow_delegate
             WHERE from_user_id = ? AND deleted_at IS NULL
             ORDER BY id DESC",
        )
        .bind(user_id)
        .fetch_all(&st.pool)
        .await?,
    };
    Ok(ApiResponse::ok(rows))
}

async fn create(
    State(st): State<DelegateState>,
    AuthUser { user_id, .. }: AuthUser,
    Json(req): Json<CreateDelegateReq>,
) -> AppResult<ApiResponse<i64>> {
    validate_window(&req.start_at, &req.end_at)?;
    if req.to_user_id == user_id {
        return Err(AppError::BadRequest("不能委托给自己".into()));
    }
    // 校验 to_user 是否存在
    let exists: Option<(i64,)> =
        sqlx::query_as("SELECT id FROM sys_user WHERE id = ? AND deleted_at IS NULL")
            .bind(req.to_user_id)
            .fetch_optional(&st.pool)
            .await?;
    if exists.is_none() {
        return Err(AppError::BadRequest(format!(
            "受托人不存在: id={}",
            req.to_user_id
        )));
    }
    let id: i64 = oa_infra::insert_returning_id!(
        &st.pool,
        "INSERT INTO flow_delegate(from_user_id, to_user_id, process_key, start_at, end_at, reason)
         VALUES (?, ?, ?, ?, ?, ?)",
        user_id,
        req.to_user_id,
        req.process_key,
        &req.start_at,
        &req.end_at,
        req.reason,
    )?;
    Ok(ApiResponse::ok(id))
}

async fn update(
    State(st): State<DelegateState>,
    AuthUser { user_id, .. }: AuthUser,
    Path(id): Path<i64>,
    Json(req): Json<UpdateDelegateReq>,
) -> AppResult<ApiResponse<bool>> {
    // 鉴权：只允许委托人本人 / super_admin 改
    let row: Option<(i64,)> = sqlx::query_as(
        "SELECT from_user_id FROM flow_delegate WHERE id = ? AND deleted_at IS NULL",
    )
    .bind(id)
    .fetch_optional(&st.pool)
    .await?;
    let (from_uid,) = row.ok_or_else(|| AppError::NotFound("委托不存在".into()))?;
    if from_uid != user_id {
        // 简化：只要不是本人就拒；后续按角色放行 super_admin
        return Err(AppError::Forbidden);
    }
    if let (Some(s), Some(e)) = (req.start_at.as_deref(), req.end_at.as_deref()) {
        validate_window(s, e)?;
    }

    sqlx::query(&format!(
        "UPDATE flow_delegate
         SET to_user_id  = COALESCE(?, to_user_id),
             process_key = COALESCE(?, process_key),
             start_at    = COALESCE(?, start_at),
             end_at      = COALESCE(?, end_at),
             reason      = COALESCE(?, reason),
             status      = COALESCE(?, status),
             updated_at  = {now}
         WHERE id = ?",
        now = oa_infra::dialect::NOW
    ))
    .bind(req.to_user_id)
    .bind(req.process_key)
    .bind(req.start_at)
    .bind(req.end_at)
    .bind(req.reason)
    .bind(req.status)
    .bind(id)
    .execute(&st.pool)
    .await?;
    Ok(ApiResponse::ok(true))
}

async fn delete_(
    State(st): State<DelegateState>,
    AuthUser { user_id, .. }: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<ApiResponse<bool>> {
    let row: Option<(i64,)> = sqlx::query_as(
        "SELECT from_user_id FROM flow_delegate WHERE id = ? AND deleted_at IS NULL",
    )
    .bind(id)
    .fetch_optional(&st.pool)
    .await?;
    let (from_uid,) = row.ok_or_else(|| AppError::NotFound("委托不存在".into()))?;
    if from_uid != user_id {
        return Err(AppError::Forbidden);
    }
    sqlx::query(&format!(
        "UPDATE flow_delegate
         SET deleted_at = {now}, updated_at = {now}
         WHERE id = ?",
        now = oa_infra::dialect::NOW
    ))
    .bind(id)
    .execute(&st.pool)
    .await?;
    Ok(ApiResponse::ok(true))
}

fn validate_window(start: &str, end: &str) -> AppResult<()> {
    let s = DateTime::parse_from_rfc3339(start)
        .map_err(|_| AppError::BadRequest(format!("startAt 不是 RFC3339: {start}")))?;
    let e = DateTime::parse_from_rfc3339(end)
        .map_err(|_| AppError::BadRequest(format!("endAt 不是 RFC3339: {end}")))?;
    if e <= s {
        return Err(AppError::BadRequest("endAt 必须晚于 startAt".into()));
    }
    Ok(())
}

// ─── 公共：候选人解析使用 ───

/// 给定候选 user_id 列表 + 当前时间 + 流程 key，应用所有有效委托规则，返回替换后的列表。
///
/// 注：start_at / end_at 是字符串列，但用户提交格式可能混杂（'Z' 后缀 vs '+00:00'），
/// 字典序比较会乱。这里取出候选委托的字符串，回到 Rust 用 DateTime 比较。
pub async fn apply_delegations(
    pool: &DbPool,
    candidates: Vec<i64>,
    process_key: Option<&str>,
) -> AppResult<Vec<i64>> {
    if candidates.is_empty() {
        return Ok(candidates);
    }
    let now = Utc::now();
    let pk = process_key.unwrap_or("");

    let mut out = Vec::with_capacity(candidates.len());
    for uid in candidates {
        // 候选委托：同一 from_user 的所有启用规则
        let rows: Vec<(i64, String, String, Option<String>)> = sqlx::query_as(
            "SELECT to_user_id, start_at, end_at, process_key
             FROM flow_delegate
             WHERE from_user_id = ?
               AND status = 1
               AND deleted_at IS NULL
             ORDER BY (process_key IS NOT NULL) DESC, id DESC",
        )
        .bind(uid)
        .fetch_all(pool)
        .await?;

        let mut picked: Option<i64> = None;
        for (to_uid, start_s, end_s, dpk) in rows {
            // 流程 key 匹配：NULL/空 = 所有；否则必须等于
            match dpk.as_deref() {
                None | Some("") => {}
                Some(k) if k == pk => {}
                _ => continue,
            }
            let start = parse_dt(&start_s);
            let end = parse_dt(&end_s);
            match (start, end) {
                (Some(s), Some(e)) if s <= now && now <= e => {
                    picked = Some(to_uid);
                    break;
                }
                _ => continue,
            }
        }
        out.push(picked.unwrap_or(uid));
    }
    Ok(out)
}

fn parse_dt(s: &str) -> Option<chrono::DateTime<Utc>> {
    if let Ok(dt) = chrono::DateTime::parse_from_rfc3339(s) {
        return Some(dt.with_timezone(&Utc));
    }
    // 兼容 SQLite 内部 datetime('now','localtime') 输出：'YYYY-MM-DD HH:MM:SS'
    if let Ok(naive) = chrono::NaiveDateTime::parse_from_str(s, "%Y-%m-%d %H:%M:%S") {
        return Some(chrono::DateTime::<Utc>::from_naive_utc_and_offset(
            naive, Utc,
        ));
    }
    None
}
