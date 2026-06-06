//! P3-C 公告互动：公告发布 + 评论 + 点赞 + 已读 + 站内通知。
//!
//! 路由挂在 `/system` 前缀下（与 sysmgmt 同前缀），路由名 `/announcements/...`。
//! 写端点经 `oa_org::ensure_perm("system.config.edit")` 守卫；读/互动端点要求登录。
//! 发布后给可见范围用户写 `sys_notification`（复用 NotificationService.create，含 SSE 推送）。
//! 运行期 SQL 走 `oa_infra::dialect` / `insert_returning_id!` 宏保双库兼容。
use axum::{
    extract::{Path, Query, State},
    routing::{get, post},
    Json, Router,
};
use oa_auth::AuthUser;
use oa_common::{ApiResponse, AppError, AppResult};
use oa_infra::DbPool;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

use crate::notify::NotificationService;

/// 公告写权限守卫码。
const ANN_PERM: &str = "system.config.edit";

// ───────────────────────── 行结构 ─────────────────────────

#[derive(Debug, Clone, FromRow)]
struct AnnouncementRow {
    id: i64,
    title: String,
    content: Option<String>,
    category: Option<String>,
    author_id: Option<i64>,
    author_name: Option<String>,
    dept_id: Option<i64>,
    pinned: i64,
    publish_at: Option<String>,
    visible_scope: String,
    status: i64,
    view_count: i64,
    like_count: i64,
    comment_count: i64,
    created_at: String,
}

#[derive(Debug, Clone, FromRow)]
struct AnnounceCommentRow {
    id: i64,
    ann_id: i64,
    user_id: Option<i64>,
    user_name: Option<String>,
    content: String,
    created_at: String,
}

// ───────────────────────── DTO ─────────────────────────

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AnnouncementDTO {
    pub id: String,
    pub title: String,
    pub content: Option<String>,
    pub category: Option<String>,
    pub author_id: Option<String>,
    pub author_name: Option<String>,
    pub dept_id: Option<String>,
    pub pinned: bool,
    pub publish_at: Option<String>,
    pub visible_scope: String,
    pub status: i64,
    pub view_count: i64,
    pub like_count: i64,
    pub comment_count: i64,
    pub created_at: String,
    /// 仅详情接口返回：当前登录用户是否已点赞。列表接口恒 false。
    pub my_liked: bool,
}

