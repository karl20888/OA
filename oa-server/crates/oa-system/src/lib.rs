//! oa-system: 系统基础（账号 / 字典 / 参数 / 日志 / 消息）
//!
//! 当前里程碑（W1-W2）：sys_user CRUD + 操作日志中间件。
pub mod audit;
pub mod dto;
pub mod entity;
pub mod handler;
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
    Router::new()
        .route("/healthz", get(healthz))
        .route("/readyz", get(readyz))
        .merge(sysmgmt::sysmgmt_router(SysMgmtService::new(pool)))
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
