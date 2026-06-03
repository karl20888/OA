//! 当前登录用户自助：个人资料 / 修改密码 / 偏好设置。
//!
//! 路由前缀 `/auth`（在 oa-web 与 `router` 合并挂载）。所有端点仅要求登录，
//! 用 `AuthUser.user_id` 限定只能操作自己——不需要任何业务权限。
use axum::{extract::State, routing::get, Json, Router};
use oa_common::{ApiResponse, AppError, AppResult};
use serde_json::Value;
use validator::Validate;

use crate::{AuthService, AuthUser, ChangePasswordReq, ProfileDTO, ProfileUpdateReq};

/// 自助路由：/auth/profile、/auth/change-password、/auth/preferences。
pub fn profile_router(svc: AuthService) -> Router {
    Router::new()
        .route("/profile", get(get_profile).put(update_profile))
        .route("/change-password", axum::routing::post(change_password))
        .route("/preferences", get(get_prefs).put(update_prefs))
        .with_state(svc)
}

async fn get_profile(
    State(svc): State<AuthService>,
    user: AuthUser,
) -> AppResult<ApiResponse<ProfileDTO>> {
    Ok(ApiResponse::ok(svc.get_profile(user.user_id).await?))
}

async fn update_profile(
    State(svc): State<AuthService>,
    user: AuthUser,
    Json(req): Json<ProfileUpdateReq>,
) -> AppResult<ApiResponse<ProfileDTO>> {
    req.validate()
        .map_err(|e| AppError::BadRequest(e.to_string()))?;
    Ok(ApiResponse::ok(
        svc.update_profile(user.user_id, req).await?,
    ))
}

async fn change_password(
    State(svc): State<AuthService>,
    user: AuthUser,
    Json(req): Json<ChangePasswordReq>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    req.validate()
        .map_err(|e| AppError::BadRequest(e.to_string()))?;
    svc.change_password(user.user_id, req).await?;
    Ok(ApiResponse::ok(serde_json::json!({ "ok": true })))
}

async fn get_prefs(
    State(svc): State<AuthService>,
    user: AuthUser,
) -> AppResult<ApiResponse<Value>> {
    Ok(ApiResponse::ok(svc.get_prefs(user.user_id).await?))
}

async fn update_prefs(
    State(svc): State<AuthService>,
    user: AuthUser,
    Json(prefs): Json<Value>,
) -> AppResult<ApiResponse<Value>> {
    Ok(ApiResponse::ok(
        svc.update_prefs(user.user_id, &prefs).await?,
    ))
}
