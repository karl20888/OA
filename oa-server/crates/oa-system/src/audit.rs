//! 操作日志中间件：所有 POST/PUT/PATCH/DELETE 请求自动落 sys_log_op
//!
//! 顺序：放在 JWT 中间件之后，handler 之前。
use axum::{
    body::Body,
    extract::{Request, State},
    http::HeaderMap,
    middleware::Next,
    response::Response,
};
use oa_auth::JwtTokenProvider;
use oa_infra::DbPool;
use std::time::Instant;

use crate::repo;

/// State 仅持有 DbPool；JwtTokenProvider 从 request.extensions 取
#[derive(Clone)]
pub struct AuditState {
    pub pool: DbPool,
}

pub async fn audit_middleware(
    State(state): State<AuditState>,
    req: Request<Body>,
    next: Next,
) -> Response {
    let method = req.method().clone();
    let uri = req.uri().clone();
    let url = uri.to_string();

    // 跳过 GET 与健康端点，避免日志洪水
    let path = uri.path();
    let skip = matches!(method.as_str(), "GET" | "HEAD" | "OPTIONS")
        || path.ends_with("/healthz")
        || path.ends_with("/readyz")
        || path.contains("/auth/me");
    if skip {
        return next.run(req).await;
    }

    let headers = req.headers().clone();
    let (user_id, username) = parse_jwt_user(&headers, req.extensions().get::<JwtTokenProvider>());
    let ip = client_ip(&headers);
    let ua = headers
        .get("user-agent")
        .and_then(|v| v.to_str().ok())
        .map(|s| s.to_string());
    let trace_id = headers
        .get("x-trace-id")
        .and_then(|v| v.to_str().ok())
        .map(|s| s.to_string());

    let module = module_of(path);
    let action = action_of(&method, path);

    let start = Instant::now();
    let resp = next.run(req).await;
    let cost_ms = start.elapsed().as_millis() as i64;
    let status_code = resp.status().as_u16() as i64;
    let http_ok = resp.status().is_success();

    // 成败判定:本项目约定 NotFound/BadRequest/Business/External 一律返回 HTTP200+非0 业务 code,
    // 只看 HTTP 状态会把"创建重名用户(Business 4001)"等业务失败误记为成功。故缓冲响应体读 body.code
    // (code==0 才算成功),并把失败 message 落入 err_msg。GET/SSE 已在前面 skip,这里仅缓冲写请求的小 JSON。
    let (parts, body) = resp.into_parts();
    let bytes = axum::body::to_bytes(body, 4 * 1024 * 1024)
        .await
        .unwrap_or_default();
    let (result, err_msg): (i64, Option<String>) = if !http_ok {
        (0, Some(format!("HTTP {status_code}")))
    } else {
        match serde_json::from_slice::<serde_json::Value>(&bytes) {
            Ok(v) => match v.get("code").and_then(|c| c.as_i64()) {
                Some(0) | None => (1, None),
                Some(c) => (
                    0,
                    v.get("message")
                        .and_then(|m| m.as_str())
                        .map(|s| s.to_string())
                        .or_else(|| Some(format!("code {c}"))),
                ),
            },
            Err(_) => (1, None), // 非 JSON 响应,按 HTTP 成功对待
        }
    };
    let resp = Response::from_parts(parts, Body::from(bytes));

    // 异步落库（不阻塞响应），失败用 warn 记录而非静默吞掉
    let pool = state.pool.clone();
    tokio::spawn(async move {
        if let Err(e) = repo::insert_log_op(
            &pool,
            trace_id,
            user_id,
            username,
            &module,
            &action,
            Some(method.as_str()),
            Some(&url),
            ip.as_deref(),
            ua.as_deref(),
            result,
            Some(status_code),
            err_msg.as_deref(),
            cost_ms,
        )
        .await
        {
            tracing::warn!("[audit] 操作日志落库失败: {e:?}");
        }
    });

    resp
}

fn parse_jwt_user(
    headers: &HeaderMap,
    jwt: Option<&JwtTokenProvider>,
) -> (Option<i64>, Option<String>) {
    let provider = match jwt {
        Some(p) => p,
        None => return (None, None),
    };
    let bearer = headers
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.strip_prefix("Bearer "));
    let token = match bearer {
        Some(t) => t,
        None => return (None, None),
    };
    match provider.verify(token) {
        Ok(c) => (Some(c.uid), Some(c.sub)),
        Err(_) => (None, None),
    }
}

fn client_ip(h: &HeaderMap) -> Option<String> {
    h.get("x-forwarded-for")
        .or_else(|| h.get("x-real-ip"))
        .and_then(|v| v.to_str().ok())
        .map(|s| s.split(',').next().unwrap_or(s).trim().to_string())
}

