//! 字典 / 参数 / 日志 HTTP handler
//!
//! 路由前缀 `/system`（在 oa-web 挂载）。写端点开头 `oa_org::ensure_perm` 做 RBAC 守卫；
//! 读端点要求登录（AuthUser）即可。
use axum::{
    extract::{Path, Query, State},
    routing::{get, post},
    Json, Router,
};
use oa_auth::AuthUser;
use oa_common::{ApiResponse, AppError, AppResult, PageResult};
use validator::Validate;

use crate::entity::LogOpRow;
use crate::sysmgmt::dto::{
    BatchConfigReq, ConfigCreateReq, ConfigUpdateReq, DictCreateReq, DictItemCreateReq,
    DictItemUpdateReq, DictListQuery, DictUpdateReq, HolidayReq, LogSearchReq,
};
use crate::sysmgmt::entity::{ConfigRow, DictItemRow, DictRow, HolidayRow};
use crate::sysmgmt::service::SysMgmtService;

/// /system/* 字典 / 参数 / 日志 路由（不含已有的 healthz/readyz）。
pub fn sysmgmt_router(svc: SysMgmtService) -> Router {
    Router::new()
        .route("/dicts", get(list_dicts).post(create_dict))
        .route(
            "/dicts/:id",
            axum::routing::put(update_dict).delete(delete_dict),
        )
        .route(
            "/dicts/:code/items",
            get(list_dict_items).post(create_dict_item),
        )
        .route(
            "/dict-items/:id",
            axum::routing::put(update_dict_item).delete(delete_dict_item),
        )
        .route("/configs", get(list_configs).post(create_config))
        .route("/configs/batch", axum::routing::put(batch_configs))
        .route("/configs/init-brand", post(init_brand))
        .route(
            "/configs/:id",
            axum::routing::put(update_config).delete(delete_config),
        )
        // 品牌配置（公开，登录页/页脚读取）+ 节假日（item1）
        .route("/branding", get(get_branding))
        // 密码复杂度策略（登录可读，供改密/新建表单 placeholder 与校验）P1-B
        .route("/password-policy", get(get_password_policy))
        .route("/holidays", get(list_holidays).post(create_holiday))
        .route("/holidays/:id", axum::routing::delete(delete_holiday))
        .route("/logs/search", post(search_logs))
        .with_state(svc)
}

// ───────── 品牌 / 节假日（item1）─────────

/// 公开：登录页 / 页脚读取品牌配置（无需登录）。
async fn get_branding(
    State(svc): State<SysMgmtService>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    Ok(ApiResponse::ok(svc.brand_config().await?))
}

/// 密码复杂度策略（需登录）：返回规则 + 人类可读描述，供前端表单 placeholder / 校验提示。
async fn get_password_policy(
    State(svc): State<SysMgmtService>,
    _user: AuthUser,
) -> AppResult<ApiResponse<serde_json::Value>> {
    let p = oa_auth::load_password_policy(svc.pool()).await?;
    Ok(ApiResponse::ok(serde_json::json!({
        "minLen": p.min_len,
        "requireUpper": p.require_upper,
        "requireLower": p.require_lower,
        "requireDigit": p.require_digit,
        "requireSpecial": p.require_special,
        "describe": p.describe(),
    })))
}

async fn batch_configs(
    State(svc): State<SysMgmtService>,
    user: AuthUser,
    Json(req): Json<BatchConfigReq>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    oa_org::ensure_perm(svc.pool(), user.user_id, "system.config.edit").await?;
    let items: Vec<(String, String)> = req
        .items
        .into_iter()
        .map(|i| (i.config_key, i.config_value))
        .collect();
    let n = svc.batch_update_configs(items).await?;
    Ok(ApiResponse::ok(serde_json::json!({ "updated": n })))
}

async fn init_brand(
    State(svc): State<SysMgmtService>,
    user: AuthUser,
) -> AppResult<ApiResponse<serde_json::Value>> {
    oa_org::ensure_perm(svc.pool(), user.user_id, "system.config.edit").await?;
    let n = svc.init_brand_defaults().await?;
    Ok(ApiResponse::ok(serde_json::json!({ "reset": n })))
}

async fn list_holidays(
    State(svc): State<SysMgmtService>,
    _user: AuthUser,
) -> AppResult<ApiResponse<Vec<HolidayRow>>> {
    Ok(ApiResponse::ok(svc.list_holidays().await?))
}

async fn create_holiday(
    State(svc): State<SysMgmtService>,
    user: AuthUser,
    Json(req): Json<HolidayReq>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    oa_org::ensure_perm(svc.pool(), user.user_id, "system.config.edit").await?;
    let id = svc
        .create_holiday(
            &req.holiday_date,
            &req.name,
            req.kind.as_deref().unwrap_or("holiday"),
        )
        .await?;
    Ok(ApiResponse::ok(serde_json::json!({ "id": id })))
}

async fn delete_holiday(
    State(svc): State<SysMgmtService>,
    user: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    oa_org::ensure_perm(svc.pool(), user.user_id, "system.config.edit").await?;
    svc.delete_holiday(id).await?;
    Ok(ApiResponse::ok(serde_json::json!({ "ok": true })))
}

// ───────── 字典类型 ─────────

