//! oa-doc: 公文管理模块（需求 §3.5 / 设计文档 14）MVP。
//!
//! 覆盖：发文（拟稿 / 文号自动生成 / 签发）、收文（登记 / 办结 / 督办）、统计。
//! 后续扩展：流程审批化拟稿核稿签发、wangEditor 富文本、扫描件 OCR、归档台账导出。
use axum::{
    extract::{Path, State},
    routing::{get, post, put},
    Json, Router,
};
use oa_auth::AuthUser;
use oa_common::{ApiResponse, AppError, AppResult, PageResult};
use oa_infra::DbPool;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Clone)]
pub struct DocState {
    pub pool: DbPool,
}

/// 挂到 /api/v1/doc/* 下
pub fn doc_router(pool: DbPool) -> Router {
    Router::new()
        .route("/outgoing/search", post(search_outgoing))
        .route("/outgoing", post(create_outgoing))
        .route(
            "/outgoing/:id",
            get(get_outgoing)
                .put(update_outgoing)
                .delete(delete_outgoing),
        )
        .route("/outgoing/:id/issue", post(issue_outgoing))
        .route("/outgoing/:id/submit", post(submit_outgoing))
        .route("/incoming", get(list_incoming).post(create_incoming))
        .route("/incoming/pending", get(pending_incoming))
        .route("/incoming/overdue", get(overdue_incoming))
        .route(
            "/incoming/:id",
            put(update_incoming).delete(delete_incoming),
        )
        .route("/incoming/:id/complete", post(complete_incoming))
        .route("/incoming/:id/assign", post(assign_incoming))
        .route("/incoming/:id/review", post(review_incoming))
        .route("/incoming/:id/supervise", post(supervise_incoming))
        .route("/incoming/:id/progress", post(progress_incoming))
        .route("/incoming/:id/urge", post(urge_incoming))
        .route("/incoming/:id/flow-log", get(incoming_flow_log))
        .route("/archive/search", get(archive_search))
        .route("/archive/export", get(archive_export))
        .route("/stats", get(doc_stats))
        .with_state(DocState { pool })
}

// ───────── 发文 ─────────

#[derive(Debug, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct OutgoingRow {
    pub id: i64,
    pub doc_no: String,
    pub title: String,
    pub category: Option<String>,
    pub urgency: String,
    pub content: Option<String>,
    pub status: String,
    pub drafter_id: Option<i64>,
    pub drafter_name: Option<String>,
    pub dept_name: Option<String>,
    pub issued_date: Option<String>,
    pub remark: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    #[serde(skip_serializing)]
    pub deleted_at: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OutgoingSearchReq {
    pub keyword: Option<String>,
    pub status: Option<String>,
    pub page_no: Option<u32>,
    pub page_size: Option<u32>,
}

async fn search_outgoing(
    State(st): State<DocState>,
    u: AuthUser,
    Json(req): Json<OutgoingSearchReq>,
) -> AppResult<ApiResponse<PageResult<OutgoingRow>>> {
    let page_no = req.page_no.unwrap_or(1).max(1);
    let page_size = req.page_size.unwrap_or(20).clamp(1, 200);
    let offset = (page_no - 1) * page_size;

    let mut cond = String::from(" WHERE deleted_at IS NULL");
    // 数据范围注入（item13/F）：本人=拟稿人(drafter_id)；公文表无 dept_id（仅 dept_name），
    // 故部门/公司档按 helper 回退本人；超管/全部范围不加限制。
    if let Some(ew) = oa_org::scope_where_for(
        &st.pool,
        u.user_id,
        &oa_common::data_scope::ScopeCols {
            id_col: "drafter_id",
            dept_col: None,
            company_col: None,
        },
    )
    .await?
    {
        cond.push_str(&ew);
    }
    let mut binds: Vec<String> = vec![];
    if let Some(k) = req.keyword.as_ref().filter(|s| !s.is_empty()) {
        cond.push_str(" AND (doc_no LIKE ? OR title LIKE ?)");
        let like = format!("%{k}%");
        binds.push(like.clone());
        binds.push(like);
    }
    if let Some(s) = req.status.as_ref().filter(|s| !s.is_empty()) {
        cond.push_str(" AND status = ?");
        binds.push(s.clone());
    }

    let count_sql = format!("SELECT COUNT(*) FROM doc_outgoing{cond}");
    let mut cq = sqlx::query_scalar::<_, i64>(&count_sql);
    for b in &binds {
        cq = cq.bind(b);
    }
    let total = cq.fetch_one(&st.pool).await?;

    let list_sql = format!(
        "SELECT * FROM doc_outgoing{cond} ORDER BY id DESC LIMIT {page_size} OFFSET {offset}"
    );
    let mut lq = sqlx::query_as::<_, OutgoingRow>(&list_sql);
    for b in &binds {
        lq = lq.bind(b);
    }
    let rows = lq.fetch_all(&st.pool).await?;
    Ok(ApiResponse::ok(PageResult::new(
        page_no,
        page_size,
        total as u64,
        rows,
    )))
}

