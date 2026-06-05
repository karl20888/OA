//! 组织模块 HTTP handler（公司 / 部门 / 岗位 / 角色）
use axum::{
    extract::{Path, Query, State},
    routing::{get, post},
    Json, Router,
};
use oa_auth::AuthUser;
use oa_common::{ApiResponse, AppError, AppResult};
use serde::Deserialize;
use validator::Validate;

use crate::dto::*;
use crate::service::OrgService;

pub fn org_router(svc: OrgService) -> Router {
    Router::new()
        // companies
        .route("/companies", get(list_companies).post(create_company))
        .route(
            "/companies/:id",
            axum::routing::put(update_company).delete(delete_company),
        )
        // depts
        .route("/depts", get(list_depts).post(create_dept))
        .route("/depts/tree", get(dept_tree))
        .route(
            "/depts/:id",
            axum::routing::put(update_dept).delete(delete_dept),
        )
        .route("/depts/:id/move", post(move_dept)) // W3b 拖拽
        // positions（item4：层级 + 一岗多人/一人多岗 + 岗位绑权）
        .route("/positions", get(list_positions).post(create_position))
        .route("/positions/tree", get(position_tree)) // item11 岗位树
        .route(
            "/positions/:id",
            axum::routing::put(update_position).delete(delete_position),
        )
        .route("/positions/:id/move", post(move_position)) // item11 岗位拖拽
        .route(
            "/positions/:id/users",
            get(position_users).post(add_position_user),
        )
        .route(
            "/positions/:id/users/:user_id",
            axum::routing::delete(remove_position_user),
        )
        .route(
            "/positions/:id/perms",
            get(position_perms).put(bind_position_perms),
        )
        // roles
        .route("/roles", get(list_roles).post(create_role))
        .route(
            "/roles/:id",
            axum::routing::put(update_role).delete(delete_role),
        )
        .route("/roles/copy-perms", post(copy_role_perms)) // item12 权限包复制
        .route("/roles/batch-grant", post(batch_grant)) // item12 批量授权
        .route("/roles/:id/perms", get(role_perms).put(grant_role)) // W3b 授权
        .route("/roles/:id/users", get(role_users)) // 绑定用户明细
        // permissions
        .route("/permissions", get(list_permissions))
        .route("/permissions/tree", get(permission_tree))
        // 权限审计（item6）：变更日志查询 + 异常预警
        .route("/perm-logs", get(perm_logs))
        .route("/perm-logs/alerts", get(perm_log_alerts))
        // 批量用户姓名（C2）：GET /org/users/names?ids=1,2,3
        .route("/users/names", get(user_names))
        // me
        .route("/me/perms", get(my_perms))
        // 账号权限校验（item14）：查指定用户的权限点 + 数据范围
        .route("/users/:id/perms", get(user_perms))
        // 人员调动（P2-B / 需求3.2 item7）：调动 + 留痕查询
        .route("/users/:id/transfer", post(transfer_user))
        .route("/transfer-logs", get(transfer_logs))
        .with_state(svc)
}

// ─── Companies ───
async fn list_companies(
    State(svc): State<OrgService>,
    _u: AuthUser,
) -> AppResult<ApiResponse<Vec<CompanyDTO>>> {
    Ok(ApiResponse::ok(svc.list_companies().await?))
}

async fn create_company(
    State(svc): State<OrgService>,
    u: AuthUser,
    Json(req): Json<CompanyCreateReq>,
) -> AppResult<ApiResponse<CompanyDTO>> {
    crate::repo::ensure_perm(svc.pool(), u.user_id, "org.company.create").await?;
    req.validate()
        .map_err(|e| AppError::BadRequest(e.to_string()))?;
    Ok(ApiResponse::ok(svc.create_company(req, u.user_id).await?))
}

async fn update_company(
    State(svc): State<OrgService>,
    u: AuthUser,
    Path(id): Path<i64>,
    Json(req): Json<CompanyUpdateReq>,
) -> AppResult<ApiResponse<CompanyDTO>> {
    crate::repo::ensure_perm(svc.pool(), u.user_id, "org.company.update").await?;
    Ok(ApiResponse::ok(
        svc.update_company(id, req, u.user_id).await?,
    ))
}

async fn delete_company(
    State(svc): State<OrgService>,
    u: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    crate::repo::ensure_perm(svc.pool(), u.user_id, "org.company.delete").await?;
    svc.delete_company(id, u.user_id).await?;
    Ok(ApiResponse::ok(serde_json::json!({ "ok": true })))
}

// ─── Depts ───
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct DeptQuery {
    company_id: Option<i64>,
}

async fn list_depts(
    State(svc): State<OrgService>,
    _u: AuthUser,
    Query(q): Query<DeptQuery>,
) -> AppResult<ApiResponse<Vec<DeptDTO>>> {
    Ok(ApiResponse::ok(svc.list_depts(q.company_id).await?))
}

