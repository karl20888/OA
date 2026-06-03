//! 流程草稿（`flow_definition_draft`）+ 表单 Schema（`flow_form_schema`）CRUD
//!
//! - 草稿存 BPMN XML + 可选表单 schema JSON
//! - 发布动作：调 Java `/deployments` 部署 → 状态置 1 + version_hint 回填
//! - 表单 schema 按 form_key 多版本（is_active 唯一）
use axum::{
    extract::{Path, Query, State},
    http::HeaderMap,
    routing::{get, put},
    Json, Router,
};
use oa_auth::AuthUser;
use oa_common::{ApiResponse, AppError, AppResult};
use oa_infra::DbPool;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sqlx::FromRow;

use crate::FlowClient;

#[derive(Clone)]
pub struct DraftState {
    pub pool: DbPool,
    pub client: FlowClient,
}

pub fn draft_router(state: DraftState) -> Router {
    Router::new()
        // 草稿
        .route("/drafts", get(list_drafts).post(create_draft))
        .route(
            "/drafts/:id",
            put(update_draft).delete(delete_draft).get(get_draft),
        )
        .route("/drafts/:id/publish", axum::routing::post(publish_draft))
        // 表单 schema
        .route("/forms", get(list_forms).post(create_form))
        .route(
            "/forms/:id",
            put(update_form).delete(delete_form).get(get_form),
        )
        .route("/forms/active/:key", get(get_active_form))
        .with_state(state)
}

// ─── 草稿 entity ───

