//! P3-B 知识库：分类树 + 文档（引用 sys_attachment 的 file_id 下载）。
//!
//! 路由挂在 `/system` 前缀下（与 sysmgmt 同前缀），路由名 `/kb/...`。
//! 写端点经 `oa_org::ensure_perm("system.config.edit")` 守卫；读端点要求登录。
//! 运行期 SQL 走 `oa_infra::dialect` / `insert_returning_id!` 宏保双库兼容。
use axum::{
    extract::{Path, Query, State},
    routing::get,
    Json, Router,
};
use oa_auth::AuthUser;
use oa_common::{ApiResponse, AppError, AppResult};
use oa_infra::DbPool;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

/// 知识库写权限守卫码（与系统配置同级）。
const KB_PERM: &str = "system.config.edit";

// ───────────────────────── 行结构 ─────────────────────────

#[derive(Debug, Clone, FromRow)]
struct KbCategoryRow {
    id: i64,
    name: String,
    parent_id: Option<i64>,
    sort_no: i64,
    created_at: String,
}

#[derive(Debug, Clone, FromRow)]
struct KbDocumentRow {
    id: i64,
    title: String,
    category_id: Option<i64>,
    file_id: Option<i64>,
    summary: Option<String>,
    uploader_id: Option<i64>,
    uploader_name: Option<String>,
    visible_scope: String,
    download_perm: String,
    created_at: String,
}

// ───────────────────────── DTO ─────────────────────────

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KbCategoryDTO {
    pub id: String,
    pub name: String,
    pub parent_id: Option<String>,
    pub sort_no: i64,
    pub created_at: String,
}