async fn dept_tree(
    State(svc): State<OrgService>,
    _u: AuthUser,
    Query(q): Query<DeptQuery>,
) -> AppResult<ApiResponse<Vec<DeptDTO>>> {
    Ok(ApiResponse::ok(svc.dept_tree(q.company_id).await?))
}

async fn create_dept(
    State(svc): State<OrgService>,
    u: AuthUser,
    Json(req): Json<DeptCreateReq>,
) -> AppResult<ApiResponse<DeptDTO>> {
    crate::repo::ensure_perm(svc.pool(), u.user_id, "org.dept.create").await?;
    req.validate()
        .map_err(|e| AppError::BadRequest(e.to_string()))?;
    Ok(ApiResponse::ok(svc.create_dept(req, u.user_id).await?))
}

async fn update_dept(
    State(svc): State<OrgService>,
    u: AuthUser,
    Path(id): Path<i64>,
    Json(req): Json<DeptUpdateReq>,
) -> AppResult<ApiResponse<DeptDTO>> {
    crate::repo::ensure_perm(svc.pool(), u.user_id, "org.dept.update").await?;
    Ok(ApiResponse::ok(svc.update_dept(id, req, u.user_id).await?))
}

async fn delete_dept(
    State(svc): State<OrgService>,
    u: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    crate::repo::ensure_perm(svc.pool(), u.user_id, "org.dept.delete").await?;
    svc.delete_dept(id, u.user_id).await?;
    Ok(ApiResponse::ok(serde_json::json!({ "ok": true })))
}

// ─── Positions ───
async fn list_positions(
    State(svc): State<OrgService>,
    _u: AuthUser,
) -> AppResult<ApiResponse<Vec<PositionDTO>>> {
    Ok(ApiResponse::ok(svc.list_positions().await?))
}

async fn create_position(
    State(svc): State<OrgService>,
    u: AuthUser,
    Json(req): Json<PositionCreateReq>,
) -> AppResult<ApiResponse<PositionDTO>> {
    crate::repo::ensure_perm(svc.pool(), u.user_id, "org.position.write").await?;
    req.validate()
        .map_err(|e| AppError::BadRequest(e.to_string()))?;
    Ok(ApiResponse::ok(svc.create_position(req, u.user_id).await?))
}

async fn position_tree(
    State(svc): State<OrgService>,
    _u: AuthUser,
) -> AppResult<ApiResponse<Vec<PositionDTO>>> {
    Ok(ApiResponse::ok(svc.position_tree().await?))
}

async fn move_position(
    State(svc): State<OrgService>,
    u: AuthUser,
    Path(id): Path<i64>,
    Json(req): Json<PositionMoveReq>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    crate::repo::ensure_perm(svc.pool(), u.user_id, "org.position.write").await?;
    svc.move_position(id, req.new_parent_id, req.before_id, u.user_id)
        .await?;
    Ok(ApiResponse::ok(serde_json::json!({ "ok": true })))
}

async fn delete_position(
    State(svc): State<OrgService>,
    u: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    crate::repo::ensure_perm(svc.pool(), u.user_id, "org.position.write").await?;
    svc.delete_position(id, u.user_id).await?;
    Ok(ApiResponse::ok(serde_json::json!({ "ok": true })))
}

async fn update_position(
    State(svc): State<OrgService>,
    u: AuthUser,
    Path(id): Path<i64>,
    Json(req): Json<PositionUpdateReq>,
) -> AppResult<ApiResponse<PositionDTO>> {
    crate::repo::ensure_perm(svc.pool(), u.user_id, "org.position.write").await?;
    Ok(ApiResponse::ok(
        svc.update_position(id, req, u.user_id).await?,
    ))
}

async fn position_users(
    State(svc): State<OrgService>,
    _u: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    let users: Vec<serde_json::Value> = svc
        .users_of_position(id)
        .await?
        .into_iter()
        .map(|(uid, username, nickname)| {
            serde_json::json!({ "id": uid.to_string(), "username": username, "nickname": nickname })
        })
        .collect();
    Ok(ApiResponse::ok(serde_json::json!(users)))
}

async fn add_position_user(
    State(svc): State<OrgService>,
    u: AuthUser,
    Path(id): Path<i64>,
    Json(req): Json<PositionUserReq>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    crate::repo::ensure_perm(svc.pool(), u.user_id, "org.position.write").await?;
    svc.add_user_position(id, req.user_id).await?;
    Ok(ApiResponse::ok(serde_json::json!({ "ok": true })))
}

async fn remove_position_user(
    State(svc): State<OrgService>,
    u: AuthUser,
    Path((id, user_id)): Path<(i64, i64)>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    crate::repo::ensure_perm(svc.pool(), u.user_id, "org.position.write").await?;
    svc.remove_user_position(id, user_id).await?;
    Ok(ApiResponse::ok(serde_json::json!({ "ok": true })))
}

