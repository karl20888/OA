//! 请假业务模块（W6 业务回写示意）
//! 数据由 outbox_consumer 在归档 flow.approved + process_key=leave 时写入 biz_leave_record。
use axum::{
    extract::{Query, State},
    routing::get,
    Router,
};
use oa_auth::AuthUser;
use oa_common::{ApiResponse, AppResult, PageResult};
use oa_infra::DbPool;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Clone)]
pub struct LeaveState {
    pub pool: DbPool,
}

pub fn leave_router(pool: DbPool) -> Router {
    Router::new()
        .route("/leaves", get(list_leaves))
        .route("/expenses", get(list_expenses))
        .route("/overtimes", get(list_overtimes))
        .route("/records", get(list_generic))
        .with_state(LeaveState { pool })
}

#[derive(Debug, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct GenericRow {
    pub id: i64,
    pub instance_id: String,
    pub process_key: String,
    pub business_key: Option<String>,
    pub applicant_id: Option<i64>,
    pub applicant_username: Option<String>,
    pub outcome: Option<String>,
    pub payload: String,
    pub approved_at: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GenericListQuery {
    #[serde(default)]
    pub scope: Option<String>,
    pub process_key: Option<String>,
    /// 真分页：页码（从 1 起）。给了 page/pageSize 则走 OFFSET 分页并返回 total。
    pub page: Option<i64>,
    /// 真分页：每页条数（1..200）。
    pub page_size: Option<i64>,
    /// 兼容旧调用：未传 page 时按 limit 取前 N 条（page=1、pageSize=limit）。
    pub limit: Option<i64>,
}

/// GET /biz/records —— 通用业务归档记录，真分页（PageResult{records,total,pageNo,pageSize}）。
/// scope=mine 仅本人(applicant_id)；scope=all 全部；processKey 过滤。
async fn list_generic(
    State(st): State<LeaveState>,
    AuthUser { user_id, .. }: AuthUser,
    Query(q): Query<GenericListQuery>,
) -> AppResult<ApiResponse<PageResult<GenericRow>>> {
    let scope = q.scope.as_deref().unwrap_or("mine");
    let me_filter = scope != "all";
    let pk = q.process_key.as_deref();

    // 分页参数：page/pageSize 优先；未传 page 时回退 limit（page=1, pageSize=limit）兼容旧调用。
    let page_no = q.page.unwrap_or(1).max(1);
    let page_size = q.page_size.or(q.limit).unwrap_or(20).clamp(1, 200);
    let offset = (page_no - 1) * page_size;

    // 动态拼 WHERE：mine → applicant_id=?；processKey → process_key=?。绑定顺序与片段一致。
    let mut where_sql = String::new();
    if me_filter {
        where_sql.push_str(" WHERE applicant_id = ?");
        if pk.is_some() {
            where_sql.push_str(" AND process_key = ?");
        }
    } else if pk.is_some() {
        where_sql.push_str(" WHERE process_key = ?");
    }

    // ── total ──
    let count_sql = format!("SELECT COUNT(*) FROM biz_generic_record{where_sql}");
    let mut count_q = sqlx::query_scalar::<_, i64>(&count_sql);
    if me_filter {
        count_q = count_q.bind(user_id);
    }
    if let Some(p) = pk {
        count_q = count_q.bind(p);
    }
    let total: i64 = count_q.fetch_one(&st.pool).await?;

    // ── records ──
    let data_sql = format!(
        "SELECT id, instance_id, process_key, business_key, applicant_id, applicant_username,
                outcome, payload, approved_at
         FROM biz_generic_record{where_sql} ORDER BY id DESC LIMIT ? OFFSET ?"
    );
    let mut data_q = sqlx::query_as::<_, GenericRow>(&data_sql);
    if me_filter {
        data_q = data_q.bind(user_id);
    }
    if let Some(p) = pk {
        data_q = data_q.bind(p);
    }
    let rows = data_q
        .bind(page_size)
        .bind(offset)
        .fetch_all(&st.pool)
        .await?;

    Ok(ApiResponse::ok(PageResult::new(
        page_no as u32,
        page_size as u32,
        total as u64,
        rows,
    )))
}

#[derive(Debug, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct OvertimeRow {
    pub id: i64,
    pub instance_id: String,
    pub business_key: Option<String>,
    pub applicant_id: Option<i64>,
    pub applicant_username: Option<String>,
    pub hours: Option<f64>,
    pub reason: Option<String>,
    pub ot_date: Option<String>,
    pub outcome: Option<String>,
    pub approved_at: String,
}