impl AnnouncementDTO {
    fn from_row(r: AnnouncementRow, my_liked: bool) -> Self {
        Self {
            id: r.id.to_string(),
            title: r.title,
            content: r.content,
            category: r.category,
            author_id: r.author_id.map(|v| v.to_string()),
            author_name: r.author_name,
            dept_id: r.dept_id.map(|v| v.to_string()),
            pinned: r.pinned != 0,
            publish_at: r.publish_at,
            visible_scope: r.visible_scope,
            status: r.status,
            view_count: r.view_count,
            like_count: r.like_count,
            comment_count: r.comment_count,
            created_at: r.created_at,
            my_liked,
        }
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AnnounceCommentDTO {
    pub id: String,
    pub ann_id: String,
    pub user_id: Option<String>,
    pub user_name: Option<String>,
    pub content: String,
    pub created_at: String,
}

impl From<AnnounceCommentRow> for AnnounceCommentDTO {
    fn from(r: AnnounceCommentRow) -> Self {
        Self {
            id: r.id.to_string(),
            ann_id: r.ann_id.to_string(),
            user_id: r.user_id.map(|v| v.to_string()),
            user_name: r.user_name,
            content: r.content,
            created_at: r.created_at,
        }
    }
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnnListQuery {
    pub category: Option<String>,
    pub keyword: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnnCreateReq {
    pub title: String,
    pub content: Option<String>,
    pub category: Option<String>,
    pub pinned: Option<bool>,
    pub publish_at: Option<String>,
    pub visible_scope: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnnUpdateReq {
    pub title: Option<String>,
    pub content: Option<String>,
    pub category: Option<String>,
    pub pinned: Option<bool>,
    pub publish_at: Option<String>,
    pub visible_scope: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CommentReq {
    pub content: String,
}

// ───────────────────────── Service ─────────────────────────

#[derive(Clone)]
pub struct AnnounceService {
    pool: DbPool,
    notify: NotificationService,
}

impl AnnounceService {
    pub fn new(pool: DbPool, notify: NotificationService) -> Self {
        Self { pool, notify }
    }

    fn pool(&self) -> &DbPool {
        &self.pool
    }

    const COLS: &'static str = "id, title, content, category, author_id, author_name, dept_id, \
        pinned, publish_at, visible_scope, status, view_count, like_count, comment_count, created_at";

    async fn list(&self, q: &AnnListQuery) -> AppResult<Vec<AnnouncementRow>> {
        let mut sql = format!(
            "SELECT {} FROM sys_announcement WHERE status = 1",
            Self::COLS
        );
        let mut binds: Vec<String> = vec![];
        if let Some(c) = q.category.as_deref().filter(|s| !s.is_empty()) {
            sql.push_str(" AND category = ?");
            binds.push(c.to_string());
        }
        if let Some(k) = q.keyword.as_deref().filter(|s| !s.is_empty()) {
            sql.push_str(" AND (title LIKE ? OR content LIKE ?)");
            let like = format!("%{k}%");
            binds.push(like.clone());
            binds.push(like);
        }
        sql.push_str(" ORDER BY pinned DESC, id DESC");
        let mut query = sqlx::query_as::<_, AnnouncementRow>(&sql);
        for b in &binds {
            query = query.bind(b);
        }
        Ok(query.fetch_all(&self.pool).await?)
    }

    async fn find(&self, id: i64) -> AppResult<Option<AnnouncementRow>> {
        Ok(sqlx::query_as::<_, AnnouncementRow>(&format!(
            "SELECT {} FROM sys_announcement WHERE id = ?",
            Self::COLS
        ))
        .bind(id)
        .fetch_optional(&self.pool)
        .await?)
    }

    async fn create(
        &self,
        req: AnnCreateReq,
        author_id: i64,
        author_name: &str,
        dept_id: Option<i64>,
    ) -> AppResult<AnnouncementRow> {
        if req.title.trim().is_empty() {
            return Err(AppError::BadRequest("标题必填".into()));
        }
        let visible = req.visible_scope.as_deref().unwrap_or("all");
        let pinned = if req.pinned.unwrap_or(false) { 1 } else { 0 };
        let publish_at = req.publish_at.clone();
        let id = oa_infra::insert_returning_id!(
            &self.pool,
            &format!(
                "INSERT INTO sys_announcement(title, content, category, author_id, author_name, \
                 dept_id, pinned, publish_at, visible_scope) \
                 VALUES (?, ?, ?, ?, ?, ?, ?, COALESCE(?, {now}), ?)",
                now = oa_infra::dialect::NOW
            ),
            req.title.trim(),
            req.content.as_deref(),
            req.category.as_deref(),
            author_id,
            author_name,
            dept_id,
            pinned,
            publish_at,
            visible,
        )?;
        let row = self
            .find(id)
            .await?
            .ok_or_else(|| AppError::Internal("公告创建后读取失败".into()))?;
        // 给可见范围用户推站内通知
        self.notify_targets(id, &req.title, visible, dept_id).await;
        Ok(row)
    }

    /// 给可见范围用户写站内通知（all=全体活跃用户、dept=本部门活跃用户）。
    async fn notify_targets(&self, ann_id: i64, title: &str, visible: &str, dept_id: Option<i64>) {
        let users: Vec<i64> = if visible == "dept" {
            match dept_id {
                Some(d) => sqlx::query_scalar::<_, i64>(
                    "SELECT id FROM sys_user WHERE status = 1 AND deleted_at IS NULL AND dept_id = ?",
                )
                .bind(d)
                .fetch_all(&self.pool)
                .await
                .unwrap_or_default(),
                None => vec![],
            }
        } else {
            sqlx::query_scalar::<_, i64>(
                "SELECT id FROM sys_user WHERE status = 1 AND deleted_at IS NULL",
            )
            .fetch_all(&self.pool)
            .await
            .unwrap_or_default()
        };
        let link = format!("/portal/announcements/{ann_id}");
        for uid in users {
            let _ = self
                .notify
                .create(uid, "announce", title, None, Some(&link))
                .await;
        }
    }

    async fn update(&self, id: i64, req: AnnUpdateReq) -> AppResult<AnnouncementRow> {
        let pinned: Option<i64> = req.pinned.map(|p| if p { 1 } else { 0 });
        let n = sqlx::query(
            "UPDATE sys_announcement SET \
                title = COALESCE(?, title), \
                content = COALESCE(?, content), \
                category = COALESCE(?, category), \
                pinned = COALESCE(?, pinned), \
                publish_at = COALESCE(?, publish_at), \
                visible_scope = COALESCE(?, visible_scope) \
             WHERE id = ?",
        )
        .bind(req.title.as_deref())
        .bind(req.content.as_deref())
        .bind(req.category.as_deref())
        .bind(pinned)
        .bind(req.publish_at.as_deref())
        .bind(req.visible_scope.as_deref())
        .bind(id)
        .execute(&self.pool)
        .await?
        .rows_affected();
        if n == 0 {
            return Err(AppError::NotFound(format!("公告 {id} 不存在")));
        }
        self.find(id)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("公告 {id} 不存在")))
    }

    async fn delete(&self, id: i64) -> AppResult<()> {
        let n = sqlx::query("DELETE FROM sys_announcement WHERE id = ?")
            .bind(id)
            .execute(&self.pool)
            .await?
            .rows_affected();
        if n == 0 {
            return Err(AppError::NotFound(format!("公告 {id} 不存在")));
        }
        Ok(())
    }

    /// 详情：记录已读（幂等）+ view_count++ + 返回 myLiked。
    async fn view(&self, id: i64, user_id: i64) -> AppResult<(AnnouncementRow, bool)> {
        // 先确认存在
        self.find(id)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("公告 {id} 不存在")))?;
        // 首次阅读才 +1：INSERT OR IGNORE 命中 0 行说明已读过
        let inserted = sqlx::query(&format!(
            "{ins} sys_announce_read(ann_id, user_id) VALUES (?, ?)",
            ins = oa_infra::dialect::INSERT_OR_IGNORE_INTO
        ))
        .bind(id)
        .bind(user_id)
        .execute(&self.pool)
        .await?
        .rows_affected();
        if inserted > 0 {
            sqlx::query("UPDATE sys_announcement SET view_count = view_count + 1 WHERE id = ?")
                .bind(id)
                .execute(&self.pool)
                .await?;
        }
        let row = self
            .find(id)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("公告 {id} 不存在")))?;
        let my_liked = self.has_liked(id, user_id).await?;
        Ok((row, my_liked))
    }

