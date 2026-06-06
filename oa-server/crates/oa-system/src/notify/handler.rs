//! 通知中心 HTTP handler
//!
//! 路由前缀 `/system/notifications`（在 oa-web 挂载）。所有端点仅要求登录，
//! 用 `AuthUser.user_id` 限定本人——「自己的通知」无需业务权限。
use std::{convert::Infallible, time::Duration};

use axum::{
    extract::{Path, Query, State},
    response::sse::{Event, KeepAlive, Sse},
    routing::{get, post},
    Extension, Router,
};
use futures::stream::{self, Stream};
use oa_auth::{AuthUser, JwtTokenProvider};
use oa_common::{ApiResponse, AppError, AppResult, PageResult};
use serde::Deserialize;
use serde_json::json;
use tokio::sync::broadcast::error::RecvError;

use crate::notify::dto::{NotificationDTO, NotificationListQuery};
use crate::notify::service::NotificationService;

pub fn notification_router(svc: NotificationService) -> Router {
    Router::new()
        .route("/", get(list))
        .route("/unread-count", get(unread_count))
        .route("/stream", get(stream))
        .route("/:id/read", post(mark_read))
        .route("/read-all", post(mark_all_read))
        .route("/:id/pin", post(pin))
        .route("/:id/unpin", post(unpin))
        .with_state(svc)
}

#[derive(Debug, Deserialize)]
struct StreamQuery {
    token: Option<String>,
}

/// 把一个未读数包成 SSE `unread` 事件。
fn unread_event(count: i64) -> Event {
    Event::default()
        .event("unread")
        .json_data(json!({ "count": count }))
        .unwrap_or_else(|_| Event::default().data("{}"))
}

/// SSE 实时未读角标：连接建立即推一次当前未读数，之后每当本人有新通知就重算再推。
///
/// 浏览器 `EventSource` 不能带 Authorization 头，故沿用 admin_stats 的做法用 `?token=` 鉴权。
/// 事件载荷只是「该刷新了」的信号，未读数始终从 DB 重算（权威），故 broadcast 的 Lagged 无害。
async fn stream(
    State(svc): State<NotificationService>,
    Extension(jwt): Extension<JwtTokenProvider>,
    Query(q): Query<StreamQuery>,
) -> Result<Sse<impl Stream<Item = Result<Event, Infallible>>>, AppError> {
    let token = q.token.as_deref().unwrap_or("").trim().to_string();
    if token.is_empty() {
        return Err(AppError::Unauthorized);
    }
    let uid = jwt.verify(&token).map_err(|_| AppError::Unauthorized)?.uid;
    let rx = svc.subscribe();

    // unfold 状态：(svc, 接收端, 本人 uid, 是否首帧)
    let stream = stream::unfold(
        (svc, rx, uid, true),
        |(svc, mut rx, uid, first)| async move {
            if first {
                let count = svc.unread_count(uid).await.unwrap_or(0);
                return Some((Ok(unread_event(count)), (svc, rx, uid, false)));
            }
            loop {
                match rx.recv().await {
                    // 只关心本人的新通知；他人事件直接忽略
                    Ok(target) if target == uid => {
                        let count = svc.unread_count(uid).await.unwrap_or(0);
                        return Some((Ok(unread_event(count)), (svc, rx, uid, false)));
                    }
                    Ok(_) => continue,
                    // 慢订阅者积压：保守地推一次最新未读数
                    Err(RecvError::Lagged(_)) => {
                        let count = svc.unread_count(uid).await.unwrap_or(0);
                        return Some((Ok(unread_event(count)), (svc, rx, uid, false)));
                    }
                    // 发送端全部销毁（进程退出）→ 结束流
                    Err(RecvError::Closed) => return None,
                }
            }
        },
    );

    Ok(Sse::new(stream).keep_alive(
        KeepAlive::new()
            .interval(Duration::from_secs(15))
            .text("keep-alive"),
    ))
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
