//! 请假业务模块（W6 业务回写示意）
//! 数据由 outbox_consumer 在归档 flow.approved + process_key=leave 时写入 biz_leave_record。
use axum::{
    extract::{Query, State},
    routing::get,
    Router,
};
use oa_auth::AuthUser;
use oa_common::{ApiResponse, AppResult};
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
    pub limit: Option<i64>,
}

async fn list_generic(
    State(st): State<LeaveState>,
    AuthUser { user_id, .. }: AuthUser,
    Query(q): Query<GenericListQuery>,
) -> AppResult<ApiResponse<Vec<GenericRow>>> {
    let limit = q.limit.unwrap_or(50).clamp(1, 500);
    let scope = q.scope.as_deref().unwrap_or("mine");
    let me_filter = scope != "all";
    let pk = q.process_key.as_deref();

    let rows = match (me_filter, pk) {
        (true, Some(p)) => sqlx::query_as::<_, GenericRow>(
            "SELECT id, instance_id, process_key, business_key, applicant_id, applicant_username,
                    outcome, payload, approved_at
             FROM biz_generic_record
             WHERE applicant_id = ? AND process_key = ? ORDER BY id DESC LIMIT ?",
        )
        .bind(user_id)
        .bind(p)
        .bind(limit)
        .fetch_all(&st.pool)
        .await?,
        (true, None) => sqlx::query_as::<_, GenericRow>(
            "SELECT id, instance_id, process_key, business_key, applicant_id, applicant_username,
                    outcome, payload, approved_at
             FROM biz_generic_record WHERE applicant_id = ? ORDER BY id DESC LIMIT ?",
        )
        .bind(user_id)
        .bind(limit)
        .fetch_all(&st.pool)
        .await?,
        (false, Some(p)) => sqlx::query_as::<_, GenericRow>(
            "SELECT id, instance_id, process_key, business_key, applicant_id, applicant_username,
                    outcome, payload, approved_at
             FROM biz_generic_record WHERE process_key = ? ORDER BY id DESC LIMIT ?",
        )
        .bind(p)
        .bind(limit)
        .fetch_all(&st.pool)
        .await?,
        (false, None) => sqlx::query_as::<_, GenericRow>(
            "SELECT id, instance_id, process_key, business_key, applicant_id, applicant_username,
                    outcome, payload, approved_at
             FROM biz_generic_record ORDER BY id DESC LIMIT ?",
        )
        .bind(limit)
        .fetch_all(&st.pool)
        .await?,
    };
    Ok(ApiResponse::ok(rows))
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