async fn position_perms(
    State(svc): State<OrgService>,
    _u: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<ApiResponse<Vec<String>>> {
    Ok(ApiResponse::ok(svc.perms_of_position(id).await?))
}

async fn bind_position_perms(
    State(svc): State<OrgService>,
    u: AuthUser,
    Path(id): Path<i64>,
    Json(req): Json<PositionPermReq>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    crate::repo::ensure_perm(svc.pool(), u.user_id, "org.position.write").await?;
    svc.bind_position_perms(id, req.perm_codes).await?;
    Ok(ApiResponse::ok(serde_json::json!({ "ok": true })))
}

// ─── Roles ───
async fn list_roles(
    State(svc): State<OrgService>,
    _u: AuthUser,
) -> AppResult<ApiResponse<Vec<RoleDTO>>> {
    Ok(ApiResponse::ok(svc.list_roles().await?))
}

async fn create_role(
    State(svc): State<OrgService>,
    u: AuthUser,
    Json(req): Json<RoleCreateReq>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    crate::repo::ensure_perm(svc.pool(), u.user_id, "org.role.create").await?;
    req.validate()
        .map_err(|e| AppError::BadRequest(e.to_string()))?;
    let id = svc.create_role(req, u.user_id).await?;
    Ok(ApiResponse::ok(serde_json::json!({ "id": id.to_string() })))
}

async fn update_role(
    State(svc): State<OrgService>,
    u: AuthUser,
    Path(id): Path<i64>,
    Json(req): Json<RoleUpdateReq>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    crate::repo::ensure_perm(svc.pool(), u.user_id, "org.role.update").await?;
    svc.update_role(id, req, u.user_id, &u.username).await?;
    Ok(ApiResponse::ok(serde_json::json!({ "ok": true })))
}

async fn delete_role(
    State(svc): State<OrgService>,
    u: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    crate::repo::ensure_perm(svc.pool(), u.user_id, "org.role.delete").await?;
    svc.delete_role(id, u.user_id).await?;
    Ok(ApiResponse::ok(serde_json::json!({ "ok": true })))
}

// ─── Dept move (W3b) ───

async fn move_dept(
    State(svc): State<OrgService>,
    u: AuthUser,
    Path(id): Path<i64>,
    Json(req): Json<DeptMoveReq>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    crate::repo::ensure_perm(svc.pool(), u.user_id, "org.dept.move").await?;
    svc.move_dept(id, req.new_parent_id, req.before_id, u.user_id)
        .await?;
    Ok(ApiResponse::ok(serde_json::json!({ "ok": true })))
}

// ─── Permissions (W3b) ───

async fn list_permissions(
    State(svc): State<OrgService>,
    _u: AuthUser,
) -> AppResult<ApiResponse<Vec<PermissionDTO>>> {
    Ok(ApiResponse::ok(svc.list_permissions().await?))
}

async fn permission_tree(
    State(svc): State<OrgService>,
    _u: AuthUser,
) -> AppResult<ApiResponse<Vec<PermissionDTO>>> {
    Ok(ApiResponse::ok(svc.permission_tree().await?))
}

async fn role_perms(
    State(svc): State<OrgService>,
    _u: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<ApiResponse<Vec<String>>> {
    // 先按 id 查角色 code
    let roles = svc.list_roles().await?;
    let role = roles
        .iter()
        .find(|r| r.id == id.to_string())
        .ok_or_else(|| AppError::NotFound(format!("角色 {id} 不存在")))?;
    Ok(ApiResponse::ok(svc.perms_of_role(&role.role_code).await?))
}

async fn role_users(
    State(svc): State<OrgService>,
    _u: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<ApiResponse<Vec<RoleUserDTO>>> {
    Ok(ApiResponse::ok(svc.users_of_role(id).await?))
}

async fn grant_role(
    State(svc): State<OrgService>,
    u: AuthUser,
    Path(id): Path<i64>,
    Json(req): Json<RoleGrantReq>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    crate::repo::ensure_perm(svc.pool(), u.user_id, "org.role.grant").await?;
    req.validate()
        .map_err(|e| AppError::BadRequest(e.to_string()))?;
    svc.grant_role(id, req.perm_codes, u.user_id, &u.username)
        .await?;
    Ok(ApiResponse::ok(serde_json::json!({ "ok": true })))
}

// ─── Role 权限包复制 / 批量授权（item12）───

async fn copy_role_perms(
    State(svc): State<OrgService>,
    u: AuthUser,
    Json(req): Json<RolePermCopyReq>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    crate::repo::ensure_perm(svc.pool(), u.user_id, "org.role.grant").await?;
    svc.copy_role_perms(req.from_role_id, &req.to_role_ids, u.user_id, &u.username)
        .await?;
    Ok(ApiResponse::ok(serde_json::json!({ "ok": true })))
}

async fn batch_grant(
    State(svc): State<OrgService>,
    u: AuthUser,
    Json(req): Json<BatchGrantReq>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    crate::repo::ensure_perm(svc.pool(), u.user_id, "org.role.grant").await?;
    svc.batch_grant(&req.role_ids, &req.perm_codes, u.user_id, &u.username)
        .await?;
    Ok(ApiResponse::ok(serde_json::json!({ "ok": true })))
}

async fn my_perms(
    State(svc): State<OrgService>,
    u: AuthUser,
) -> AppResult<ApiResponse<serde_json::Value>> {
    let perms = svc.perms_of_user(u.user_id).await?;
    let scope = svc.data_scope_of_user(u.user_id).await?;
    Ok(ApiResponse::ok(serde_json::json!({
        "userId": u.user_id.to_string(),
        "username": u.username,
        "permissions": perms,
        "dataScope": scope,
    })))
}

/// 账号权限校验（item14）：查指定用户的权限点 + 数据范围（需 org.audit.read）。
async fn user_perms(
    State(svc): State<OrgService>,
    u: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    crate::repo::ensure_perm(svc.pool(), u.user_id, "org.audit.read").await?;
    let perms = svc.perms_of_user(id).await?;
    let scope = svc.data_scope_of_user(id).await?;
    Ok(ApiResponse::ok(serde_json::json!({
        "userId": id.to_string(),
        "permissions": perms,
        "dataScope": scope,
    })))
}

// ─── 权限审计（item6）───

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PermLogQuery {
    target_type: Option<String>,
    target_id: Option<String>,
    only_alert: Option<bool>,
}

async fn perm_logs(
    State(svc): State<OrgService>,
    u: AuthUser,
    Query(q): Query<PermLogQuery>,
) -> AppResult<ApiResponse<Vec<crate::audit::PermLogRow>>> {
    crate::repo::ensure_perm(svc.pool(), u.user_id, "org.audit.read").await?;
    let rows = crate::audit::list_perm_logs(
        svc.pool(),
        q.target_type.as_deref(),
        q.target_id.as_deref(),
        q.only_alert.unwrap_or(false),
        200,
    )
    .await?;
    Ok(ApiResponse::ok(rows))
}

async fn perm_log_alerts(
    State(svc): State<OrgService>,
    u: AuthUser,
) -> AppResult<ApiResponse<Vec<crate::audit::PermLogRow>>> {
    crate::repo::ensure_perm(svc.pool(), u.user_id, "org.audit.read").await?;
    let rows = crate::audit::list_perm_logs(svc.pool(), None, None, true, 200).await?;
    Ok(ApiResponse::ok(rows))
}

// ─── User names（C2）───

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct UserNamesQuery {
    /// 逗号分隔的用户 id，如 "1,2,3"
    ids: Option<String>,
}

async fn user_names(
    State(svc): State<OrgService>,
    _u: AuthUser,
    Query(q): Query<UserNamesQuery>,
) -> AppResult<ApiResponse<Vec<UserNameDTO>>> {
    let ids: Vec<i64> = q
        .ids
        .unwrap_or_default()
        .split(',')
        .filter_map(|s| s.trim().parse::<i64>().ok())
        .collect();
    Ok(ApiResponse::ok(svc.users_names(&ids).await?))
}

// ─── 人员调动（P2-B / 需求3.2 item7）───

/// 人员调动：POST /org/users/:id/transfer，守卫 org.user.update。不走审批、直接生效并留痕。
async fn transfer_user(
    State(svc): State<OrgService>,
    u: AuthUser,
    Path(id): Path<i64>,
    Json(req): Json<TransferReq>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    crate::repo::ensure_perm(svc.pool(), u.user_id, "org.user.update").await?;
    svc.transfer_user(
        id,
        req.to_dept_id,
        req.reason.as_deref(),
        u.user_id,
        &u.username,
    )
    .await?;
    Ok(ApiResponse::ok(serde_json::json!({ "ok": true })))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct TransferLogQuery {
    user_id: Option<i64>,
    dept_id: Option<i64>,
}

/// 调动留痕查询：GET /org/transfer-logs?userId=&deptId=，守卫 org.user.view。
async fn transfer_logs(
    State(svc): State<OrgService>,
    u: AuthUser,
    Query(q): Query<TransferLogQuery>,
) -> AppResult<ApiResponse<Vec<TransferLogDTO>>> {
    crate::repo::ensure_perm(svc.pool(), u.user_id, "org.user.view").await?;
    Ok(ApiResponse::ok(
        svc.list_transfer_logs(q.user_id, q.dept_id).await?,
    ))
}
