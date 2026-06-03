//! 通知中心 HTTP handler
//!
//! 路由前缀 `/system/notifications`（在 oa-web 挂载）。所有端点仅要求登录，
//! 用 `AuthUser.user_id` 限定本人——「自己的通知」无需业务权限。
use axum::{
    extract::{Path, Query, State},
    routing::{get, post},
    Router,
};
use oa_auth::AuthUser;
use oa_common::{ApiResponse, AppResult, PageResult};
use serde_json::json;

use crate::notify::dto::{NotificationDTO, NotificationListQuery};
use crate::notify::service::NotificationService;

pub fn notification_router(svc: NotificationService) -> Router {
    Router::new()
        .route("/", get(list))
        .route("/unread-count", get(unread_count))
        .route("/:id/read", post(mark_read))
        .route("/read-all", post(mark_all_read))
        .route("/:id/pin", post(pin))
        .route("/:id/unpin", post(unpin))
        .with_state(svc)
}

async fn pin(
    State(svc): State<NotificationService>,
    user: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    svc.set_pinned(id, user.user_id, true).await?;
    Ok(ApiResponse::ok(json!({ "ok": true })))
}

async fn unpin(
    State(svc): State<NotificationService>,
    user: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    svc.set_pinned(id, user.user_id, false).await?;
    Ok(ApiResponse::ok(json!({ "ok": true })))
}

async fn list(
    State(svc): State<NotificationService>,
    user: AuthUser,
    Query(q): Query<NotificationListQuery>,
) -> AppResult<ApiResponse<PageResult<NotificationDTO>>> {
    Ok(ApiResponse::ok(svc.list(user.user_id, q).await?))
}

async fn unread_count(
    State(svc): State<NotificationService>,
    user: AuthUser,
) -> AppResult<ApiResponse<serde_json::Value>> {
    let count = svc.unread_count(user.user_id).await?;
    Ok(ApiResponse::ok(json!({ "count": count })))
}

async fn mark_read(
    State(svc): State<NotificationService>,
    user: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    svc.mark_read(id, user.user_id).await?;
    Ok(ApiResponse::ok(json!({ "ok": true })))
}

async fn mark_all_read(
    State(svc): State<NotificationService>,
    user: AuthUser,
) -> AppResult<ApiResponse<serde_json::Value>> {
    let updated = svc.mark_all_read(user.user_id).await?;
    Ok(ApiResponse::ok(json!({ "ok": true, "updated": updated })))
}