#[derive(Debug, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct DraftRow {
    pub id: i64,
    pub process_key: String,
    pub name: String,
    pub category: String,
    pub bpmn_xml: String,
    pub form_schema_json: Option<String>,
    pub wizard_model: Option<String>,
    pub status: i32,
    pub version_hint: i32,
    pub remark: Option<String>,
    pub created_by: Option<i64>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct DraftSummary {
    pub id: i64,
    pub process_key: String,
    pub name: String,
    pub category: String,
    pub status: i32,
    pub version_hint: i32,
    pub remark: Option<String>,
    pub created_by: Option<i64>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateDraftReq {
    pub process_key: String,
    pub name: String,
    #[serde(default = "default_category")]
    pub category: String,
    pub bpmn_xml: String,
    pub form_schema_json: Option<String>,
    pub wizard_model: Option<String>,
    pub remark: Option<String>,
}

fn default_category() -> String {
    "biz".into()
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateDraftReq {
    pub name: Option<String>,
    pub category: Option<String>,
    pub bpmn_xml: Option<String>,
    pub form_schema_json: Option<String>,
    pub wizard_model: Option<String>,
    pub remark: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DraftListQuery {
    pub process_key: Option<String>,
    pub status: Option<i32>,
}

// ─── 草稿 handlers ───

async fn list_drafts(
    State(st): State<DraftState>,
    _u: AuthUser,
    Query(q): Query<DraftListQuery>,
) -> AppResult<ApiResponse<Vec<DraftSummary>>> {
    let rows = match (q.process_key.as_deref(), q.status) {
        (Some(k), Some(s)) => sqlx::query_as::<_, DraftSummary>(
            "SELECT id, process_key, name, category, status, version_hint, remark, created_by, created_at, updated_at
             FROM flow_definition_draft
             WHERE process_key = ? AND status = ? AND deleted_at IS NULL
             ORDER BY updated_at DESC",
        ).bind(k).bind(s).fetch_all(&st.pool).await?,
        (Some(k), None) => sqlx::query_as::<_, DraftSummary>(
            "SELECT id, process_key, name, category, status, version_hint, remark, created_by, created_at, updated_at
             FROM flow_definition_draft
             WHERE process_key = ? AND deleted_at IS NULL
             ORDER BY updated_at DESC",
        ).bind(k).fetch_all(&st.pool).await?,
        (None, Some(s)) => sqlx::query_as::<_, DraftSummary>(
            "SELECT id, process_key, name, category, status, version_hint, remark, created_by, created_at, updated_at
             FROM flow_definition_draft
             WHERE status = ? AND deleted_at IS NULL
             ORDER BY updated_at DESC",
        ).bind(s).fetch_all(&st.pool).await?,
        (None, None) => sqlx::query_as::<_, DraftSummary>(
            "SELECT id, process_key, name, category, status, version_hint, remark, created_by, created_at, updated_at
             FROM flow_definition_draft
             WHERE deleted_at IS NULL
             ORDER BY updated_at DESC",
        ).fetch_all(&st.pool).await?,
    };
    Ok(ApiResponse::ok(rows))
}

async fn get_draft(
    State(st): State<DraftState>,
    _u: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<ApiResponse<DraftRow>> {
    let row: Option<DraftRow> = sqlx::query_as(
        "SELECT id, process_key, name, category, bpmn_xml, form_schema_json,
                wizard_model, status, version_hint, remark, created_by, created_at, updated_at
         FROM flow_definition_draft WHERE id = ? AND deleted_at IS NULL",
    )
    .bind(id)
    .fetch_optional(&st.pool)
    .await?;
    let row = row.ok_or_else(|| AppError::NotFound(format!("草稿不存在 id={id}")))?;
    Ok(ApiResponse::ok(row))
}

async fn create_draft(
    State(st): State<DraftState>,
    AuthUser { user_id, .. }: AuthUser,
    Json(req): Json<CreateDraftReq>,
) -> AppResult<ApiResponse<i64>> {
    if req.process_key.is_empty() || req.bpmn_xml.is_empty() {
        return Err(AppError::BadRequest("processKey 与 bpmnXml 必填".into()));
    }
    let id: i64 = oa_infra::insert_returning_id!(
        &st.pool,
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
    )?;
    Ok(ApiResponse::ok(id))
}

async fn update_draft(
    State(st): State<DraftState>,
    _u: AuthUser,
    Path(id): Path<i64>,
    Json(req): Json<UpdateDraftReq>,
) -> AppResult<ApiResponse<bool>> {
    sqlx::query(&format!(
        "UPDATE flow_definition_draft
         SET name             = COALESCE(?, name),
             category         = COALESCE(?, category),
             bpmn_xml         = COALESCE(?, bpmn_xml),
             form_schema_json = COALESCE(?, form_schema_json),
             wizard_model     = COALESCE(?, wizard_model),
             remark           = COALESCE(?, remark),
             updated_at       = {now}
         WHERE id = ? AND deleted_at IS NULL",
        now = oa_infra::dialect::NOW
    ))
    .bind(req.name)
    .bind(req.category)
    .bind(req.bpmn_xml)
    .bind(req.form_schema_json)
    .bind(req.wizard_model)
    .bind(req.remark)
    .bind(id)
    .execute(&st.pool)
    .await?;
    Ok(ApiResponse::ok(true))
}

async fn delete_draft(
    State(st): State<DraftState>,
    _u: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<ApiResponse<bool>> {
    sqlx::query(&format!(
        "UPDATE flow_definition_draft
         SET deleted_at = {now}, updated_at = {now}
         WHERE id = ?",
        now = oa_infra::dialect::NOW
    ))
    .bind(id)
    .execute(&st.pool)
    .await?;
    Ok(ApiResponse::ok(true))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PublishReq {
    /// 是否同时把表单 schema upsert 到 flow_form_schema
    #[serde(default)]
    save_form_schema: bool,
    /// 表单 schema 的 form_key（默认与 process_key 相同）
    form_key: Option<String>,
}

async fn publish_draft(
    State(st): State<DraftState>,
    _u: AuthUser,
    headers: HeaderMap,
    Path(id): Path<i64>,
    Json(req): Json<PublishReq>,
) -> AppResult<ApiResponse<Value>> {
    let draft: Option<DraftRow> = sqlx::query_as(
        "SELECT id, process_key, name, category, bpmn_xml, form_schema_json,
                wizard_model, status, version_hint, remark, created_by, created_at, updated_at
         FROM flow_definition_draft WHERE id = ? AND deleted_at IS NULL",
    )
    .bind(id)
    .fetch_optional(&st.pool)
    .await?;
    let draft = draft.ok_or_else(|| AppError::NotFound(format!("草稿不存在 id={id}")))?;

    // 调 Java 部署
    let auth = headers
        .get(reqwest::header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .map(|s| s.to_string());
    let deploy_resp = st
        .client
        .post_deploy_bpmn(
            &draft.name,
            &draft.category,
            &draft.bpmn_xml,
            auth.as_deref(),
        )
        .await?;

    // 回填 version_hint（Java 返回 .version）
    let version_hint = deploy_resp
        .get("version")
        .and_then(|v| v.as_i64())
        .unwrap_or(0);
    sqlx::query(&format!(
        "UPDATE flow_definition_draft
         SET status = 1, version_hint = ?, updated_at = {now}
         WHERE id = ?",
        now = oa_infra::dialect::NOW
    ))
    .bind(version_hint as i32)
    .bind(id)
    .execute(&st.pool)
    .await?;

    // 可选：保存表单 schema 到 flow_form_schema
    if req.save_form_schema {
        if let Some(schema) = draft.form_schema_json.as_deref() {
            let form_key = req.form_key.unwrap_or_else(|| draft.process_key.clone());
            upsert_form_schema(&st.pool, &form_key, schema, draft.remark.as_deref()).await?;
        }
    }

    Ok(ApiResponse::ok(json!({
        "draftId": id,
        "deploy":  deploy_resp,
    })))
}

// ─── 表单 schema entity ───

#[derive(Debug, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct FormRow {
    pub id: i64,
    pub form_key: String,
    pub ver_no: i32,
    pub schema_json: String,
    pub is_active: i32,
    pub remark: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateFormReq {
    pub form_key: String,
    pub schema_json: String,
    pub remark: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateFormReq {
    pub schema_json: Option<String>,
    pub remark: Option<String>,
    pub is_active: Option<i32>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FormListQuery {
    pub form_key: Option<String>,
}

async fn list_forms(
    State(st): State<DraftState>,
    _u: AuthUser,
    Query(q): Query<FormListQuery>,
) -> AppResult<ApiResponse<Vec<FormRow>>> {
    let rows = match q.form_key.as_deref() {
        Some(k) => sqlx::query_as::<_, FormRow>(
            "SELECT id, form_key, ver_no, schema_json, is_active, remark, created_at, updated_at
             FROM flow_form_schema
             WHERE form_key = ? AND deleted_at IS NULL
             ORDER BY ver_no DESC",
        )
        .bind(k)
        .fetch_all(&st.pool)
        .await?,
        None => sqlx::query_as::<_, FormRow>(
            "SELECT id, form_key, ver_no, schema_json, is_active, remark, created_at, updated_at
             FROM flow_form_schema
             WHERE deleted_at IS NULL
             ORDER BY form_key, ver_no DESC",
        )
        .fetch_all(&st.pool)
        .await?,
    };
    Ok(ApiResponse::ok(rows))
}

async fn get_form(
    State(st): State<DraftState>,
    _u: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<ApiResponse<FormRow>> {
    let row: Option<FormRow> = sqlx::query_as(
        "SELECT id, form_key, ver_no, schema_json, is_active, remark, created_at, updated_at
         FROM flow_form_schema WHERE id = ? AND deleted_at IS NULL",
    )
    .bind(id)
    .fetch_optional(&st.pool)
    .await?;
    let row = row.ok_or_else(|| AppError::NotFound(format!("表单 schema 不存在 id={id}")))?;
    Ok(ApiResponse::ok(row))
}

async fn get_active_form(
    State(st): State<DraftState>,
    _u: AuthUser,
    Path(key): Path<String>,
) -> AppResult<ApiResponse<FormRow>> {
    let row: Option<FormRow> = sqlx::query_as(
        "SELECT id, form_key, ver_no, schema_json, is_active, remark, created_at, updated_at
         FROM flow_form_schema
         WHERE form_key = ? AND is_active = 1 AND deleted_at IS NULL
         ORDER BY ver_no DESC LIMIT 1",
    )
    .bind(&key)
    .fetch_optional(&st.pool)
    .await?;
    let row = row.ok_or_else(|| AppError::NotFound(format!("无有效表单 schema: {key}")))?;
    Ok(ApiResponse::ok(row))
}

async fn create_form(
    State(st): State<DraftState>,
    _u: AuthUser,
    Json(req): Json<CreateFormReq>,
) -> AppResult<ApiResponse<i64>> {
    let id = upsert_form_schema(
        &st.pool,
        &req.form_key,
        &req.schema_json,
        req.remark.as_deref(),
    )
    .await?;
    Ok(ApiResponse::ok(id))
}

async fn update_form(
    State(st): State<DraftState>,
    _u: AuthUser,
    Path(id): Path<i64>,
    Json(req): Json<UpdateFormReq>,
) -> AppResult<ApiResponse<bool>> {
    sqlx::query(&format!(
        "UPDATE flow_form_schema
         SET schema_json = COALESCE(?, schema_json),
             remark      = COALESCE(?, remark),
             is_active   = COALESCE(?, is_active),
             updated_at  = {now}
         WHERE id = ? AND deleted_at IS NULL",
        now = oa_infra::dialect::NOW
    ))
    .bind(req.schema_json)
    .bind(req.remark)
    .bind(req.is_active)
    .bind(id)
    .execute(&st.pool)
    .await?;
    Ok(ApiResponse::ok(true))
}

async fn delete_form(
    State(st): State<DraftState>,
    _u: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<ApiResponse<bool>> {
    sqlx::query(&format!(
        "UPDATE flow_form_schema
         SET deleted_at = {now}, updated_at = {now}
         WHERE id = ?",
        now = oa_infra::dialect::NOW
    ))
    .bind(id)
    .execute(&st.pool)
    .await?;
    Ok(ApiResponse::ok(true))
}

/// 插入新版本表单 schema：
/// - ver_no = 同 form_key 当前最大 + 1
/// - 把同 form_key 历史版本 is_active 置 0，新版本 is_active = 1
async fn upsert_form_schema(
    pool: &DbPool,
    form_key: &str,
    schema_json: &str,
    remark: Option<&str>,
) -> AppResult<i64> {
    // 注意：next_ver 必须看全表（含软删），否则 UNIQUE (form_key, ver_no) 会冲突
    let next_ver: i32 = sqlx::query_scalar(
        "SELECT COALESCE(MAX(ver_no), 0) + 1 FROM flow_form_schema WHERE form_key = ?",
    )
    .bind(form_key)
    .fetch_one(pool)
    .await?;

    sqlx::query("UPDATE flow_form_schema SET is_active = 0 WHERE form_key = ?")
        .bind(form_key)
        .execute(pool)
        .await?;

    let id: i64 = oa_infra::insert_returning_id!(
        pool,
        "INSERT INTO flow_form_schema(form_key, ver_no, schema_json, is_active, remark)
         VALUES (?, ?, ?, 1, ?)",
        form_key,
        next_ver,
        schema_json,
        remark,
    )?;
    Ok(id)
}