async fn list_overtimes(
    State(st): State<LeaveState>,
    AuthUser { user_id, .. }: AuthUser,
    Query(q): Query<LeaveListQuery>,
) -> AppResult<ApiResponse<Vec<OvertimeRow>>> {
    let limit = q.limit.unwrap_or(50).clamp(1, 500);
    let scope = q.scope.as_deref().unwrap_or("mine");
    let rows = if scope == "all" {
        sqlx::query_as::<_, OvertimeRow>(
            "SELECT id, instance_id, business_key, applicant_id, applicant_username,
                    hours, reason, ot_date, outcome, approved_at
             FROM biz_overtime_record ORDER BY id DESC LIMIT ?",
        )
        .bind(limit)
        .fetch_all(&st.pool)
        .await?
    } else {
        sqlx::query_as::<_, OvertimeRow>(
            "SELECT id, instance_id, business_key, applicant_id, applicant_username,
                    hours, reason, ot_date, outcome, approved_at
             FROM biz_overtime_record WHERE applicant_id = ? ORDER BY id DESC LIMIT ?",
        )
        .bind(user_id)
        .bind(limit)
        .fetch_all(&st.pool)
        .await?
    };
    Ok(ApiResponse::ok(rows))
}

#[derive(Debug, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct ExpenseRow {
    pub id: i64,
    pub instance_id: String,
    pub business_key: Option<String>,
    pub applicant_id: Option<i64>,
    pub applicant_username: Option<String>,
    pub amount: Option<f64>,
    pub category: Option<String>,
    pub title: Option<String>,
    pub outcome: Option<String>,
    pub approved_at: String,
}

async fn list_expenses(
    State(st): State<LeaveState>,
    AuthUser { user_id, .. }: AuthUser,
    Query(q): Query<LeaveListQuery>,
) -> AppResult<ApiResponse<Vec<ExpenseRow>>> {
    let limit = q.limit.unwrap_or(50).clamp(1, 500);
    let scope = q.scope.as_deref().unwrap_or("mine");
    let rows = if scope == "all" {
        sqlx::query_as::<_, ExpenseRow>(
            "SELECT id, instance_id, business_key, applicant_id, applicant_username,
                    amount, category, title, outcome, approved_at
             FROM biz_expense_record ORDER BY id DESC LIMIT ?",
        )
        .bind(limit)
        .fetch_all(&st.pool)
        .await?
    } else {
        sqlx::query_as::<_, ExpenseRow>(
            "SELECT id, instance_id, business_key, applicant_id, applicant_username,
                    amount, category, title, outcome, approved_at
             FROM biz_expense_record WHERE applicant_id = ? ORDER BY id DESC LIMIT ?",
        )
        .bind(user_id)
        .bind(limit)
        .fetch_all(&st.pool)
        .await?
    };
    Ok(ApiResponse::ok(rows))
}

#[derive(Debug, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct LeaveRow {
    pub id: i64,
    pub instance_id: String,
    pub business_key: Option<String>,
    pub applicant_id: Option<i64>,
    pub applicant_username: Option<String>,
    pub days: Option<f64>,
    pub reason: Option<String>,
    pub outcome: Option<String>,
    pub approved_at: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LeaveListQuery {
    /// mine = 我的（按当前 user_id）/ all = 全部
    #[serde(default)]
    pub scope: Option<String>,
    pub limit: Option<i64>,
}

async fn list_leaves(
    State(st): State<LeaveState>,
    AuthUser { user_id, .. }: AuthUser,
    Query(q): Query<LeaveListQuery>,
) -> AppResult<ApiResponse<Vec<LeaveRow>>> {
    let limit = q.limit.unwrap_or(50).clamp(1, 500);
    let scope = q.scope.as_deref().unwrap_or("mine");

    let rows = if scope == "all" {
        sqlx::query_as::<_, LeaveRow>(
            "SELECT id, instance_id, business_key, applicant_id, applicant_username,
                    days, reason, outcome, approved_at
             FROM biz_leave_record
             ORDER BY id DESC LIMIT ?",
        )
        .bind(limit)
        .fetch_all(&st.pool)
        .await?
    } else {
        sqlx::query_as::<_, LeaveRow>(
            "SELECT id, instance_id, business_key, applicant_id, applicant_username,
                    days, reason, outcome, approved_at
             FROM biz_leave_record
             WHERE applicant_id = ?
             ORDER BY id DESC LIMIT ?",
        )
        .bind(user_id)
        .bind(limit)
        .fetch_all(&st.pool)
        .await?
    };
    Ok(ApiResponse::ok(rows))
}
