//! oa-auth: 认证 (JWT + 密码 + 登录接口)
pub mod captcha;
pub mod handler;
pub mod jwt;
pub mod middleware;
pub mod password;
pub mod profile;
pub mod service;

pub use handler::{login_router, router};
pub use jwt::{Claims, JwtTokenProvider, TokenType};
pub use middleware::AuthUser;
pub use profile::profile_router;
pub use service::{
    load_password_policy, AuthService, CaptchaResponse, ChangePasswordReq, LoginRequest,
    LoginResponse, ProfileDTO, ProfileUpdateReq, RefreshRequest, RefreshResponse, UserInfo,
};