async fn get_outgoing(
    State(st): State<DocState>,
    _u: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<ApiResponse<OutgoingRow>> {
    let row = sqlx::query_as::<_, OutgoingRow>(
        "SELECT * FROM doc_outgoing WHERE id = ? AND deleted_at IS NULL",
    )
    .bind(id)
    .fetch_optional(&st.pool)
    .await?
    .ok_or_else(|| AppError::NotFound(format!("发文 {id} 不存在")))?;
    Ok(ApiResponse::ok(row))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OutgoingReq {
    pub doc_no: Option<String>,
    pub title: String,
    pub category: Option<String>,
    pub urgency: Option<String>,
    pub content: Option<String>,
    pub dept_name: Option<String>,
    pub remark: Option<String>,
}

/// 文号自动生成：天行发〔2026〕NNN号（NNN = 现有发文数 + 1）。
async fn gen_doc_no(pool: &DbPool) -> AppResult<String> {
    let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM doc_outgoing")
        .fetch_one(pool)
        .await?;
    Ok(format!("天行发〔2026〕{:03}号", n + 1))
}

async fn create_outgoing(
    State(st): State<DocState>,
    u: AuthUser,
    Json(req): Json<OutgoingReq>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    oa_org::ensure_perm(&st.pool, u.user_id, "doc.outgoing.write").await?;
    if req.title.trim().is_empty() {
        return Err(AppError::BadRequest("公文标题必填".into()));
    }
    let doc_no = match req.doc_no.filter(|s| !s.trim().is_empty()) {
        Some(s) => s,
        None => gen_doc_no(&st.pool).await?,
    };
    let id = oa_infra::insert_returning_id!(
        &st.pool,
        "INSERT INTO doc_outgoing
            (doc_no, title, category, urgency, content, status, drafter_id, drafter_name, dept_name, remark, created_by, updated_by)
         VALUES (?, ?, ?, ?, ?, 'draft', ?, ?, ?, ?, ?, ?)",
        &doc_no,
        &req.title,
        &req.category,
        req.urgency.as_deref().unwrap_or("normal"),
        &req.content,
        u.user_id,
        &u.username,
        &req.dept_name,
        &req.remark,
        u.user_id,
        u.user_id,
    )?;
    Ok(ApiResponse::ok(
        serde_json::json!({ "id": id, "docNo": doc_no }),
    ))
}

async fn update_outgoing(
    State(st): State<DocState>,
    u: AuthUser,
    Path(id): Path<i64>,
    Json(req): Json<OutgoingReq>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    oa_org::ensure_perm(&st.pool, u.user_id, "doc.outgoing.write").await?;
    let n = sqlx::query(
        &format!("UPDATE doc_outgoing SET title = ?, category = ?, urgency = ?, content = ?, dept_name = ?, remark = ?,
            updated_by = ?, updated_at = {now}
         WHERE id = ? AND deleted_at IS NULL", now = oa_infra::dialect::NOW),
    )
    .bind(&req.title)
    .bind(&req.category)
    .bind(req.urgency.as_deref().unwrap_or("normal"))
    .bind(&req.content)
    .bind(&req.dept_name)
    .bind(&req.remark)
    .bind(u.user_id)
    .bind(id)
    .execute(&st.pool)
    .await?
    .rows_affected();
    if n == 0 {
        return Err(AppError::NotFound(format!("发文 {id} 不存在")));
    }
    Ok(ApiResponse::ok(serde_json::json!({ "ok": true })))
}

/// 签发：status → issued + 记录签发日期。
async fn issue_outgoing(
    State(st): State<DocState>,
    u: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    oa_org::ensure_perm(&st.pool, u.user_id, "doc.outgoing.issue").await?;
    let n = sqlx::query(&format!(
        "UPDATE doc_outgoing SET status = 'issued', issued_date = {today},
            updated_by = ?, updated_at = {now}
         WHERE id = ? AND deleted_at IS NULL",
        now = oa_infra::dialect::NOW,
        today = oa_infra::dialect::TODAY
    ))
    .bind(u.user_id)
    .bind(id)
    .execute(&st.pool)
    .await?
    .rows_affected();
    if n == 0 {
        return Err(AppError::NotFound(format!("发文 {id} 不存在")));
    }
    Ok(ApiResponse::ok(
        serde_json::json!({ "ok": true, "status": "issued" }),
    ))
}

/// 提交审批（高级流程节点）：草稿发文送 outgoing-doc 审批流（前端起实例并带 docId），
/// 此处仅将台账状态置 reviewing(送审/核稿中)。审批通过后由 outbox 按 docId 回写 issued。
async fn submit_outgoing(
    State(st): State<DocState>,
    u: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    oa_org::ensure_perm(&st.pool, u.user_id, "doc.outgoing.write").await?;
    let n = sqlx::query(&format!(
        "UPDATE doc_outgoing SET status = 'reviewing', updated_by = ?, updated_at = {now}
         WHERE id = ? AND deleted_at IS NULL AND status = 'draft'",
        now = oa_infra::dialect::NOW
    ))
    .bind(u.user_id)
    .bind(id)
    .execute(&st.pool)
    .await?
    .rows_affected();
    if n == 0 {
        return Err(AppError::Business("仅草稿状态可提交审批".into()));
    }
    // 不写 doc_flow_log（该表 doc_type 固定 incoming，且审批轨迹由 Flowable 实例历史追溯）。
    Ok(ApiResponse::ok(
        serde_json::json!({ "ok": true, "status": "reviewing" }),
    ))
}

async fn delete_outgoing(
    State(st): State<DocState>,
    u: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    oa_org::ensure_perm(&st.pool, u.user_id, "doc.outgoing.write").await?;
    let n = sqlx::query(&format!(
        "UPDATE doc_outgoing SET deleted_at = {now}, updated_by = ?
         WHERE id = ? AND deleted_at IS NULL",
        now = oa_infra::dialect::NOW
    ))
    .bind(u.user_id)
    .bind(id)
    .execute(&st.pool)
    .await?
    .rows_affected();
    if n == 0 {
        return Err(AppError::NotFound(format!("发文 {id} 不存在")));
    }
    Ok(ApiResponse::ok(serde_json::json!({ "ok": true })))
}

// ───────── 收文 ─────────

#[derive(Debug, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct IncomingRow {
    pub id: i64,
    pub doc_no: Option<String>,
    pub title: String,
    pub source: Option<String>,
    pub urgency: String,
    pub received_date: Option<String>,
    pub handler_id: Option<i64>,
    pub handler_name: Option<String>,
    pub status: String,
    pub due_date: Option<String>,
    pub remark: Option<String>,
    #[sqlx(default)]
    pub category: Option<String>,
    #[sqlx(default)]
    pub dept_name: Option<String>,
    #[sqlx(default)]
    pub assignee_name: Option<String>,
    #[sqlx(default)]
    pub assign_opinion: Option<String>,
    #[sqlx(default)]
    pub reviewer_name: Option<String>,
    #[sqlx(default)]
    pub review_opinion: Option<String>,
    #[sqlx(default)]
    pub supervisor_name: Option<String>,
    #[sqlx(default)]
    pub progress: i64,
    #[sqlx(default)]
    pub archived_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    #[serde(skip_serializing)]
    pub deleted_at: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IncomingReq {
    pub doc_no: Option<String>,
    pub title: String,
    pub source: Option<String>,
    pub urgency: Option<String>,
    pub received_date: Option<String>,
    pub handler_id: Option<i64>,
    pub handler_name: Option<String>,
    pub due_date: Option<String>,
    pub remark: Option<String>,
    pub category: Option<String>,
    pub dept_name: Option<String>,
    pub supervisor_name: Option<String>,
}

async fn list_incoming(
    State(st): State<DocState>,
    u: AuthUser,
) -> AppResult<ApiResponse<Vec<IncomingRow>>> {
    // 数据范围注入（item13/F）：本人=登记人(created_by)；公文无 dept_id，部门档回退本人。
    let mut cond = String::from(" WHERE deleted_at IS NULL");
    if let Some(ew) = oa_org::scope_where_for(
        &st.pool,
        u.user_id,
        &oa_common::data_scope::ScopeCols {
            id_col: "created_by",
            dept_col: None,
            company_col: None,
        },
    )
    .await?
    {
        cond.push_str(&ew);
    }
    let rows = sqlx::query_as::<_, IncomingRow>(&format!(
        "SELECT * FROM doc_incoming{cond} ORDER BY id DESC LIMIT 500"
    ))
    .fetch_all(&st.pool)
    .await?;
    Ok(ApiResponse::ok(rows))
}

/// 督办：未办结（registered / handling）的收文，按截止日期排序。
async fn pending_incoming(
    State(st): State<DocState>,
    _u: AuthUser,
) -> AppResult<ApiResponse<Vec<IncomingRow>>> {
    let rows = sqlx::query_as::<_, IncomingRow>(
        "SELECT * FROM doc_incoming WHERE deleted_at IS NULL AND status IN ('registered','handling')
         ORDER BY due_date",
    )
    .fetch_all(&st.pool)
    .await?;
    Ok(ApiResponse::ok(rows))
}

async fn create_incoming(
    State(st): State<DocState>,
    u: AuthUser,
    Json(req): Json<IncomingReq>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    oa_org::ensure_perm(&st.pool, u.user_id, "doc.incoming.write").await?;
    if req.title.trim().is_empty() {
        return Err(AppError::BadRequest("来文标题必填".into()));
    }
    let id = oa_infra::insert_returning_id!(
        &st.pool,
        "INSERT INTO doc_incoming
            (doc_no, title, source, urgency, received_date, handler_id, handler_name, status, due_date, remark,
             category, dept_name, supervisor_name, created_by, updated_by)
         VALUES (?, ?, ?, ?, ?, ?, ?, 'registered', ?, ?, ?, ?, ?, ?, ?)",
        &req.doc_no,
        &req.title,
        &req.source,
        req.urgency.as_deref().unwrap_or("normal"),
        &req.received_date,
        req.handler_id,
        &req.handler_name,
        &req.due_date,
        &req.remark,
        &req.category,
        &req.dept_name,
        &req.supervisor_name,
        u.user_id,
        u.user_id,
    )?;
    log_doc_flow(&st.pool, id, "register", u.user_id, &u.username, None).await?;
    Ok(ApiResponse::ok(serde_json::json!({ "id": id })))
}

async fn update_incoming(
    State(st): State<DocState>,
    u: AuthUser,
    Path(id): Path<i64>,
    Json(req): Json<IncomingReq>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    oa_org::ensure_perm(&st.pool, u.user_id, "doc.incoming.write").await?;
    let n = sqlx::query(
        &format!("UPDATE doc_incoming SET title = ?, source = ?, urgency = ?, received_date = ?, handler_name = ?, due_date = ?, remark = ?,
            updated_by = ?, updated_at = {now}
         WHERE id = ? AND deleted_at IS NULL", now = oa_infra::dialect::NOW),
    )
    .bind(&req.title)
    .bind(&req.source)
    .bind(req.urgency.as_deref().unwrap_or("normal"))
    .bind(&req.received_date)
    .bind(&req.handler_name)
    .bind(&req.due_date)
    .bind(&req.remark)
    .bind(u.user_id)
    .bind(id)
    .execute(&st.pool)
    .await?
    .rows_affected();
    if n == 0 {
        return Err(AppError::NotFound(format!("收文 {id} 不存在")));
    }
    Ok(ApiResponse::ok(serde_json::json!({ "ok": true })))
}

/// 写一条公文流转日志（追溯，item12）。
async fn log_doc_flow(
    pool: &DbPool,
    doc_id: i64,
    action: &str,
    operator_id: i64,
    operator_name: &str,
    opinion: Option<&str>,
) -> AppResult<()> {
    sqlx::query(
        "INSERT INTO doc_flow_log(doc_id, doc_type, action, operator_id, operator_name, opinion)
         VALUES (?, 'incoming', ?, ?, ?, ?)",
    )
    .bind(doc_id)
    .bind(action)
    .bind(operator_id)
    .bind(operator_name)
    .bind(opinion)
    .execute(pool)
    .await?;
    Ok(())
}

/// 办结即自动归档（item13）：status → archived + 记 archived_at + 流转日志。
async fn complete_incoming(
    State(st): State<DocState>,
    u: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    oa_org::ensure_perm(&st.pool, u.user_id, "doc.incoming.complete").await?;
    let n = sqlx::query(&format!(
        "UPDATE doc_incoming SET status = 'archived', archived_at = {now}, updated_by = ?, updated_at = {now}
         WHERE id = ? AND deleted_at IS NULL",
        now = oa_infra::dialect::NOW
    ))
    .bind(u.user_id)
    .bind(id)
    .execute(&st.pool)
    .await?
    .rows_affected();
    if n == 0 {
        return Err(AppError::NotFound(format!("收文 {id} 不存在")));
    }
    log_doc_flow(&st.pool, id, "archive", u.user_id, &u.username, None).await?;
    Ok(ApiResponse::ok(
        serde_json::json!({ "ok": true, "status": "archived" }),
    ))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HandleReq {
    pub name: Option<String>,
    pub opinion: Option<String>,
}

/// 拟办（item12）：设拟办人/意见 + status→handling + 流转日志。
async fn assign_incoming(
    State(st): State<DocState>,
    u: AuthUser,
    Path(id): Path<i64>,
    Json(req): Json<HandleReq>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    oa_org::ensure_perm(&st.pool, u.user_id, "doc.incoming.handle").await?;
    let name = req.name.clone().unwrap_or_else(|| u.username.clone());
    let n = sqlx::query(&format!(
        "UPDATE doc_incoming SET assignee_name = ?, assign_opinion = ?, status = 'handling',
            updated_by = ?, updated_at = {now}
         WHERE id = ? AND deleted_at IS NULL",
        now = oa_infra::dialect::NOW
    ))
    .bind(&name)
    .bind(&req.opinion)
    .bind(u.user_id)
    .bind(id)
    .execute(&st.pool)
    .await?
    .rows_affected();
    if n == 0 {
        return Err(AppError::NotFound(format!("收文 {id} 不存在")));
    }
    log_doc_flow(
        &st.pool,
        id,
        "assign",
        u.user_id,
        &u.username,
        req.opinion.as_deref(),
    )
    .await?;
    Ok(ApiResponse::ok(serde_json::json!({ "ok": true })))
}

/// 批阅（item12）：设批阅人/意见 + 流转日志。
async fn review_incoming(
    State(st): State<DocState>,
    u: AuthUser,
    Path(id): Path<i64>,
    Json(req): Json<HandleReq>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    oa_org::ensure_perm(&st.pool, u.user_id, "doc.incoming.handle").await?;
    let name = req.name.clone().unwrap_or_else(|| u.username.clone());
    let n = sqlx::query(&format!(
        "UPDATE doc_incoming SET reviewer_name = ?, review_opinion = ?, updated_by = ?, updated_at = {now}
         WHERE id = ? AND deleted_at IS NULL",
        now = oa_infra::dialect::NOW
    ))
    .bind(&name)
    .bind(&req.opinion)
    .bind(u.user_id)
    .bind(id)
    .execute(&st.pool)
    .await?
    .rows_affected();
    if n == 0 {
        return Err(AppError::NotFound(format!("收文 {id} 不存在")));
    }
    log_doc_flow(
        &st.pool,
        id,
        "review",
        u.user_id,
        &u.username,
        req.opinion.as_deref(),
    )
    .await?;
    Ok(ApiResponse::ok(serde_json::json!({ "ok": true })))
}

// ── 督办指派 / 进度 / 催办（P3-E3 / item7）──

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SuperviseReq {
    pub supervisor_name: Option<String>,
    pub due_date: Option<String>,
}

/// 督办指派：设/改督办人 + 督办截止日期 + 流转日志。
async fn supervise_incoming(
    State(st): State<DocState>,
    u: AuthUser,
    Path(id): Path<i64>,
    Json(req): Json<SuperviseReq>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    oa_org::ensure_perm(&st.pool, u.user_id, "doc.incoming.handle").await?;
    let n = sqlx::query(&format!(
        "UPDATE doc_incoming SET supervisor_name = ?, due_date = ?, updated_by = ?, updated_at = {now}
         WHERE id = ? AND deleted_at IS NULL",
        now = oa_infra::dialect::NOW
    ))
    .bind(&req.supervisor_name)
    .bind(&req.due_date)
    .bind(u.user_id)
    .bind(id)
    .execute(&st.pool)
    .await?
    .rows_affected();
    if n == 0 {
        return Err(AppError::NotFound(format!("收文 {id} 不存在")));
    }
    log_doc_flow(&st.pool, id, "supervise", u.user_id, &u.username, None).await?;
    Ok(ApiResponse::ok(serde_json::json!({ "ok": true })))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DocProgressReq {
    pub progress: i64,
}

/// 办理进度更新：progress(0-100)，达 100 自动办结(done)。
async fn progress_incoming(
    State(st): State<DocState>,
    u: AuthUser,
    Path(id): Path<i64>,
    Json(req): Json<DocProgressReq>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    oa_org::ensure_perm(&st.pool, u.user_id, "doc.incoming.handle").await?;
    let p = req.progress.clamp(0, 100);
    // 100 → done；>0 → handling；保持已 archived 不被回退。
    let n = sqlx::query(&format!(
        "UPDATE doc_incoming SET progress = ?,
            status = CASE WHEN status = 'archived' THEN status
                          WHEN ? >= 100 THEN 'done'
                          WHEN ? > 0 THEN 'handling' ELSE status END,
            updated_by = ?, updated_at = {now}
         WHERE id = ? AND deleted_at IS NULL",
        now = oa_infra::dialect::NOW
    ))
    .bind(p)
    .bind(p)
    .bind(p)
    .bind(u.user_id)
    .bind(id)
    .execute(&st.pool)
    .await?
    .rows_affected();
    if n == 0 {
        return Err(AppError::NotFound(format!("收文 {id} 不存在")));
    }
    Ok(ApiResponse::ok(serde_json::json!({ "ok": true })))
}

/// 督办催办：给承办人发一条站内通知提醒尽快办理（逾期提醒，按收文+日期去重）。
async fn urge_incoming(
    State(st): State<DocState>,
    u: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    oa_org::ensure_perm(&st.pool, u.user_id, "doc.incoming.handle").await?;
    let doc = sqlx::query_as::<_, IncomingRow>(
        "SELECT * FROM doc_incoming WHERE id = ? AND deleted_at IS NULL",
    )
    .bind(id)
    .fetch_optional(&st.pool)
    .await?
    .ok_or_else(|| AppError::NotFound(format!("收文 {id} 不存在")))?;
    // 优先提醒承办人(handler_id);未指定则回退提醒登记人(created_by),确保催办必达真实用户。
    let target: Option<i64> = match doc.handler_id {
        Some(h) => Some(h),
        None => sqlx::query_scalar("SELECT created_by FROM doc_incoming WHERE id = ?")
            .bind(id)
            .fetch_optional(&st.pool)
            .await?
            .flatten(),
    };
    let Some(handler) = target else {
        return Err(AppError::Business("该收文无可提醒的承办人/登记人".into()));
    };
    // 按 收文+催办者 去重，避免重复催办刷屏。
    let dedup = format!("doc-urge:{}:{}", id, u.user_id);
    let title = format!("公文督办：请尽快办理《{}》", doc.title);
    let content = doc.due_date.map(|d| format!("督办截止：{d}"));
    sqlx::query(&format!(
        "{ii} sys_notification (user_id, type, title, content, link, is_read, dedup_key)
         VALUES (?, 'doc', ?, ?, '/doc/documents', 0, ?)",
        ii = oa_infra::dialect::INSERT_OR_IGNORE_INTO
    ))
    .bind(handler)
    .bind(&title)
    .bind(content.as_deref())
    .bind(&dedup)
    .execute(&st.pool)
    .await?;
    log_doc_flow(&st.pool, id, "urge", u.user_id, &u.username, None).await?;
    Ok(ApiResponse::ok(serde_json::json!({ "ok": true })))
}

#[derive(Debug, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct FlowLogRow {
    pub id: i64,
    pub action: String,
    pub operator_name: Option<String>,
    pub opinion: Option<String>,
    pub acted_at: String,
}

/// 流转记录追溯（item12）。
async fn incoming_flow_log(
    State(st): State<DocState>,
    _u: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<ApiResponse<Vec<FlowLogRow>>> {
    let rows = sqlx::query_as::<_, FlowLogRow>(
        "SELECT id, action, operator_name, opinion, acted_at
         FROM doc_flow_log WHERE doc_type = 'incoming' AND doc_id = ? ORDER BY id",
    )
    .bind(id)
    .fetch_all(&st.pool)
    .await?;
    Ok(ApiResponse::ok(rows))
}

/// 督办逾期（item14）：未办结(registered/handling) 且 due_date < 今天。
async fn overdue_incoming(
    State(st): State<DocState>,
    _u: AuthUser,
) -> AppResult<ApiResponse<serde_json::Value>> {
    let rows = sqlx::query_as::<_, IncomingRow>(&format!(
        "SELECT * FROM doc_incoming
         WHERE deleted_at IS NULL AND status IN ('registered','handling')
           AND due_date IS NOT NULL AND due_date < {today}
         ORDER BY due_date",
        today = oa_infra::dialect::TODAY
    ))
    .fetch_all(&st.pool)
    .await?;
    let count = rows.len();
    Ok(ApiResponse::ok(
        serde_json::json!({ "count": count, "items": rows }),
    ))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveQuery {
    pub year: Option<String>,
    pub category: Option<String>,
    pub dept_name: Option<String>,
}

/// 归档台账检索（item13）：按年份(received_date 前缀)/类型/部门。
async fn archive_search(
    State(st): State<DocState>,
    u: AuthUser,
    axum::extract::Query(q): axum::extract::Query<ArchiveQuery>,
) -> AppResult<ApiResponse<Vec<IncomingRow>>> {
    let mut cond = String::from(" WHERE deleted_at IS NULL AND status = 'archived'");
    // 数据范围注入（item13/F）：归档台账按登记人(created_by)本人维度过滤；超管/全部不限制。
    if let Some(ew) = oa_org::scope_where_for(
        &st.pool,
        u.user_id,
        &oa_common::data_scope::ScopeCols {
            id_col: "created_by",
            dept_col: None,
            company_col: None,
        },
    )
    .await?
    {
        cond.push_str(&ew);
    }
    let mut binds: Vec<String> = vec![];
    if let Some(c) = q.category.as_ref().filter(|s| !s.is_empty()) {
        cond.push_str(" AND category = ?");
        binds.push(c.clone());
    }
    if let Some(d) = q.dept_name.as_ref().filter(|s| !s.is_empty()) {
        cond.push_str(" AND dept_name = ?");
        binds.push(d.clone());
    }
    if let Some(y) = q.year.as_ref().filter(|s| !s.is_empty()) {
        cond.push_str(" AND received_date LIKE ?");
        binds.push(format!("{y}%"));
    }
    let sql = format!("SELECT * FROM doc_incoming{cond} ORDER BY id DESC LIMIT 1000");
    let mut query = sqlx::query_as::<_, IncomingRow>(&sql);
    for b in &binds {
        query = query.bind(b);
    }
    Ok(ApiResponse::ok(query.fetch_all(&st.pool).await?))
}

/// 归档台账导出 CSV（item13），UTF-8 BOM 防 Excel 乱码。
async fn archive_export(
    State(st): State<DocState>,
    _u: AuthUser,
) -> AppResult<axum::response::Response> {
    let rows = sqlx::query_as::<_, IncomingRow>(
        "SELECT * FROM doc_incoming WHERE deleted_at IS NULL AND status = 'archived' ORDER BY id DESC",
    )
    .fetch_all(&st.pool)
    .await?;
    let mut csv = String::from("\u{feff}文号,标题,来源,类型,部门,收文日期,归档时间\n");
    for r in &rows {
        let esc = |s: &Option<String>| s.clone().unwrap_or_default().replace(',', "，");
        csv.push_str(&format!(
            "{},{},{},{},{},{},{}\n",
            esc(&r.doc_no),
            r.title.replace(',', "，"),
            esc(&r.source),
            esc(&r.category),
            esc(&r.dept_name),
            esc(&r.received_date),
            esc(&r.archived_at),
        ));
    }
    axum::response::Response::builder()
        .header("Content-Type", "text/csv; charset=utf-8")
        .header(
            "Content-Disposition",
            "attachment; filename=\"doc-archive.csv\"",
        )
        .body(axum::body::Body::from(csv))
        .map_err(|e| AppError::Internal(format!("构造CSV响应失败: {e}")))
}

async fn delete_incoming(
    State(st): State<DocState>,
    u: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    oa_org::ensure_perm(&st.pool, u.user_id, "doc.incoming.write").await?;
    let n = sqlx::query(&format!(
        "UPDATE doc_incoming SET deleted_at = {now}, updated_by = ?
         WHERE id = ? AND deleted_at IS NULL",
        now = oa_infra::dialect::NOW
    ))
    .bind(u.user_id)
    .bind(id)
    .execute(&st.pool)
    .await?
    .rows_affected();
    if n == 0 {
        return Err(AppError::NotFound(format!("收文 {id} 不存在")));
    }
    Ok(ApiResponse::ok(serde_json::json!({ "ok": true })))
}

// ───────── 统计 ─────────

async fn doc_stats(
    State(st): State<DocState>,
    _u: AuthUser,
) -> AppResult<ApiResponse<serde_json::Value>> {
    let out_total: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM doc_outgoing WHERE deleted_at IS NULL")
            .fetch_one(&st.pool)
            .await?;
    let issued: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM doc_outgoing WHERE deleted_at IS NULL AND status = 'issued'",
    )
    .fetch_one(&st.pool)
    .await?;
    let in_total: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM doc_incoming WHERE deleted_at IS NULL")
            .fetch_one(&st.pool)
            .await?;
    let pending: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM doc_incoming WHERE deleted_at IS NULL AND status IN ('registered','handling')",
    )
    .fetch_one(&st.pool)
    .await?;
    Ok(ApiResponse::ok(serde_json::json!({
        "outgoingTotal": out_total,
        "issued": issued,
        "incomingTotal": in_total,
        "pending": pending,
    })))
}
