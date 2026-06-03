use axum::{async_trait, extract::FromRequestParts, http::request::Parts};
use oa_common::AppError;
use oa_infra::DbPool;

use crate::jwt::{Claims, JwtTokenProvider, TokenType};

/// 注入到 handler 参数中即可获取登录用户
#[derive(Debug, Clone)]
pub struct AuthUser {
    pub user_id: i64,
    pub username: String,
}

#[async_trait]
impl<S> FromRequestParts<S> for AuthUser
where
    S: Send + Sync,
{
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        // 从 extension 取 JwtTokenProvider（由 Router 注入）
        let provider = parts
            .extensions
            .get::<JwtTokenProvider>()
            .ok_or(AppError::Internal("JwtTokenProvider 未注入".into()))?;

        let auth_header = parts
            .headers
            .get(axum::http::header::AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .ok_or(AppError::Unauthorized)?;

        let token = auth_header
            .strip_prefix("Bearer ")
            .ok_or(AppError::Unauthorized)?;
        let claims: Claims = provider.verify(token).map_err(|_| AppError::Unauthorized)?;

        if claims.typ != TokenType::Access {
            return Err(AppError::Unauthorized);
        }

        // 取 DbPool（oa-web 已 .layer(Extension(pool)) 全局注入），按用户当前 token_version / status 二次校验：
        // 行不存在 / 非启用(status!=1) / token 版本不匹配（登出/改密/禁用/离职后旧 token 失效）→ 401。
        let pool = parts
            .extensions
            .get::<DbPool>()
            .ok_or(AppError::Internal("DbPool 未注入".into()))?;

        let row: Option<(i64, i64)> =
            sqlx::query_as("SELECT token_version, status FROM sys_user WHERE id = ?")
                .bind(claims.uid)
                .fetch_optional(pool)
                .await?;

        let (db_tv, status) = row.ok_or(AppError::Unauthorized)?;
        if status != 1 || db_tv != claims.tv {
            return Err(AppError::Unauthorized);
        }

        Ok(AuthUser {
            user_id: claims.uid,
            username: claims.sub,
        })
    }
}