impl From<KbCategoryRow> for KbCategoryDTO {
    fn from(r: KbCategoryRow) -> Self {
        Self {
            id: r.id.to_string(),
            name: r.name,
            parent_id: r.parent_id.map(|v| v.to_string()),
            sort_no: r.sort_no,
            created_at: r.created_at,
        }
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KbDocumentDTO {
    pub id: String,
    pub title: String,
    pub category_id: Option<String>,
    pub file_id: Option<String>,
    pub summary: Option<String>,
    pub uploader_id: Option<String>,
    pub uploader_name: Option<String>,
    pub visible_scope: String,
    pub download_perm: String,
    pub created_at: String,
}

impl From<KbDocumentRow> for KbDocumentDTO {
    fn from(r: KbDocumentRow) -> Self {
        Self {
            id: r.id.to_string(),
            title: r.title,
            category_id: r.category_id.map(|v| v.to_string()),
            file_id: r.file_id.map(|v| v.to_string()),
            summary: r.summary,
            uploader_id: r.uploader_id.map(|v| v.to_string()),
            uploader_name: r.uploader_name,
            visible_scope: r.visible_scope,
            download_perm: r.download_perm,
            created_at: r.created_at,
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CategoryReq {
    pub name: String,
    pub parent_id: Option<i64>,
    pub sort_no: Option<i64>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DocListQuery {
    pub category_id: Option<i64>,
    pub keyword: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DocCreateReq {
    pub title: String,
    pub category_id: Option<i64>,
    pub file_id: Option<i64>,
    pub summary: Option<String>,
    pub visible_scope: Option<String>,
    pub download_perm: Option<String>,
}

// ───────────────────────── Service ─────────────────────────

#[derive(Clone)]
pub struct KbService {
    pool: DbPool,
}

impl KbService {
    pub fn new(pool: DbPool) -> Self {
        Self { pool }
    }

    fn pool(&self) -> &DbPool {
        &self.pool
    }

    // ── 分类 ──

    async fn list_categories(&self) -> AppResult<Vec<KbCategoryRow>> {
        Ok(sqlx::query_as::<_, KbCategoryRow>(
            "SELECT id, name, parent_id, sort_no, created_at FROM kb_category \
             ORDER BY sort_no ASC, id ASC",
        )
        .fetch_all(&self.pool)
        .await?)
    }

    async fn find_category(&self, id: i64) -> AppResult<Option<KbCategoryRow>> {
        Ok(sqlx::query_as::<_, KbCategoryRow>(
            "SELECT id, name, parent_id, sort_no, created_at FROM kb_category WHERE id = ?",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?)
    }

    async fn create_category(&self, req: CategoryReq) -> AppResult<KbCategoryRow> {
        if req.name.trim().is_empty() {
            return Err(AppError::BadRequest("分类名称必填".into()));
        }
        let id = oa_infra::insert_returning_id!(
            &self.pool,
            "INSERT INTO kb_category(name, parent_id, sort_no) VALUES (?, ?, ?)",
            req.name.trim(),
            req.parent_id,
            req.sort_no.unwrap_or(0),
        )?;
        self.find_category(id)
            .await?
            .ok_or_else(|| AppError::Internal("分类创建后读取失败".into()))
    }

    async fn update_category(&self, id: i64, req: CategoryReq) -> AppResult<KbCategoryRow> {
        let n = sqlx::query(
            "UPDATE kb_category SET name = ?, parent_id = ?, sort_no = COALESCE(?, sort_no) \
             WHERE id = ?",
        )
        .bind(req.name.trim())
        .bind(req.parent_id)
        .bind(req.sort_no)
        .bind(id)
        .execute(&self.pool)
        .await?
        .rows_affected();
        if n == 0 {
            return Err(AppError::NotFound(format!("分类 {id} 不存在")));
        }
        self.find_category(id)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("分类 {id} 不存在")))
    }

    async fn delete_category(&self, id: i64) -> AppResult<()> {
        let n = sqlx::query("DELETE FROM kb_category WHERE id = ?")
            .bind(id)
            .execute(&self.pool)
            .await?
            .rows_affected();
        if n == 0 {
            return Err(AppError::NotFound(format!("分类 {id} 不存在")));
        }
        Ok(())
    }

    // ── 文档 ──

    async fn list_documents(&self, q: &DocListQuery) -> AppResult<Vec<KbDocumentRow>> {
        let mut sql = String::from(
            "SELECT id, title, category_id, file_id, summary, uploader_id, uploader_name, \
             visible_scope, download_perm, created_at FROM kb_document WHERE 1=1",
        );
        let mut binds: Vec<String> = vec![];
        if let Some(cid) = q.category_id {
            sql.push_str(&format!(" AND category_id = {cid}"));
        }
        if let Some(k) = q.keyword.as_deref().filter(|s| !s.is_empty()) {
            sql.push_str(" AND (title LIKE ? OR summary LIKE ?)");
            let like = format!("%{k}%");
            binds.push(like.clone());
            binds.push(like);
        }
        sql.push_str(" ORDER BY id DESC");
        let mut query = sqlx::query_as::<_, KbDocumentRow>(&sql);
        for b in &binds {
            query = query.bind(b);
        }
        Ok(query.fetch_all(&self.pool).await?)
    }

    async fn find_document(&self, id: i64) -> AppResult<Option<KbDocumentRow>> {
        Ok(sqlx::query_as::<_, KbDocumentRow>(
            "SELECT id, title, category_id, file_id, summary, uploader_id, uploader_name, \
             visible_scope, download_perm, created_at FROM kb_document WHERE id = ?",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?)
    }

    async fn create_document(
        &self,
        req: DocCreateReq,
        uploader_id: i64,
        uploader_name: &str,
    ) -> AppResult<KbDocumentRow> {
        if req.title.trim().is_empty() {
            return Err(AppError::BadRequest("标题必填".into()));
        }
        let visible = req.visible_scope.as_deref().unwrap_or("all");
        let download = req.download_perm.as_deref().unwrap_or("login");
        let id = oa_infra::insert_returning_id!(
            &self.pool,
            "INSERT INTO kb_document(title, category_id, file_id, summary, uploader_id, \
             uploader_name, visible_scope, download_perm) VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
            req.title.trim(),
            req.category_id,
            req.file_id,
            req.summary.as_deref(),
            uploader_id,
            uploader_name,
            visible,
            download,
        )?;
        self.find_document(id)
            .await?
            .ok_or_else(|| AppError::Internal("文档创建后读取失败".into()))
    }

    async fn delete_document(&self, id: i64) -> AppResult<()> {
        let n = sqlx::query("DELETE FROM kb_document WHERE id = ?")
            .bind(id)
            .execute(&self.pool)
            .await?
            .rows_affected();
        if n == 0 {
            return Err(AppError::NotFound(format!("文档 {id} 不存在")));
        }
        Ok(())
    }
}

// ───────────────────────── Router ─────────────────────────

pub fn kb_router(svc: KbService) -> Router {
    Router::new()
        .route("/kb/categories", get(list_categories).post(create_category))
        .route(
            "/kb/categories/:id",
            axum::routing::put(update_category).delete(delete_category),
        )
        .route("/kb/documents", get(list_documents).post(create_document))
        .route(
            "/kb/documents/:id",
            get(get_document).delete(delete_document),
        )
        .route("/kb/documents/:id/download", get(download_document))
        .with_state(svc)
}

// ── 分类 handler ──

async fn list_categories(
    State(svc): State<KbService>,
    _user: AuthUser,
) -> AppResult<ApiResponse<Vec<KbCategoryDTO>>> {
    let rows = svc.list_categories().await?;
    Ok(ApiResponse::ok(rows.into_iter().map(Into::into).collect()))
}

async fn create_category(
    State(svc): State<KbService>,
    user: AuthUser,
    Json(req): Json<CategoryReq>,
) -> AppResult<ApiResponse<KbCategoryDTO>> {
    oa_org::ensure_perm(svc.pool(), user.user_id, KB_PERM).await?;
    Ok(ApiResponse::ok(svc.create_category(req).await?.into()))
}

async fn update_category(
    State(svc): State<KbService>,
    user: AuthUser,
    Path(id): Path<i64>,
    Json(req): Json<CategoryReq>,
) -> AppResult<ApiResponse<KbCategoryDTO>> {
    oa_org::ensure_perm(svc.pool(), user.user_id, KB_PERM).await?;
    Ok(ApiResponse::ok(svc.update_category(id, req).await?.into()))
}

async fn delete_category(
    State(svc): State<KbService>,
    user: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    oa_org::ensure_perm(svc.pool(), user.user_id, KB_PERM).await?;
    svc.delete_category(id).await?;
    Ok(ApiResponse::ok(serde_json::json!({ "ok": true })))
}

// ── 文档 handler ──

async fn list_documents(
    State(svc): State<KbService>,
    _user: AuthUser,
    Query(q): Query<DocListQuery>,
) -> AppResult<ApiResponse<Vec<KbDocumentDTO>>> {
    let rows = svc.list_documents(&q).await?;
    Ok(ApiResponse::ok(rows.into_iter().map(Into::into).collect()))
}

async fn create_document(
    State(svc): State<KbService>,
    user: AuthUser,
    Json(req): Json<DocCreateReq>,
) -> AppResult<ApiResponse<KbDocumentDTO>> {
    oa_org::ensure_perm(svc.pool(), user.user_id, KB_PERM).await?;
    let name = resolve_user_name(svc.pool(), user.user_id, &user.username).await;
    Ok(ApiResponse::ok(
        svc.create_document(req, user.user_id, &name).await?.into(),
    ))
}

async fn get_document(
    State(svc): State<KbService>,
    _user: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<ApiResponse<KbDocumentDTO>> {
    let doc = svc
        .find_document(id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("文档 {id} 不存在")))?;
    Ok(ApiResponse::ok(doc.into()))
}

async fn delete_document(
    State(svc): State<KbService>,
    user: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    oa_org::ensure_perm(svc.pool(), user.user_id, KB_PERM).await?;
    svc.delete_document(id).await?;
    Ok(ApiResponse::ok(serde_json::json!({ "ok": true })))
}

/// 下载：校验 download_perm（login 要求登录、all 放行——但本端点统一要求登录通过
/// AuthUser，故 login/all 均放行），返回文档元信息含 fileId，由前端拼 /files 下载链接。
async fn download_document(
    State(svc): State<KbService>,
    _user: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<ApiResponse<KbDocumentDTO>> {
    let doc = svc
        .find_document(id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("文档 {id} 不存在")))?;
    if doc.file_id.is_none() {
        return Err(AppError::Business("该文档未附带文件".into()));
    }
    Ok(ApiResponse::ok(doc.into()))
}

/// 解析当前用户的展示名（real_name → nickname → username 兜底）。
async fn resolve_user_name(pool: &DbPool, user_id: i64, fallback: &str) -> String {
    let row: Option<(Option<String>, String)> =
        sqlx::query_as("SELECT real_name, nickname FROM sys_user WHERE id = ?")
            .bind(user_id)
            .fetch_optional(pool)
            .await
            .ok()
            .flatten();
    match row {
        Some((Some(rn), _)) if !rn.trim().is_empty() => rn,
        Some((_, nick)) if !nick.trim().is_empty() => nick,
        _ => fallback.to_string(),
    }
}