async fn list_dicts(
    State(svc): State<SysMgmtService>,
    _user: AuthUser,
    Query(q): Query<DictListQuery>,
) -> AppResult<ApiResponse<Vec<DictRow>>> {
    let rows = svc.list_dicts(q.keyword.as_deref(), q.status).await?;
    Ok(ApiResponse::ok(rows))
}

async fn create_dict(
    State(svc): State<SysMgmtService>,
    user: AuthUser,
    Json(req): Json<DictCreateReq>,
) -> AppResult<ApiResponse<DictRow>> {
    oa_org::ensure_perm(svc.pool(), user.user_id, "system.dict.edit").await?;
    req.validate()
        .map_err(|e| AppError::BadRequest(e.to_string()))?;
    Ok(ApiResponse::ok(svc.create_dict(req).await?))
}

async fn update_dict(
    State(svc): State<SysMgmtService>,
    user: AuthUser,
    Path(id): Path<i64>,
    Json(req): Json<DictUpdateReq>,
) -> AppResult<ApiResponse<DictRow>> {
    oa_org::ensure_perm(svc.pool(), user.user_id, "system.dict.edit").await?;
    req.validate()
        .map_err(|e| AppError::BadRequest(e.to_string()))?;
    Ok(ApiResponse::ok(svc.update_dict(id, req).await?))
}

async fn delete_dict(
    State(svc): State<SysMgmtService>,
    user: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    oa_org::ensure_perm(svc.pool(), user.user_id, "system.dict.edit").await?;
    svc.delete_dict(id).await?;
    Ok(ApiResponse::ok(serde_json::json!({ "ok": true })))
}

// ───────── 字典明细项 ─────────

async fn list_dict_items(
    State(svc): State<SysMgmtService>,
    _user: AuthUser,
    Path(code): Path<String>,
) -> AppResult<ApiResponse<Vec<DictItemRow>>> {
    Ok(ApiResponse::ok(svc.list_dict_items(&code).await?))
}

async fn create_dict_item(
    State(svc): State<SysMgmtService>,
    user: AuthUser,
    Path(code): Path<String>,
    Json(req): Json<DictItemCreateReq>,
) -> AppResult<ApiResponse<DictItemRow>> {
    oa_org::ensure_perm(svc.pool(), user.user_id, "system.dict.edit").await?;
    req.validate()
        .map_err(|e| AppError::BadRequest(e.to_string()))?;
    Ok(ApiResponse::ok(svc.create_dict_item(&code, req).await?))
}

async fn update_dict_item(
    State(svc): State<SysMgmtService>,
    user: AuthUser,
    Path(id): Path<i64>,
    Json(req): Json<DictItemUpdateReq>,
) -> AppResult<ApiResponse<DictItemRow>> {
    oa_org::ensure_perm(svc.pool(), user.user_id, "system.dict.edit").await?;
    req.validate()
        .map_err(|e| AppError::BadRequest(e.to_string()))?;
    Ok(ApiResponse::ok(svc.update_dict_item(id, req).await?))
}

async fn delete_dict_item(
    State(svc): State<SysMgmtService>,
    user: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    oa_org::ensure_perm(svc.pool(), user.user_id, "system.dict.edit").await?;
    svc.delete_dict_item(id).await?;
    Ok(ApiResponse::ok(serde_json::json!({ "ok": true })))
}

// ───────── 系统参数 ─────────

async fn list_configs(
    State(svc): State<SysMgmtService>,
    _user: AuthUser,
    Query(q): Query<DictListQuery>,
) -> AppResult<ApiResponse<Vec<ConfigRow>>> {
    Ok(ApiResponse::ok(
        svc.list_configs(q.keyword.as_deref()).await?,
    ))
}

async fn create_config(
    State(svc): State<SysMgmtService>,
    user: AuthUser,
    Json(req): Json<ConfigCreateReq>,
) -> AppResult<ApiResponse<ConfigRow>> {
    oa_org::ensure_perm(svc.pool(), user.user_id, "system.config.edit").await?;
    req.validate()
        .map_err(|e| AppError::BadRequest(e.to_string()))?;
    Ok(ApiResponse::ok(svc.create_config(req).await?))
}

async fn update_config(
    State(svc): State<SysMgmtService>,
    user: AuthUser,
    Path(id): Path<i64>,
    Json(req): Json<ConfigUpdateReq>,
) -> AppResult<ApiResponse<ConfigRow>> {
    oa_org::ensure_perm(svc.pool(), user.user_id, "system.config.edit").await?;
    req.validate()
        .map_err(|e| AppError::BadRequest(e.to_string()))?;
    Ok(ApiResponse::ok(svc.update_config(id, req).await?))
}

async fn delete_config(
    State(svc): State<SysMgmtService>,
    user: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    oa_org::ensure_perm(svc.pool(), user.user_id, "system.config.edit").await?;
    svc.delete_config(id).await?;
    Ok(ApiResponse::ok(serde_json::json!({ "ok": true })))
}

// ───────── 操作日志 ─────────

async fn search_logs(
    State(svc): State<SysMgmtService>,
    user: AuthUser,
    Json(req): Json<LogSearchReq>,
) -> AppResult<ApiResponse<PageResult<LogOpRow>>> {
    oa_org::ensure_perm(svc.pool(), user.user_id, "system.log.view").await?;
    Ok(ApiResponse::ok(svc.search_logs(req).await?))
}
