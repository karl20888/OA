//! 服务间内部路由守卫（①-4）。
//!
//! `/api/v1/internal/*` 是 Java 子服务回调 Rust 的服务间端点（前端不经此路径）。
//! 本中间件要求来访满足以下任一凭证，否则 401：
//! - 合法 `X-Internal-Token`（== flow.service_token，Java 系统上下文回调用）；或
//! - 合法用户 JWT（`Authorization: Bearer`，与 AuthUser 同口径，HS256 校验通过）。
//!
//! 双凭证设计与 Java 侧 JwtAuthFilter 对称：既保证 Java 纯系统调用（无用户 JWT）放行，
//! 又兼容已有 smoke / 运维用管理员 JWT 直查内部端点的用法；裸连无凭证 → 401。

use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use axum::Json;
use oa_auth::JwtTokenProvider;
use serde_json::json;

/// 内部守卫所需状态：共享令牌 + JWT 校验器。
#[derive(Clone)]
pub struct InternalGuardState {
    pub service_token: String,
    pub jwt: JwtTokenProvider,
}

/// 校验 `X-Internal-Token` 或 `Authorization` JWT；任一通过则放行，否则 401。
pub async fn internal_guard(
    State(st): State<InternalGuardState>,
    req: Request,
    next: Next,
) -> Response {
    // 凭证一：X-Internal-Token == service_token
    if !st.service_token.is_empty() {
        if let Some(tok) = req
            .headers()
            .get("x-internal-token")
            .and_then(|v| v.to_str().ok())
        {
            if tok == st.service_token {
                return next.run(req).await;
            }
        }
    }

    // 凭证二：合法用户 JWT（与 AuthUser 同口径）
    if let Some(bearer) = req
        .headers()
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.strip_prefix("Bearer "))
    {
        if st.jwt.verify(bearer.trim()).is_ok() {
            return next.run(req).await;
        }
    }

    // 两种凭证都不满足 → 401（业务码 2001，与统一响应体对齐）
    (
        StatusCode::UNAUTHORIZED,
        Json(json!({
            "code": 2001,
            "message": "unauthorized: missing or invalid internal credential",
            "data": null
        })),
    )
        .into_response()
}
