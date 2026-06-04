//! oa-common: 通用基础（错误、响应、分页、时间、数据范围、密码策略）
pub mod data_scope;
pub mod error;
pub mod page;
pub mod password_policy;
pub mod response;

pub use error::{AppError, AppResult};
pub use page::{PageQuery, PageResult};
pub use password_policy::PasswordPolicy;
pub use response::ApiResponse;
