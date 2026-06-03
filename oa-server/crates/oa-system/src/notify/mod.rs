//! 用户通知中心子模块：sys_notification 列表 / 未读数 / 标记已读（仿 sysmgmt 分层）。
//!
//! 路由前缀 `/system/notifications`（在 oa-web 挂载）。所有端点仅要求登录，
//! 用 `AuthUser.user_id` 限定本人，不调 `ensure_perm`——「自己的通知」无需业务权限。
pub mod dto;
pub mod entity;
pub mod handler;
pub mod repo;
pub mod service;

pub use handler::notification_router;
pub use service::NotificationService;
