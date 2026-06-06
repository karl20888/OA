//! oa-asset: 资产管理模块（需求 §3.8 / 设计文档 17）MVP。
//!
//! 覆盖：分类树、台账 CRUD/检索、流转（领用/归还/调拨/借用/维修/报废，记录 + 状态机）、
//! 流转时间线、资产统计、预警查询。全部端点需登录（AuthUser）。
//! 后续扩展：流程审批化流转、扫码盘点、二维码 PDF、折旧计算（设计文档已规划）。
use axum::{
    extract::{Path, State},
    routing::{get, post},
    Json, Router,
};
use oa_auth::AuthUser;
use oa_common::{ApiResponse, AppError, AppResult, PageResult};
use oa_infra::DbPool;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Clone)]
pub struct AssetState {
    pub pool: DbPool,
}

/// 挂到 /api/v1/asset/* 下
pub fn asset_router(pool: DbPool) -> Router {
    Router::new()
        .route("/categories", get(list_categories).post(create_category))
        .route("/assets/search", post(search_assets))
        .route("/assets", post(create_asset))
        .route(
            "/assets/:id",
            get(get_asset).put(update_asset).delete(delete_asset),
        )
        .route("/assets/:id/transfer", post(transfer_asset))
        .route("/assets/:id/timeline", get(asset_timeline))
        .route("/stats", get(asset_stats))
        .route("/alerts", get(asset_alerts))
        .with_state(AssetState { pool })
}

// ───────── 行结构 ─────────

#[derive(Debug, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct CategoryRow {
    pub id: i64,
    pub parent_id: i64,
    pub name: String,
    pub code: String,
    pub is_lowvalue: i64,
    pub sort_no: i64,
}

#[derive(Debug, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct AssetRow {
    pub id: i64,
    pub asset_no: String,
    pub name: String,
    pub category_id: Option<i64>,
    pub category_name: Option<String>,
    pub spec: Option<String>,
    pub brand: Option<String>,
    pub model: Option<String>,
    pub sn: Option<String>,
    pub vendor: Option<String>,
    pub purchase_date: Option<String>,
    pub price: Option<f64>,
    pub company_id: Option<i64>,
    pub dept_id: Option<i64>,
    pub dept_name: Option<String>,
    pub user_id: Option<i64>,
    pub user_name: Option<String>,
    pub location: Option<String>,
    pub status: String,
    pub warranty_until: Option<String>,
    pub next_maintain_at: Option<String>,
    pub useful_life_years: Option<i64>,
    pub remark: Option<String>,
    pub ext_json: Option<String>,
    pub created_at: String,
    pub created_by: Option<i64>,
    pub updated_at: String,
    pub updated_by: Option<i64>,
    #[serde(skip_serializing)]
    pub deleted_at: Option<String>,
}

#[derive(Debug, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct TransferRow {
    pub id: i64,
    pub asset_id: i64,
    pub action: String,
    pub from_dept_id: Option<i64>,
    pub to_dept_id: Option<i64>,
    pub from_user_id: Option<i64>,
    pub to_user_id: Option<i64>,
    pub remark: Option<String>,
    pub operator_id: Option<i64>,
    pub acted_at: String,
}

// ───────── 分类 ─────────