    async fn has_liked(&self, ann_id: i64, user_id: i64) -> AppResult<bool> {
        let cnt: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM sys_announce_like WHERE ann_id = ? AND user_id = ?",
        )
        .bind(ann_id)
        .bind(user_id)
        .fetch_one(&self.pool)
        .await?;
        Ok(cnt > 0)
    }

    // ── 评论 ──

    async fn list_comments(&self, ann_id: i64) -> AppResult<Vec<AnnounceCommentRow>> {
        Ok(sqlx::query_as::<_, AnnounceCommentRow>(
            "SELECT id, ann_id, user_id, user_name, content, created_at \
             FROM sys_announce_comment WHERE ann_id = ? ORDER BY id ASC",
        )
        .bind(ann_id)
        .fetch_all(&self.pool)
        .await?)
    }

    async fn add_comment(
        &self,
        ann_id: i64,
        user_id: i64,
        user_name: &str,
        content: &str,
    ) -> AppResult<AnnounceCommentRow> {
        if content.trim().is_empty() {
            return Err(AppError::BadRequest("评论内容必填".into()));
        }
        self.find(ann_id)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("公告 {ann_id} 不存在")))?;
        let id = oa_infra::insert_returning_id!(
            &self.pool,
            "INSERT INTO sys_announce_comment(ann_id, user_id, user_name, content) \
             VALUES (?, ?, ?, ?)",
            ann_id,
            user_id,
            user_name,
            content.trim(),
        )?;
        sqlx::query("UPDATE sys_announcement SET comment_count = comment_count + 1 WHERE id = ?")
            .bind(ann_id)
            .execute(&self.pool)
            .await?;
        sqlx::query_as::<_, AnnounceCommentRow>(
            "SELECT id, ann_id, user_id, user_name, content, created_at \
             FROM sys_announce_comment WHERE id = ?",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?
        .ok_or_else(|| AppError::Internal("评论创建后读取失败".into()))
    }

    // ── 点赞（切换）──

    /// 切换点赞：有则删 + like_count--、无则插 + like_count++，返回 (liked, likeCount)。
    async fn toggle_like(&self, ann_id: i64, user_id: i64) -> AppResult<(bool, i64)> {
        self.find(ann_id)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("公告 {ann_id} 不存在")))?;
        let mut tx = self.pool.begin().await?;
        let liked_before: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM sys_announce_like WHERE ann_id = ? AND user_id = ?",
        )
        .bind(ann_id)
        .bind(user_id)
        .fetch_one(&mut *tx)
        .await?;
        let now_liked = if liked_before > 0 {
            sqlx::query("DELETE FROM sys_announce_like WHERE ann_id = ? AND user_id = ?")
                .bind(ann_id)
                .bind(user_id)
                .execute(&mut *tx)
                .await?;
            sqlx::query(
                "UPDATE sys_announcement SET like_count = MAX(like_count - 1, 0) WHERE id = ?",
            )
            .bind(ann_id)
            .execute(&mut *tx)
            .await?;
            false
        } else {
            sqlx::query("INSERT INTO sys_announce_like(ann_id, user_id) VALUES (?, ?)")
                .bind(ann_id)
                .bind(user_id)
                .execute(&mut *tx)
                .await?;
            sqlx::query("UPDATE sys_announcement SET like_count = like_count + 1 WHERE id = ?")
                .bind(ann_id)
                .execute(&mut *tx)
                .await?;
            true
        };
        let count: i64 = sqlx::query_scalar("SELECT like_count FROM sys_announcement WHERE id = ?")
            .bind(ann_id)
            .fetch_one(&mut *tx)
            .await?;
        tx.commit().await?;
        Ok((now_liked, count))
    }
}