fn module_of(path: &str) -> String {
    // 把 /api/v1/users/123/reset-pwd 归到 "users" 模块
    let segs: Vec<&str> = path.trim_start_matches('/').split('/').collect();
    segs.iter()
        .filter(|s| !s.is_empty() && *s != &"api" && *s != &"v1" && *s != &"internal")
        .find(|s| !s.chars().all(|c| c.is_ascii_digit()))
        .map(|s| s.to_string())
        .unwrap_or_else(|| "unknown".into())
}

fn action_of(method: &axum::http::Method, path: &str) -> String {
    let segs: Vec<&str> = path.trim_start_matches('/').split('/').collect();
    let last = segs.last().copied().unwrap_or("");
    // 含动作后缀（如 :reset-pwd / reset-password / enable / disable）
    if last.contains(':') {
        return last.to_string();
    }
    if [
        "enable",
        "disable",
        "reset-password",
        "reset-pwd",
        "submit",
        "approve",
        "reject",
    ]
    .contains(&last)
    {
        return last.to_string();
    }
    match method.as_str() {
        "POST" => "create".into(),
        "PUT" => "update".into(),
        "PATCH" => "patch".into(),
        "DELETE" => "delete".into(),
        m => m.to_lowercase(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::Method;

    // ── module_of：/api/v1 前缀被过滤，取第一个非数字段 ─────────────

    #[test]
    fn module_of_strips_api_v1_prefix() {
        assert_eq!(module_of("/api/v1/users"), "users");
        assert_eq!(module_of("/api/v1/users/123"), "users");
        assert_eq!(module_of("/api/v1/users/123/reset-pwd"), "users");
    }

    #[test]
    fn module_of_various_routes() {
        assert_eq!(module_of("/api/v1/org/roles"), "org");
        assert_eq!(module_of("/api/v1/hr/employees"), "hr");
        assert_eq!(module_of("/api/v1/asset/categories"), "asset");
        assert_eq!(module_of("/api/v1/flow/instances/456"), "flow");
    }

    #[test]
    fn module_of_strips_internal_segment() {
        // /api/internal/v1/flow-engine/... → flow-engine
        assert_eq!(
            module_of("/api/internal/v1/flow-engine/healthz"),
            "flow-engine"
        );
    }

    #[test]
    fn module_of_pure_numeric_path_falls_back_to_unknown() {
        // 路径全是数字段时无法识别模块
        assert_eq!(module_of("/123/456"), "unknown");
        assert_eq!(module_of("/"), "unknown");
    }

    // ── action_of：HTTP 方法 → action 映射 ──────────────────────────

    #[test]
    fn action_of_maps_http_methods() {
        assert_eq!(action_of(&Method::POST, "/api/v1/users"), "create");
        assert_eq!(action_of(&Method::PUT, "/api/v1/users/1"), "update");
        assert_eq!(action_of(&Method::PATCH, "/api/v1/users/1"), "patch");
        assert_eq!(action_of(&Method::DELETE, "/api/v1/users/1"), "delete");
    }

    #[test]
    fn action_of_recognizes_named_action_suffixes() {
        assert_eq!(action_of(&Method::POST, "/api/v1/users/1/enable"), "enable");
        assert_eq!(
            action_of(&Method::POST, "/api/v1/users/1/disable"),
            "disable"
        );
        assert_eq!(
            action_of(&Method::POST, "/api/v1/users/1/reset-password"),
            "reset-password"
        );
        assert_eq!(
            action_of(&Method::POST, "/api/v1/users/1/reset-pwd"),
            "reset-pwd"
        );
        assert_eq!(
            action_of(&Method::POST, "/api/v1/flow/instances/1/submit"),
            "submit"
        );
        assert_eq!(
            action_of(&Method::POST, "/api/v1/flow/tasks/1/approve"),
            "approve"
        );
        assert_eq!(
            action_of(&Method::POST, "/api/v1/flow/tasks/1/reject"),
            "reject"
        );
    }

    #[test]
    fn action_of_colon_suffix_is_returned_verbatim() {
        // 含 ':' 的动作后缀原样返回
        assert_eq!(
            action_of(&Method::POST, "/api/v1/users/1:reset-pwd"),
            "1:reset-pwd"
        );
        assert_eq!(
            action_of(&Method::POST, "/api/v1/users:batchDelete"),
            "users:batchDelete"
        );
    }

    #[test]
    fn action_of_unknown_method_lowercased() {
        // 非标准动词走 to_lowercase 兜底
        assert_eq!(
            action_of(&Method::from_bytes(b"GET").unwrap(), "/api/v1/users"),
            "get"
        );
    }
}
