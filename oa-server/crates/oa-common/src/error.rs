use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;
use thiserror::Error;

/// 业务错误码（4 位十进制）
/// - `1xxx` 校验
/// - `2xxx` 认证
/// - `3xxx` 权限
/// - `4xxx` 业务
/// - `5xxx` 系统
/// - `6xxx` 集成
/// - `9xxx` 限流 / 维护
#[derive(Debug, Error)]
pub enum AppError {
    #[error("参数错误: {0}")]
    BadRequest(String),

    #[error("未登录或登录已过期")]
    Unauthorized,

    #[error("权限不足")]
    Forbidden,

    #[error("资源不存在: {0}")]
    NotFound(String),

    #[error("业务错误: {0}")]
    Business(String),

    #[error("外部服务错误: {0}")]
    External(String),

    #[error("数据库错误: {0}")]
    Db(String),

    #[error("内部错误: {0}")]
    Internal(String),

    #[error(transparent)]
    Anyhow(#[from] anyhow::Error),
}

impl From<sqlx::Error> for AppError {
    fn from(e: sqlx::Error) -> Self {
        match e {
            sqlx::Error::RowNotFound => AppError::NotFound("记录不存在".into()),
            sqlx::Error::Database(db) if db.is_unique_violation() => {
                AppError::Business(format!("唯一性冲突: {}", db.message()))
            }
            other => AppError::Db(other.to_string()),
        }
    }
}

pub type AppResult<T> = std::result::Result<T, AppError>;

impl AppError {
    pub fn code(&self) -> u32 {
        match self {
            AppError::BadRequest(_) => 1001,
            AppError::Unauthorized => 2001,
            AppError::Forbidden => 3001,
            AppError::NotFound(_) => 4040,
            AppError::Business(_) => 4001,
            AppError::External(_) => 6001,
            AppError::Db(_) => 5001,
            AppError::Internal(_) => 5000,
            AppError::Anyhow(_) => 5000,
        }
    }

    pub fn http_status(&self) -> StatusCode {
        match self {
            AppError::Unauthorized => StatusCode::UNAUTHORIZED,
            AppError::Forbidden => StatusCode::FORBIDDEN,
            // 业务错误统一 200 + 业务码（前端按 code 分发）
            AppError::NotFound(_)
            | AppError::BadRequest(_)
            | AppError::Business(_)
            | AppError::External(_) => StatusCode::OK,
            _ => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let code = self.code();
        let message = self.to_string();
        let status = self.http_status();
        let body = Json(json!({
            "code": code,
            "message": message,
            "data": null,
            "timestamp": chrono::Utc::now().timestamp_millis(),
        }));
        (status, body).into_response()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::StatusCode;

    // ── code() 映射 ──────────────────────────────────────────────────
    #[test]
    fn error_codes_are_correct() {
        assert_eq!(AppError::BadRequest("x".into()).code(), 1001);
        assert_eq!(AppError::Unauthorized.code(), 2001);
        assert_eq!(AppError::Forbidden.code(), 3001);
        assert_eq!(AppError::NotFound("x".into()).code(), 4040);
        assert_eq!(AppError::Business("x".into()).code(), 4001);
        assert_eq!(AppError::External("x".into()).code(), 6001);
        assert_eq!(AppError::Db("x".into()).code(), 5001);
        assert_eq!(AppError::Internal("x".into()).code(), 5000);
    }

    // ── http_status() 映射：业务错误一律 200，认证/权限/系统非 200 ──
    #[test]
    fn business_errors_map_to_http_200() {
        assert_eq!(AppError::NotFound("x".into()).http_status(), StatusCode::OK);
        assert_eq!(
            AppError::BadRequest("x".into()).http_status(),
            StatusCode::OK
        );
        assert_eq!(AppError::Business("x".into()).http_status(), StatusCode::OK);
        assert_eq!(AppError::External("x".into()).http_status(), StatusCode::OK);
    }

    #[test]
    fn auth_errors_map_to_non_200() {
        assert_eq!(
            AppError::Unauthorized.http_status(),
            StatusCode::UNAUTHORIZED
        );
        assert_eq!(AppError::Forbidden.http_status(), StatusCode::FORBIDDEN);
    }

    #[test]
    fn system_errors_map_to_500() {
        assert_eq!(
            AppError::Db("x".into()).http_status(),
            StatusCode::INTERNAL_SERVER_ERROR
        );
        assert_eq!(
            AppError::Internal("x".into()).http_status(),
            StatusCode::INTERNAL_SERVER_ERROR
        );
    }

    // ── From<sqlx::Error>：RowNotFound → NotFound，唯一键 → Business ─
    // sqlx::Error 的具体 DB 变体需要真实驱动，仅测 RowNotFound 这条纯枚举路径
    #[test]
    fn sqlx_row_not_found_becomes_not_found() {
        let e = AppError::from(sqlx::Error::RowNotFound);
        assert!(matches!(e, AppError::NotFound(_)));
        assert_eq!(e.code(), 4040);
        assert_eq!(e.http_status(), StatusCode::OK);
    }

    // ── Display 格式包含自定义消息 ───────────────────────────────────
    #[test]
    fn error_display_contains_message() {
        let e = AppError::Business("工号已存在".into());
        assert!(e.to_string().contains("工号已存在"));

        let e2 = AppError::NotFound("用户 42 不存在".into());
        assert!(e2.to_string().contains("用户 42 不存在"));
    }
}
