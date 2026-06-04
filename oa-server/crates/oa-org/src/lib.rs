//! oa-org: 组织 / 岗位 / 角色 / RBAC / 委托
//!
//! - W3a 组织 + 岗位 + 角色 CRUD
//! - W3b 权限点 + 数据范围
//! - W4 后段 委托表（apply_delegations + delegate_router）
pub mod audit;
pub mod codegen;
pub mod delegate;
pub mod dto;
pub mod entity;
pub mod handler;
pub mod repo;
pub mod resolve;
pub mod service;

use axum::Router;
use oa_common::data_scope::ScopeCols;
use oa_common::AppResult;
use oa_infra::DbPool;

pub use delegate::{apply_delegations, delegate_router};
pub use repo::ensure_perm;
pub use resolve::{resolve_router, ResolveState};
pub use service::OrgService;

/// 数据范围传导复用入口（item5）：按登录者的数据范围，为目标业务表生成附加 WHERE 片段。
///
/// 业务模块（资产/人事/公文等）在列表查询处调用，把返回的片段拼进自己的 `cond` 即可，
/// 列名按各表传入（白名单常量）。`None`=不限制（超管/全部范围）。
pub async fn scope_where_for(
    pool: &DbPool,
    user_id: i64,
    cols: &ScopeCols<'_>,
) -> AppResult<Option<String>> {
    let (is_admin, my_dept, my_company) = repo::user_scope_base(pool, user_id).await?;
    let scope = repo::data_scope_of_user(pool, user_id).await?;
    let dept_descendants = if matches!(scope, 3 | 9) {
        match my_dept {
            Some(d) => repo::dept_ids_under(pool, d).await?,
            None => vec![],
        }
    } else {
        vec![]
    };
    Ok(oa_common::data_scope::data_scope_where(
        scope,
        is_admin,
        user_id,
        my_dept,
        my_company,
        &dept_descendants,
        cols,
    ))
}

/// 对外 API：/org/companies /org/depts /org/positions /org/roles
pub fn org_router(svc: OrgService) -> Router {
    handler::org_router(svc)
}

/// 内部 API：/internal/org/resolve （Java 流程服务调）
pub fn internal_router(pool: DbPool) -> Router {
    resolve::resolve_router(ResolveState { pool })
}