// ───────────────────────── Router ─────────────────────────

pub fn announce_router(svc: AnnounceService) -> Router {
    Router::new()
        .route("/announcements", get(list_ann).post(create_ann))
        .route(
            "/announcements/:id",
            get(get_ann).put(update_ann).delete(delete_ann),
        )
        .route(
            "/announcements/:id/comments",
            get(list_comments).post(add_comment),
        )
        .route("/announcements/:id/like", post(toggle_like))
        .with_state(svc)
}

async fn list_ann(
    State(svc): State<AnnounceService>,
    _user: AuthUser,
    Query(q): Query<AnnListQuery>,
) -> AppResult<ApiResponse<Vec<AnnouncementDTO>>> {
    let rows = svc.list(&q).await?;
    let dtos = rows
        .into_iter()
        .map(|r| AnnouncementDTO::from_row(r, false))
        .collect();
    Ok(ApiResponse::ok(dtos))
}

async fn create_ann(
    State(svc): State<AnnounceService>,
    user: AuthUser,
    Json(req): Json<AnnCreateReq>,
) -> AppResult<ApiResponse<AnnouncementDTO>> {
    oa_org::ensure_perm(svc.pool(), user.user_id, ANN_PERM).await?;
    let (name, dept_id) = resolve_user(svc.pool(), user.user_id, &user.username).await;
    let row = svc.create(req, user.user_id, &name, dept_id).await?;
    Ok(ApiResponse::ok(AnnouncementDTO::from_row(row, false)))
}

async fn get_ann(
    State(svc): State<AnnounceService>,
    user: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<ApiResponse<AnnouncementDTO>> {
    let (row, my_liked) = svc.view(id, user.user_id).await?;
    Ok(ApiResponse::ok(AnnouncementDTO::from_row(row, my_liked)))
}

async fn update_ann(
    State(svc): State<AnnounceService>,
    user: AuthUser,
    Path(id): Path<i64>,
    Json(req): Json<AnnUpdateReq>,
) -> AppResult<ApiResponse<AnnouncementDTO>> {
    oa_org::ensure_perm(svc.pool(), user.user_id, ANN_PERM).await?;
    let row = svc.update(id, req).await?;
    Ok(ApiResponse::ok(AnnouncementDTO::from_row(row, false)))
}

async fn delete_ann(
    State(svc): State<AnnounceService>,
    user: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    oa_org::ensure_perm(svc.pool(), user.user_id, ANN_PERM).await?;
    svc.delete(id).await?;
    Ok(ApiResponse::ok(serde_json::json!({ "ok": true })))
}

async fn list_comments(
    State(svc): State<AnnounceService>,
    _user: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<ApiResponse<Vec<AnnounceCommentDTO>>> {
    let rows = svc.list_comments(id).await?;
    Ok(ApiResponse::ok(rows.into_iter().map(Into::into).collect()))
}

async fn add_comment(
    State(svc): State<AnnounceService>,
    user: AuthUser,
    Path(id): Path<i64>,
    Json(req): Json<CommentReq>,
) -> AppResult<ApiResponse<AnnounceCommentDTO>> {
    let (name, _dept) = resolve_user(svc.pool(), user.user_id, &user.username).await;
    let row = svc
        .add_comment(id, user.user_id, &name, &req.content)
        .await?;
    Ok(ApiResponse::ok(row.into()))
}

async fn toggle_like(
    State(svc): State<AnnounceService>,
    user: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    let (liked, like_count) = svc.toggle_like(id, user.user_id).await?;
    Ok(ApiResponse::ok(
        serde_json::json!({ "liked": liked, "likeCount": like_count }),
    ))
}

/// 解析当前用户的展示名（real_name → nickname → username 兜底）与所属部门。
async fn resolve_user(pool: &DbPool, user_id: i64, fallback: &str) -> (String, Option<i64>) {
    let row: Option<(Option<String>, String, Option<i64>)> =
        sqlx::query_as("SELECT real_name, nickname, dept_id FROM sys_user WHERE id = ?")
            .bind(user_id)
            .fetch_optional(pool)
            .await
            .ok()
            .flatten();
    match row {
        Some((rn, nick, dept)) => {
            let name = match rn {
                Some(rn) if !rn.trim().is_empty() => rn,
                _ if !nick.trim().is_empty() => nick,
                _ => fallback.to_string(),
            };
            (name, dept)
        }
        None => (fallback.to_string(), None),
    }
}
