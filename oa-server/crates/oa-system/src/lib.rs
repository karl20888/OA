//! oa-system: 系统基础（账号 / 字典 / 参数 / 日志 / 消息）
//!
//! 当前里程碑（W1-W2）：sys_user CRUD + 操作日志中间件。
pub mod announce;
pub mod audit;
pub mod dto;
pub mod entity;
pub mod handler;
pub mod kb;
pub mod notify;
pub mod repo;
pub mod seed;
pub mod service;
pub mod sysmgmt;

use axum::{routing::get, Json, Router};
use oa_common::ApiResponse;
use oa_infra::DbPool;
use serde_json::json;

pub use audit::{audit_middleware, AuditState};
pub use notify::{notification_router, NotificationService};
pub use service::UserService;
pub use sysmgmt::SysMgmtService;

/// /system/* 子路由（健康检查 + 字典 / 参数 / 日志 CRUD）。
///
/// 字典 / 参数 / 日志写端点经 `oa_org::ensure_perm` 守卫；其挂载在审计中间件外，
/// 与 health 同前缀。需要连接池以装配 `SysMgmtService`。
pub fn router(pool: DbPool) -> Router {
    // 公告互动需 NotificationService 推送站内信；此处构造独立 Notifier（站内信仍持久化写库，
    // 与 oa-web 共享 Notifier 的 SSE 即时推送略有差异，但通知不丢，重连/轮询即可见）。
    let notify_svc = NotificationService::new(pool.clone(), oa_infra::Notifier::new());
    Router::new()
        .route("/healthz", get(healthz))
        .route("/readyz", get(readyz))
        .merge(sysmgmt::sysmgmt_router(SysMgmtService::new(pool.clone())))
        .merge(kb::kb_router(kb::KbService::new(pool.clone())))
        .merge(announce::announce_router(announce::AnnounceService::new(
            pool, notify_svc,
        )))
}

async fn healthz() -> Json<serde_json::Value> {
    Json(json!({ "status": "ok", "service": "oa-server" }))
}

async fn readyz() -> ApiResponse<serde_json::Value> {
    ApiResponse::ok(json!({ "db": "ok" }))
}

/// /users/* CRUD 路由
pub fn user_router(svc: UserService) -> Router {
    handler::user_router(svc)
}
