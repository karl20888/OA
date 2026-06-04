use axum::{
    extract::State,
    routing::{get, post},
    Json, Router,
};
use oa_common::{ApiResponse, AppError, AppResult};
use validator::Validate;

use crate::{
    AuthService, AuthUser, CaptchaResponse, LoginRequest, LoginResponse, RefreshRequest,
    RefreshResponse,
};

/// 仅 /login 的子路由，单独拆出以便外层对其挂限流层（tower-governor）。
/// 与 `router` 共享同一 `AuthService` state。
pub fn login_router(svc: AuthService) -> Router {
    Router::new()
        .route("/login", post(login))
        .route("/captcha", get(captcha))
        .with_state(svc)
}

/// 除 /login 外的认证路由（logout/refresh/me），不挂限流。
pub fn router(svc: AuthService) -> Router {
    Router::new()
        .route("/logout", post(logout))
        .route("/refresh", post(refresh))
        .route("/me", axum::routing::get(me))
        .with_state(svc)
}

async fn login(
    State(svc): State<AuthService>,
    Json(req): Json<LoginRequest>,
) -> AppResult<ApiResponse<LoginResponse>> {
    req.validate()
        .map_err(|e| AppError::BadRequest(e.to_string()))?;
    let resp = svc.login(req).await?;
    Ok(ApiResponse::ok(resp))
}

/// 获取登录验证码（公开）：开关关闭时返回 `enabled=false`，开启时返回 token + SVG。
async fn captcha(State(svc): State<AuthService>) -> AppResult<ApiResponse<CaptchaResponse>> {
    Ok(ApiResponse::ok(svc.issue_captcha().await?))
}

/// 登出：递增当前用户 token_version，使其名下所有已签发 token 立即失效。
async fn logout(
    State(svc): State<AuthService>,
    user: AuthUser,
) -> AppResult<ApiResponse<serde_json::Value>> {
    svc.logout(user.user_id).await?;
    Ok(ApiResponse::ok(serde_json::json!({ "ok": true })))
}

/// 用 refresh token 换发新 access（并轮换 refresh）。
async fn refresh(
    State(svc): State<AuthService>,
    Json(req): Json<RefreshRequest>,
) -> AppResult<ApiResponse<RefreshResponse>> {
    req.validate()
        .map_err(|e| AppError::BadRequest(e.to_string()))?;
    let resp = svc.refresh(&req.refresh_token).await?;
    Ok(ApiResponse::ok(resp))
}

async fn me(user: AuthUser) -> AppResult<ApiResponse<serde_json::Value>> {
    Ok(ApiResponse::ok(serde_json::json!({
        "userId": user.user_id.to_string(),
        "username": user.username,
    })))
}
