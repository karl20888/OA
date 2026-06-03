//! 系统管理子模块：数据字典 / 系统参数 / 操作日志（仿 user 模块分层）。
pub mod dto;
pub mod entity;
pub mod handler;
pub mod repo;
pub mod service;

pub use handler::sysmgmt_router;
pub use service::SysMgmtService;