async fn list_categories(
    State(st): State<AssetState>,
    _u: AuthUser,
) -> AppResult<ApiResponse<Vec<CategoryRow>>> {
    let rows = sqlx::query_as::<_, CategoryRow>(
        "SELECT id, parent_id, name, code, is_lowvalue, sort_no
         FROM asset_category WHERE deleted_at IS NULL ORDER BY sort_no, id",
    )
    .fetch_all(&st.pool)
    .await?;
    Ok(ApiResponse::ok(rows))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CategoryReq {
    pub parent_id: Option<i64>,
    pub name: String,
    pub code: String,
    pub is_lowvalue: Option<i64>,
    pub sort_no: Option<i64>,
}

async fn create_category(
    State(st): State<AssetState>,
    u: AuthUser,
    Json(req): Json<CategoryReq>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    oa_org::ensure_perm(&st.pool, u.user_id, "asset.category.write").await?;
    if req.name.trim().is_empty() || req.code.trim().is_empty() {
        return Err(AppError::BadRequest("分类名称/编码必填".into()));
    }
    let id = oa_infra::insert_returning_id!(
        &st.pool,
        "INSERT INTO asset_category(parent_id, name, code, is_lowvalue, sort_no)
         VALUES (?, ?, ?, ?, ?)",
        req.parent_id.unwrap_or(0),
        &req.name,
        &req.code,
        req.is_lowvalue.unwrap_or(0),
        req.sort_no.unwrap_or(0),
    )?;
    Ok(ApiResponse::ok(serde_json::json!({ "id": id })))
}

// ───────── 台账检索 / CRUD ─────────

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AssetSearchReq {
    pub keyword: Option<String>,
    pub status: Option<String>,
    pub category_id: Option<i64>,
    pub dept_id: Option<i64>,
    pub page_no: Option<u32>,
    pub page_size: Option<u32>,
}

async fn search_assets(
    State(st): State<AssetState>,
    u: AuthUser,
    Json(req): Json<AssetSearchReq>,
) -> AppResult<ApiResponse<PageResult<AssetRow>>> {
    let page_no = req.page_no.unwrap_or(1).max(1);
    let page_size = req.page_size.unwrap_or(20).clamp(1, 200);
    let offset = (page_no - 1) * page_size;

    let mut cond = String::from(" WHERE deleted_at IS NULL");
    // 数据范围注入（item5）：按登录者范围过滤资产（本人=user_id / 部门=dept_id / 公司=company_id）。
    // 片段全内联 i64，无注入；超管/全部范围返回 None 不加限制。
    if let Some(ew) = oa_org::scope_where_for(
        &st.pool,
        u.user_id,
        &oa_common::data_scope::ScopeCols {
            id_col: "user_id",
            dept_col: Some("dept_id"),
            company_col: Some("company_id"),
        },
    )
    .await?
    {
        cond.push_str(&ew);
    }
    let mut binds: Vec<String> = vec![];
    if let Some(k) = req.keyword.as_ref().filter(|s| !s.is_empty()) {
        cond.push_str(" AND (asset_no LIKE ? OR name LIKE ? OR sn LIKE ?)");
        let like = format!("%{k}%");
        binds.push(like.clone());
        binds.push(like.clone());
        binds.push(like);
    }
    if let Some(s) = req.status.as_ref().filter(|s| !s.is_empty()) {
        cond.push_str(" AND status = ?");
        binds.push(s.clone());
    }
    if let Some(c) = req.category_id {
        cond.push_str(&format!(" AND category_id = {c}"));
    }
    if let Some(d) = req.dept_id {
        cond.push_str(&format!(" AND dept_id = {d}"));
    }

    let count_sql = format!("SELECT COUNT(*) FROM asset_ledger{cond}");
    let mut cq = sqlx::query_scalar::<_, i64>(&count_sql);
    for b in &binds {
        cq = cq.bind(b);
    }
    let total = cq.fetch_one(&st.pool).await?;

    let list_sql = format!(
        "SELECT * FROM asset_ledger{cond} ORDER BY id DESC LIMIT {page_size} OFFSET {offset}"
    );
    let mut lq = sqlx::query_as::<_, AssetRow>(&list_sql);
    for b in &binds {
        lq = lq.bind(b);
    }
    let rows = lq.fetch_all(&st.pool).await?;
    Ok(ApiResponse::ok(PageResult::new(
        page_no,
        page_size,
        total as u64,
        rows,
    )))
}

async fn get_asset(
    State(st): State<AssetState>,
    _u: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<ApiResponse<AssetRow>> {
    let row = sqlx::query_as::<_, AssetRow>(
        "SELECT * FROM asset_ledger WHERE id = ? AND deleted_at IS NULL",
    )
    .bind(id)
    .fetch_optional(&st.pool)
    .await?
    .ok_or_else(|| AppError::NotFound(format!("资产 {id} 不存在")))?;
    Ok(ApiResponse::ok(row))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AssetReq {
    pub asset_no: String,
    pub name: String,
    pub category_id: Option<i64>,
    pub category_name: Option<String>,
    pub spec: Option<String>,
    pub brand: Option<String>,
    pub model: Option<String>,
    pub sn: Option<String>,
    pub vendor: Option<String>,
    pub purchase_date: Option<String>,
    pub price: Option<f64>,
    pub company_id: Option<i64>,
    pub dept_id: Option<i64>,
    pub dept_name: Option<String>,
    pub user_id: Option<i64>,
    pub user_name: Option<String>,
    pub location: Option<String>,
    pub warranty_until: Option<String>,
    pub next_maintain_at: Option<String>,
    pub useful_life_years: Option<i64>,
    pub remark: Option<String>,
}

async fn create_asset(
    State(st): State<AssetState>,
    u: AuthUser,
    Json(req): Json<AssetReq>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    oa_org::ensure_perm(&st.pool, u.user_id, "asset.create").await?;
    if req.asset_no.trim().is_empty() || req.name.trim().is_empty() {
        return Err(AppError::BadRequest("资产编号/名称必填".into()));
    }
    let exists: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM asset_ledger WHERE asset_no = ? AND deleted_at IS NULL",
    )
    .bind(&req.asset_no)
    .fetch_one(&st.pool)
    .await?;
    if exists > 0 {
        return Err(AppError::Business(format!(
            "资产编号 {} 已存在",
            req.asset_no
        )));
    }
    let id = oa_infra::insert_returning_id!(
        &st.pool,
        "INSERT INTO asset_ledger
            (asset_no, name, category_id, category_name, spec, brand, model, sn, vendor,
             purchase_date, price, company_id, dept_id, dept_name, user_id, user_name, location,
             status, warranty_until, next_maintain_at, useful_life_years, remark, created_by, updated_by)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?,
                 'idle', ?, ?, ?, ?, ?, ?)",
        &req.asset_no,
        &req.name,
        req.category_id,
        &req.category_name,
        &req.spec,
        &req.brand,
        &req.model,
        &req.sn,
        &req.vendor,
        &req.purchase_date,
        req.price,
        req.company_id,
        req.dept_id,
        &req.dept_name,
        req.user_id,
        &req.user_name,
        &req.location,
        &req.warranty_until,
        &req.next_maintain_at,
        req.useful_life_years,
        &req.remark,
        u.user_id,
        u.user_id,
    )?;
    Ok(ApiResponse::ok(serde_json::json!({ "id": id })))
}

async fn update_asset(
    State(st): State<AssetState>,
    u: AuthUser,
    Path(id): Path<i64>,
    Json(req): Json<AssetReq>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    oa_org::ensure_perm(&st.pool, u.user_id, "asset.update").await?;
    let n = sqlx::query(&format!(
        "UPDATE asset_ledger SET
            name = ?, category_id = ?, category_name = ?, spec = ?, brand = ?, model = ?,
            sn = ?, vendor = ?, purchase_date = ?, price = ?, dept_id = ?, dept_name = ?,
            location = ?, warranty_until = ?, next_maintain_at = ?, useful_life_years = ?, remark = ?,
            updated_by = ?, updated_at = {now}
         WHERE id = ? AND deleted_at IS NULL",
        now = oa_infra::dialect::NOW
    ))
    .bind(&req.name)
    .bind(req.category_id)
    .bind(&req.category_name)
    .bind(&req.spec)
    .bind(&req.brand)
    .bind(&req.model)
    .bind(&req.sn)
    .bind(&req.vendor)
    .bind(&req.purchase_date)
    .bind(req.price)
    .bind(req.dept_id)
    .bind(&req.dept_name)
    .bind(&req.location)
    .bind(&req.warranty_until)
    .bind(&req.next_maintain_at)
    .bind(req.useful_life_years)
    .bind(&req.remark)
    .bind(u.user_id)
    .bind(id)
    .execute(&st.pool)
    .await?
    .rows_affected();
    if n == 0 {
        return Err(AppError::NotFound(format!("资产 {id} 不存在")));
    }
    Ok(ApiResponse::ok(serde_json::json!({ "ok": true })))
}

async fn delete_asset(
    State(st): State<AssetState>,
    u: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    oa_org::ensure_perm(&st.pool, u.user_id, "asset.delete").await?;
    // 已发生流转的资产不允许删除（保留生命周期记录）
    let tf: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM asset_transfer WHERE asset_id = ?")
        .bind(id)
        .fetch_one(&st.pool)
        .await?;
    if tf > 0 {
        return Err(AppError::Business(
            "该资产已有流转记录，不可删除（可改报废）".into(),
        ));
    }
    let n = sqlx::query(&format!(
        "UPDATE asset_ledger SET deleted_at = {now}, updated_by = ?
         WHERE id = ? AND deleted_at IS NULL",
        now = oa_infra::dialect::NOW
    ))
    .bind(u.user_id)
    .bind(id)
    .execute(&st.pool)
    .await?
    .rows_affected();
    if n == 0 {
        return Err(AppError::NotFound(format!("资产 {id} 不存在")));
    }
    Ok(ApiResponse::ok(serde_json::json!({ "ok": true })))
}

// ───────── 流转（状态机） ─────────

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TransferReq {
    /// claim 领用 / return 归还 / transfer 调拨 / borrow 借用 / repair 维修 / scrap 报废
    pub action: String,
    pub to_dept_id: Option<i64>,
    pub to_dept_name: Option<String>,
    pub to_user_id: Option<i64>,
    pub to_user_name: Option<String>,
    pub remark: Option<String>,
}

/// 资产流转状态机：校验「当前状态 cur → 动作 action」是否合法（纯函数，便于单测）。
/// has_user = 领用/借用时是否指定了使用人（to_user_id 或 to_user_name 非空）。
/// 调用前已保证 cur 非 scrapped/lost。Ok 表示允许，Err 给出业务/校验错误。
fn validate_transfer(cur: &str, action: &str, has_user: bool) -> AppResult<()> {
    match action {
        "claim" | "borrow" => {
            if cur != "idle" {
                return Err(AppError::Business(
                    "资产当前不可领用/借用（需为闲置状态，请先归还）".into(),
                ));
            }
            if !has_user {
                return Err(AppError::BadRequest("领用/借用必须指定使用人".into()));
            }
        }
        "return" => {
            if cur != "in_use" && cur != "borrowed" {
                return Err(AppError::Business(
                    "资产当前不在使用/借用中，无需归还".into(),
                ));
            }
        }
        "transfer" => {
            if cur == "repair" {
                return Err(AppError::Business("维修中的资产不可调拨".into()));
            }
        }
        "repair" => {
            if cur == "repair" {
                return Err(AppError::Business("资产已在维修中".into()));
            }
        }
        // scrap：已过 scrapped/lost 守卫，任意在用状态均可报废；未知 action 交由下方 match 兜底 BadRequest
        _ => {}
    }
    Ok(())
}

async fn transfer_asset(
    State(st): State<AssetState>,
    u: AuthUser,
    Path(id): Path<i64>,
    Json(req): Json<TransferReq>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    oa_org::ensure_perm(&st.pool, u.user_id, "asset.transfer").await?;
    let asset = sqlx::query_as::<_, AssetRow>(
        "SELECT * FROM asset_ledger WHERE id = ? AND deleted_at IS NULL",
    )
    .bind(id)
    .fetch_optional(&st.pool)
    .await?
    .ok_or_else(|| AppError::NotFound(format!("资产 {id} 不存在")))?;

    if asset.status == "scrapped" || asset.status == "lost" {
        return Err(AppError::Business("资产已报废/丢失，不可再流转".into()));
    }

    // 状态机转移合法性校验（抽成纯函数 validate_transfer 便于单测）：只用下方 match 把 action
    // 映射到目标状态是不够的，必须校验「当前状态 → 该动作」是否合法，否则可：对已 in_use 资产再次
    // claim（覆盖原使用人、记录丢失）、对 repair 中资产调拨、对 idle 资产「归还」等非法流转。
    let has_user =
        req.to_user_id.is_some() || !req.to_user_name.as_deref().unwrap_or("").trim().is_empty();
    validate_transfer(asset.status.as_str(), &req.action, has_user)?;

    // 依行为决定目标状态与归属变更
    let (new_status, set_user, set_dept): (&str, bool, bool) = match req.action.as_str() {
        "claim" => ("in_use", true, true),
        "return" => ("idle", true, false),
        "transfer" => (asset.status.as_str(), false, true),
        "borrow" => ("borrowed", true, true),
        "repair" => ("repair", false, false),
        "scrap" => ("scrapped", false, false),
        // 盘点调整（item22）：状态/归属不变，仅记录盘点事件 + 刷新 last_inventory_at
        "inventory-adj" => (asset.status.as_str(), false, false),
        other => {
            return Err(AppError::BadRequest(format!("未知流转行为: {other}")));
        }
    };

    let mut tx = st.pool.begin().await?;

    sqlx::query(
        "INSERT INTO asset_transfer
            (asset_id, action, from_dept_id, to_dept_id, from_user_id, to_user_id, remark, operator_id)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(id)
    .bind(&req.action)
    .bind(asset.dept_id)
    .bind(req.to_dept_id)
    .bind(asset.user_id)
    .bind(req.to_user_id)
    .bind(&req.remark)
    .bind(u.user_id)
    .execute(&mut *tx)
    .await?;

    // 归还/报废清空使用人；领用/借用设使用人
    let (user_id, user_name): (Option<i64>, Option<String>) =
        if req.action == "return" || req.action == "scrap" {
            (None, None)
        } else if set_user {
            (req.to_user_id, req.to_user_name.clone())
        } else {
            (asset.user_id, asset.user_name.clone())
        };
    let (dept_id, dept_name): (Option<i64>, Option<String>) = if set_dept {
        (
            req.to_dept_id.or(asset.dept_id),
            req.to_dept_name.clone().or(asset.dept_name.clone()),
        )
    } else {
        (asset.dept_id, asset.dept_name.clone())
    };

    sqlx::query(
        &format!("UPDATE asset_ledger SET status = ?, user_id = ?, user_name = ?, dept_id = ?, dept_name = ?,
            updated_by = ?, updated_at = {now}
         WHERE id = ?", now = oa_infra::dialect::NOW),
    )
    .bind(new_status)
    .bind(user_id)
    .bind(&user_name)
    .bind(dept_id)
    .bind(&dept_name)
    .bind(u.user_id)
    .bind(id)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(ApiResponse::ok(
        serde_json::json!({ "ok": true, "status": new_status }),
    ))
}

async fn asset_timeline(
    State(st): State<AssetState>,
    _u: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<ApiResponse<Vec<TransferRow>>> {
    let rows = sqlx::query_as::<_, TransferRow>(
        "SELECT id, asset_id, action, from_dept_id, to_dept_id, from_user_id, to_user_id,
                remark, operator_id, acted_at
         FROM asset_transfer WHERE asset_id = ? ORDER BY id DESC",
    )
    .bind(id)
    .fetch_all(&st.pool)
    .await?;
    Ok(ApiResponse::ok(rows))
}

// ───────── 统计 / 预警 ─────────

async fn asset_stats(
    State(st): State<AssetState>,
    _u: AuthUser,
) -> AppResult<ApiResponse<serde_json::Value>> {
    let total: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM asset_ledger WHERE deleted_at IS NULL")
            .fetch_one(&st.pool)
            .await?;
    let total_value: Option<f64> =
        sqlx::query_scalar("SELECT SUM(price) FROM asset_ledger WHERE deleted_at IS NULL")
            .fetch_one(&st.pool)
            .await?;
    let by_status: Vec<(String, i64)> = sqlx::query_as(
        "SELECT status, COUNT(*) FROM asset_ledger WHERE deleted_at IS NULL GROUP BY status",
    )
    .fetch_all(&st.pool)
    .await?;
    let by_category: Vec<(Option<String>, i64)> = sqlx::query_as(
        "SELECT category_name, COUNT(*) FROM asset_ledger WHERE deleted_at IS NULL GROUP BY category_name",
    )
    .fetch_all(&st.pool)
    .await?;
    // 部门资产分布（item24）
    let by_dept: Vec<(Option<String>, i64)> = sqlx::query_as(
        "SELECT dept_name, COUNT(*) FROM asset_ledger WHERE deleted_at IS NULL GROUP BY dept_name",
    )
    .fetch_all(&st.pool)
    .await?;
    // 折旧/损耗（item24）：直线法近似——已报废资产原值合计视为损耗
    let depreciation: Option<f64> = sqlx::query_scalar(
        "SELECT SUM(price) FROM asset_ledger WHERE deleted_at IS NULL AND status = 'scrapped'",
    )
    .fetch_one(&st.pool)
    .await?;
    Ok(ApiResponse::ok(serde_json::json!({
        "total": total,
        "totalValue": total_value.unwrap_or(0.0),
        "depreciation": depreciation.unwrap_or(0.0),
        "byStatus": by_status.into_iter().map(|(k, v)| serde_json::json!({"status": k, "count": v})).collect::<Vec<_>>(),
        "byCategory": by_category.into_iter().map(|(k, v)| serde_json::json!({"category": k.unwrap_or_else(|| "未分类".into()), "count": v})).collect::<Vec<_>>(),
        "byDept": by_dept.into_iter().map(|(k, v)| serde_json::json!({"dept": k.unwrap_or_else(|| "未分配".into()), "count": v})).collect::<Vec<_>>(),
    })))
}

async fn asset_alerts(
    State(st): State<AssetState>,
    _u: AuthUser,
) -> AppResult<ApiResponse<serde_json::Value>> {
    // 闲置 >= 90 天（按 updated_at 近似）
    let idle = sqlx::query_as::<_, AssetRow>(&format!(
        "SELECT * FROM asset_ledger
         WHERE deleted_at IS NULL AND status = 'idle' AND updated_at <= {d_now_m90}
         ORDER BY updated_at LIMIT 100",
        d_now_m90 = oa_infra::dialect::now_days(-90)
    ))
    .fetch_all(&st.pool)
    .await?;
    // 保修 7 天内到期
    let warranty = sqlx::query_as::<_, AssetRow>(&format!(
        "SELECT * FROM asset_ledger
         WHERE deleted_at IS NULL AND warranty_until IS NOT NULL
           AND warranty_until <= {d_today_p7}
           AND warranty_until >= {today}
         ORDER BY warranty_until LIMIT 100",
        d_today_p7 = oa_infra::dialect::today_days(7),
        today = oa_infra::dialect::TODAY
    ))
    .fetch_all(&st.pool)
    .await?;
    // 维修/保养 7 天内到期（item23：next_maintain_at）
    let maintain = sqlx::query_as::<_, AssetRow>(&format!(
        "SELECT * FROM asset_ledger
         WHERE deleted_at IS NULL AND next_maintain_at IS NOT NULL
           AND next_maintain_at <= {d_today_p7} AND next_maintain_at >= {today}
         ORDER BY next_maintain_at LIMIT 100",
        d_today_p7 = oa_infra::dialect::today_days(7),
        today = oa_infra::dialect::TODAY
    ))
    .fetch_all(&st.pool)
    .await?;
    // 报废到期（item13 / P3-E1）：采购时间 + 使用年限 临近(30 天内/已过)且未报废。
    // 逐行日期相加用 Rust 计算（采购年 + useful_life_years），双轨(SQLite/MySQL)均稳，避免 SQL 方言差异。
    let candidates = sqlx::query_as::<_, AssetRow>(
        "SELECT * FROM asset_ledger
         WHERE deleted_at IS NULL AND status != 'scrapped'
           AND purchase_date IS NOT NULL AND useful_life_years IS NOT NULL
         ORDER BY purchase_date LIMIT 500",
    )
    .fetch_all(&st.pool)
    .await?;
    let threshold = (chrono::Local::now() + chrono::Duration::days(30))
        .format("%Y-%m-%d")
        .to_string();
    let scrap_due: Vec<&AssetRow> = candidates
        .iter()
        .filter(|a| {
            let (Some(pd), Some(yrs)) = (a.purchase_date.as_deref(), a.useful_life_years) else {
                return false;
            };
            // 采购日期取前 10 位 YYYY-MM-DD，年份 + 使用年限 得报废日期；字典序比较即日期比较。
            match pd.get(0..4).and_then(|y| y.parse::<i64>().ok()) {
                Some(year) => {
                    let scrap_date = format!("{}{}", year + yrs, &pd[4..10.min(pd.len())]);
                    scrap_date <= threshold
                }
                None => false,
            }
        })
        .collect();
    Ok(ApiResponse::ok(serde_json::json!({
        "idleOver90d": idle,
        "warrantyExpiring": warranty,
        "maintainDue": maintain,
        "scrapDue": scrap_due,
    })))
}

#[cfg(test)]
mod tests {
    use super::validate_transfer;

    #[test]
    fn claim_requires_idle_and_user() {
        // 闲置 + 有使用人 → 允许
        assert!(validate_transfer("idle", "claim", true).is_ok());
        assert!(validate_transfer("idle", "borrow", true).is_ok());
        // 闲置但无使用人 → BadRequest
        assert!(validate_transfer("idle", "claim", false).is_err());
        // 已在用再次领用 → 拒绝（防覆盖原使用人）
        assert!(validate_transfer("in_use", "claim", true).is_err());
        assert!(validate_transfer("borrowed", "borrow", true).is_err());
        assert!(validate_transfer("repair", "claim", true).is_err());
    }

    #[test]
    fn return_requires_in_use_or_borrowed() {
        assert!(validate_transfer("in_use", "return", false).is_ok());
        assert!(validate_transfer("borrowed", "return", false).is_ok());
        // 闲置资产「归还」无意义 → 拒绝
        assert!(validate_transfer("idle", "return", false).is_err());
        assert!(validate_transfer("repair", "return", false).is_err());
    }

    #[test]
    fn transfer_blocked_only_for_repair() {
        assert!(validate_transfer("in_use", "transfer", false).is_ok());
        assert!(validate_transfer("idle", "transfer", false).is_ok());
        assert!(validate_transfer("borrowed", "transfer", false).is_ok());
        // 维修中不可调拨
        assert!(validate_transfer("repair", "transfer", false).is_err());
    }

    #[test]
    fn repair_not_when_already_repair() {
        assert!(validate_transfer("in_use", "repair", false).is_ok());
        assert!(validate_transfer("idle", "repair", false).is_ok());
        assert!(validate_transfer("repair", "repair", false).is_err());
    }

    #[test]
    fn scrap_and_unknown_pass_validation() {
        // scrap：已过 scrapped/lost 守卫，任意在用状态均可报废
        assert!(validate_transfer("in_use", "scrap", false).is_ok());
        assert!(validate_transfer("idle", "scrap", false).is_ok());
        // 未知 action 在此处放行，交由下游 match 返回 BadRequest
        assert!(validate_transfer("idle", "teleport", false).is_ok());
        // 盘点调整（item22）：任意状态均可盘点，validate 放行
        assert!(validate_transfer("in_use", "inventory-adj", false).is_ok());
        assert!(validate_transfer("idle", "inventory-adj", false).is_ok());
    }
}
