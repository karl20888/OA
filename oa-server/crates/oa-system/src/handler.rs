//! 用户管理 HTTP handler
use axum::{
    extract::{Path, Query, State},
    routing::{get, post},
    Json, Router,
};
use oa_auth::AuthUser;
use oa_common::{ApiResponse, AppError, AppResult, PageResult};
use validator::Validate;

use crate::dto::{ResetPasswordReq, UserCreateReq, UserDTO, UserListQuery, UserUpdateReq};
use crate::service::UserService;

pub fn user_router(svc: UserService) -> Router {
    Router::new()
        .route("/", get(list).post(create))
        .route("/:id", get(detail).put(update).delete(remove))
        .route("/:id/enable", post(enable))
        .route("/:id/disable", post(disable))
        .route("/:id/reset-password", post(reset_password))
        .with_state(svc)
}

async fn list(
    State(svc): State<UserService>,
    user: AuthUser,
    Query(q): Query<UserListQuery>,
) -> AppResult<ApiResponse<PageResult<UserDTO>>> {
    // 按登录者数据范围（data_scope）注入列表过滤
    let result = svc.search(q, user.user_id).await?;
    Ok(ApiResponse::ok(result))
}

async fn detail(
    State(svc): State<UserService>,
    _user: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<ApiResponse<UserDTO>> {
    Ok(ApiResponse::ok(svc.get(id).await?))
}

async fn create(
    State(svc): State<UserService>,
    user: AuthUser,
    Json(req): Json<UserCreateReq>,
) -> AppResult<ApiResponse<UserDTO>> {
    oa_org::ensure_perm(svc.pool(), user.user_id, "org.user.create").await?;
    req.validate()
        .map_err(|e| AppError::BadRequest(e.to_string()))?;
    Ok(ApiResponse::ok(svc.create(req, user.user_id).await?))
}

async fn update(
    State(svc): State<UserService>,
    user: AuthUser,
    Path(id): Path<i64>,
    Json(req): Json<UserUpdateReq>,
) -> AppResult<ApiResponse<UserDTO>> {
    oa_org::ensure_perm(svc.pool(), user.user_id, "org.user.update").await?;
    req.validate()
        .map_err(|e| AppError::BadRequest(e.to_string()))?;
    Ok(ApiResponse::ok(svc.update(id, req, user.user_id).await?))
}

async fn remove(
    State(svc): State<UserService>,
    user: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    oa_org::ensure_perm(svc.pool(), user.user_id, "org.user.delete").await?;
    svc.delete(id, user.user_id).await?;
    Ok(ApiResponse::ok(serde_json::json!({ "ok": true })))
}

async fn enable(
    State(svc): State<UserService>,
    user: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    oa_org::ensure_perm(svc.pool(), user.user_id, "org.user.enable").await?;
    svc.enable(id, user.user_id).await?;
    Ok(ApiResponse::ok(serde_json::json!({ "ok": true })))
}

async fn disable(
    State(svc): State<UserService>,
    user: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    oa_org::ensure_perm(svc.pool(), user.user_id, "org.user.enable").await?;
    svc.disable(id, user.user_id).await?;
    Ok(ApiResponse::ok(serde_json::json!({ "ok": true })))
}

async fn reset_password(
    State(svc): State<UserService>,
    user: AuthUser,
    Path(id): Path<i64>,
    Json(req): Json<ResetPasswordReq>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    oa_org::ensure_perm(svc.pool(), user.user_id, "org.user.reset_pwd").await?;
    req.validate()
        .map_err(|e| AppError::BadRequest(e.to_string()))?;
    svc.reset_password(id, req, user.user_id).await?;
    Ok(ApiResponse::ok(serde_json::json!({ "ok": true })))
}
