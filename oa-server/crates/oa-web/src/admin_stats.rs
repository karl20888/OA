//! 管理员数据报表聚合（W9 前期）
//!
//! 数据源：`flow_event_log`（Outbox 归档表）。所有统计从这一张表跑，避免跨服务调用。
use axum::{
    extract::{Extension, Query, State},
    response::sse::{Event, KeepAlive, Sse},
    routing::get,
    Router,
};
use futures::stream::{self, Stream};
use oa_auth::{AuthUser, JwtTokenProvider};
use oa_common::{ApiResponse, AppError, AppResult};
use oa_infra::DbPool;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::FromRow;
use std::{convert::Infallible, time::Duration};

#[derive(Clone)]
pub struct AdminState {
    pub pool: DbPool,
}

pub fn admin_router(pool: DbPool) -> Router {
    Router::new()
        .route("/stats", get(stats))
        .route("/stats/stream", get(stats_stream))
        .route("/stats/trend", get(stats_trend))
        // 数据报表深化（item25）
        .route("/reports/overview", get(reports_overview))
        .route("/reports/timeout", get(reports_timeout))
        .route("/reports/run", get(reports_run))
        .route("/reports/export", get(reports_export))
        .with_state(AdminState { pool })
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct StreamQuery {
    token: Option<String>,
}

/// SSE 推送：每 5 秒发一次完整 stats JSON。
/// 浏览器端 EventSource 不能带 Authorization 头，所以用 query string `?token=...` 鉴权。
/// 鉴权失败返回 401，避免无认证大屏数据泄露。
async fn stats_stream(
    State(st): State<AdminState>,
    Extension(jwt): Extension<JwtTokenProvider>,
    Query(q): Query<StreamQuery>,
) -> Result<Sse<impl Stream<Item = Result<Event, Infallible>>>, AppError> {
    let token = q.token.as_deref().unwrap_or("").trim();
    if token.is_empty() {
        return Err(AppError::Unauthorized);
    }
    jwt.verify(token).map_err(|_| AppError::Unauthorized)?;
    let stream = stream::unfold(st.pool.clone(), move |pool| async move {
        let payload = build_stats(&pool)
            .await
            .unwrap_or_else(|_| serde_json::json!({"error":"build_failed"}));
        let event = Event::default()
            .event("stats")
            .json_data(&payload)
            .unwrap_or_else(|_| Event::default().data("{}"));
        tokio::time::sleep(Duration::from_secs(5)).await;
        Some((Ok::<_, Infallible>(event), pool))
    });
    Ok(Sse::new(stream).keep_alive(
        KeepAlive::new()
            .interval(Duration::from_secs(15))
            .text("keep-alive"),
    ))
}

#[derive(Debug, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct StatCount {
    pub label: String,
    pub count: i64,
}

#[derive(Debug, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct RecentEvent {
    pub routing_key: String,
    pub process_key: Option<String>,
    pub business_key: Option<String>,
    pub consumed_at: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
#[allow(dead_code)] // 响应结构文档化用途；实际响应体走 Value 动态构造
pub struct StatsResp {
    pub total_started: i64,
    pub total_approved: i64,
    pub total_rejected: i64,
    pub by_process: Vec<StatCount>,          // 各流程发起量
    pub approved_by_process: Vec<StatCount>, // 各流程通过量
    pub monthly_started: Vec<StatCount>,     // 近 6 个月发起量
    pub top_applicants: Vec<StatCount>,      // Top 5 申请人（按发起量）
}

async fn stats(State(st): State<AdminState>, _u: AuthUser) -> AppResult<ApiResponse<Value>> {
    let resp = build_stats(&st.pool)
        .await
        .map_err(|e| oa_common::AppError::Db(e.to_string()))?;
    Ok(ApiResponse::ok(resp))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct TrendQuery {
    days: Option<i64>,
}

/// 最近 N 天（7/30/90）按天的流程发起 / 完成趋势，后端补零成连续序列。
/// 数据源同 stats：`flow_event_log`。前端工作台折线图直接画，X 轴连续无缺口。
async fn stats_trend(
    State(st): State<AdminState>,
    _u: AuthUser,
    Query(q): Query<TrendQuery>,
) -> AppResult<ApiResponse<Value>> {
    // 仅接受 7/30/90，其余一律按 30 天。
    let days: i64 = match q.days.unwrap_or(30) {
        7 => 7,
        90 => 90,
        _ => 30,
    };
    // since = 今天往前 (days-1) 天的 0 点（date 片段，跨库由 dialect 适配）。
    let since = oa_infra::dialect::today_days(-(days - 1));

    // 复用 StatCount{label,count}：label=YYYY-MM-DD（substr 两库通用），count=COUNT(*)。
    // 分两查询而非 SUM(CASE)，避免 MySQL SUM 返回 DECIMAL 与 i64 映射不匹配。
    let started: Vec<StatCount> = sqlx::query_as(&format!(
        "SELECT substr(consumed_at,1,10) AS label, COUNT(*) as count
         FROM flow_event_log
         WHERE routing_key = 'flow.started' AND consumed_at >= {since}
         GROUP BY label"
    ))
    .fetch_all(&st.pool)
    .await
    .unwrap_or_default();

    let completed: Vec<StatCount> = sqlx::query_as(&format!(
        "SELECT substr(consumed_at,1,10) AS label, COUNT(*) as count
         FROM flow_event_log
         WHERE routing_key = 'flow.approved' AND consumed_at >= {since}
         GROUP BY label"
    ))
    .fetch_all(&st.pool)
    .await
    .unwrap_or_default();

    let sm: std::collections::HashMap<String, i64> =
        started.into_iter().map(|s| (s.label, s.count)).collect();
    let cm: std::collections::HashMap<String, i64> =
        completed.into_iter().map(|s| (s.label, s.count)).collect();

    // 后端补零：生成连续 days 天日期，缺失天填 0。
    let today = chrono::Local::now().date_naive();
    let mut out = Vec::with_capacity(days as usize);
    for i in (0..days).rev() {
        let date = today - chrono::Duration::days(i);
        let key = date.format("%Y-%m-%d").to_string();
        out.push(serde_json::json!({
            "date": key,
            "started": sm.get(&key).copied().unwrap_or(0),
            "completed": cm.get(&key).copied().unwrap_or(0),
        }));
    }
    Ok(ApiResponse::ok(serde_json::json!(out)))
}

/// 真正的统计逻辑，提取出来让 HTTP / SSE 复用。
async fn build_stats(pool: &DbPool) -> sqlx::Result<Value> {
    // 这 8 条统计查询相互独立、无数据依赖：用 tokio::join! 并发提交，
    // 把原先 8 次串行 await 的累加延迟压成「最慢的一条」。SQLite/MySQL 连接池均可并发读。
    let monthly_sql = format!(
        "SELECT {ym} as label, COUNT(*) as count
         FROM flow_event_log
         WHERE routing_key = 'flow.started'
         GROUP BY label
         ORDER BY label DESC
         LIMIT 6",
        ym = oa_infra::dialect::year_month("consumed_at")
    );
    let top_sql = format!(
        "SELECT
             COALESCE(
               {uname},
               {uid_label}
             ) as label,
             COUNT(*) as count
         FROM flow_event_log
         WHERE routing_key = 'flow.started'
         GROUP BY label
         ORDER BY count DESC
         LIMIT 5",
        uname = oa_infra::dialect::json_text("payload", "$.applicantUsername"),
        uid_label = oa_infra::dialect::concat(
            "'user-'",
            &format!(
                "COALESCE({}, '?')",
                oa_infra::dialect::json_text("payload", "$.applicantId")
            )
        )
    );

    let (
        total_started,
        total_approved,
        total_rejected,
        by_process,
        approved_by_process,
        monthly_started,
        top_applicants,
        recent_events,
    ) = tokio::join!(
        sqlx::query_scalar::<_, i64>(
            "SELECT COUNT(*) FROM flow_event_log WHERE routing_key = 'flow.started'",
        )
        .fetch_one(pool),
        sqlx::query_scalar::<_, i64>(
            "SELECT COUNT(*) FROM flow_event_log WHERE routing_key = 'flow.approved'",
        )
        .fetch_one(pool),
        sqlx::query_scalar::<_, i64>(
            "SELECT COUNT(*) FROM flow_event_log WHERE routing_key = 'flow.rejected'",
        )
        .fetch_one(pool),
        sqlx::query_as::<_, StatCount>(
            "SELECT COALESCE(process_key, 'unknown') as label, COUNT(*) as count
             FROM flow_event_log
             WHERE routing_key = 'flow.started'
             GROUP BY process_key
             ORDER BY count DESC",
        )
        .fetch_all(pool),
        sqlx::query_as::<_, StatCount>(
            "SELECT COALESCE(process_key, 'unknown') as label, COUNT(*) as count
             FROM flow_event_log
             WHERE routing_key = 'flow.approved'
             GROUP BY process_key
             ORDER BY count DESC",
        )
        .fetch_all(pool),
        sqlx::query_as::<_, StatCount>(&monthly_sql).fetch_all(pool),
        sqlx::query_as::<_, StatCount>(&top_sql).fetch_all(pool),
        sqlx::query_as::<_, RecentEvent>(
            "SELECT routing_key, process_key, business_key, consumed_at
             FROM flow_event_log
             ORDER BY id DESC
             LIMIT 20",
        )
        .fetch_all(pool),
    );

    let total_started: i64 = total_started.unwrap_or(0);
    let total_approved: i64 = total_approved.unwrap_or(0);
    let total_rejected: i64 = total_rejected.unwrap_or(0);
    let by_process: Vec<StatCount> = by_process.unwrap_or_default();
    let approved_by_process: Vec<StatCount> = approved_by_process.unwrap_or_default();
    let monthly_started: Vec<StatCount> = monthly_started.unwrap_or_default();
    let top_applicants: Vec<StatCount> = top_applicants.unwrap_or_default();
    let recent_events: Vec<RecentEvent> = recent_events.unwrap_or_default();

    let approval_rate = {
        let done = total_approved + total_rejected;
        if done > 0 {
            (total_approved as f64 / done as f64 * 100.0).round() as i64
        } else {
            0
        }
    };

    Ok(serde_json::json!({
        "totalStarted":       total_started,
        "totalApproved":      total_approved,
        "totalRejected":      total_rejected,
        "approvalRate":       approval_rate,
        "byProcess":          by_process,
        "approvedByProcess":  approved_by_process,
        "monthlyStarted":     monthly_started.into_iter().rev().collect::<Vec<_>>(),
        "topApplicants":      top_applicants,
        "recentEvents":       recent_events,
    }))
}

// ═══════════════════ 数据报表深化（item25）═══════════════════

/// 跨域数据整合总览：聚合各业务模块全量计数（需求"整合系统全量数据"）。
async fn reports_overview(
    State(st): State<AdminState>,
    _u: AuthUser,
) -> AppResult<ApiResponse<Value>> {
    async fn c(pool: &DbPool, sql: &str) -> i64 {
        sqlx::query_scalar::<_, i64>(sql)
            .fetch_one(pool)
            .await
            .unwrap_or(0)
    }
    let p = &st.pool;
    Ok(ApiResponse::ok(serde_json::json!({
        "flowStarted":  c(p, "SELECT COUNT(*) FROM flow_event_log WHERE routing_key='flow.started'").await,
        "flowApproved": c(p, "SELECT COUNT(*) FROM flow_event_log WHERE routing_key='flow.approved'").await,
        "assets":       c(p, "SELECT COUNT(*) FROM asset_ledger WHERE deleted_at IS NULL").await,
        "employees":    c(p, "SELECT COUNT(*) FROM hr_employee WHERE deleted_at IS NULL").await,
        "contracts":    c(p, "SELECT COUNT(*) FROM hr_contract").await,
        "trainings":    c(p, "SELECT COUNT(*) FROM hr_training").await,
        "docsOutgoing": c(p, "SELECT COUNT(*) FROM doc_outgoing WHERE deleted_at IS NULL").await,
        "docsIncoming": c(p, "SELECT COUNT(*) FROM doc_incoming WHERE deleted_at IS NULL").await,
        "meetings":     c(p, "SELECT COUNT(*) FROM admin_meeting").await,
        "seals":        c(p, "SELECT COUNT(*) FROM admin_seal").await,
        "vehicles":     c(p, "SELECT COUNT(*) FROM admin_vehicle").await,
        "tasks":        c(p, "SELECT COUNT(*) FROM admin_task").await,
        "attendance":   c(p, "SELECT COUNT(*) FROM hr_attendance").await,
        "integApps":    c(p, "SELECT COUNT(*) FROM integ_app").await,
    })))
}

/// 流程审批超时/积压率：未结流程占比（started - approved - rejected）/ started。
async fn reports_timeout(
    State(st): State<AdminState>,
    _u: AuthUser,
) -> AppResult<ApiResponse<Value>> {
    let p = &st.pool;
    let started: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM flow_event_log WHERE routing_key='flow.started'")
            .fetch_one(p)
            .await
            .unwrap_or(0);
    let approved: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM flow_event_log WHERE routing_key='flow.approved'")
            .fetch_one(p)
            .await
            .unwrap_or(0);
    let rejected: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM flow_event_log WHERE routing_key='flow.rejected'")
            .fetch_one(p)
            .await
            .unwrap_or(0);
    let pending = (started - approved - rejected).max(0);
    let pending_rate = if started > 0 {
        (pending as f64 / started as f64 * 100.0).round() as i64
    } else {
        0
    };
    Ok(ApiResponse::ok(serde_json::json!({
        "started": started, "approved": approved, "rejected": rejected,
        "pending": pending, "pendingRate": pending_rate,
    })))
}

/// 自定义报表白名单：(domain, groupBy) → (表, 过滤, 列)。列名取自白名单常量，杜绝注入。
fn report_source(
    domain: &str,
    group_by: &str,
) -> Option<(&'static str, &'static str, &'static str)> {
    let cfg: (&'static str, &'static str, &'static [&'static str]) = match domain {
        "asset" => (
            "asset_ledger",
            " WHERE deleted_at IS NULL",
            &["status", "category_name", "dept_name"],
        ),
        "hr" => (
            "hr_employee",
            " WHERE deleted_at IS NULL",
            &["status", "dept_name"],
        ),
        "doc" => (
            "doc_incoming",
            " WHERE deleted_at IS NULL",
            &["status", "category"],
        ),
        "flow" => ("flow_event_log", "", &["process_key", "routing_key"]),
        _ => return None,
    };
    let col = cfg.2.iter().find(|c| **c == group_by)?;
    Some((cfg.0, cfg.1, col))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RunQuery {
    domain: String,
    group_by: String,
}

/// 自定义报表运行（item25）：按白名单 domain + groupBy 分组汇总。
async fn reports_run(
    State(st): State<AdminState>,
    _u: AuthUser,
    Query(q): Query<RunQuery>,
) -> AppResult<ApiResponse<Value>> {
    let (table, filter, col) = report_source(&q.domain, &q.group_by)
        .ok_or_else(|| AppError::BadRequest("不支持的报表维度（domain/groupBy）".into()))?;
    let sql = format!(
        "SELECT COALESCE({col}, '未分类') as label, COUNT(*) as count FROM {table}{filter} GROUP BY {col} ORDER BY count DESC"
    );
    let rows = sqlx::query_as::<_, StatCount>(&sql)
        .fetch_all(&st.pool)
        .await?;
    Ok(ApiResponse::ok(serde_json::json!({
        "domain": q.domain, "groupBy": q.group_by, "rows": rows,
    })))
}

/// 自定义报表导出 CSV（item25），UTF-8 BOM。
async fn reports_export(
    State(st): State<AdminState>,
    _u: AuthUser,
    Query(q): Query<RunQuery>,
) -> AppResult<axum::response::Response> {
    let (table, filter, col) = report_source(&q.domain, &q.group_by)
        .ok_or_else(|| AppError::BadRequest("不支持的报表维度".into()))?;
    let sql = format!(
        "SELECT COALESCE({col}, '未分类') as label, COUNT(*) as count FROM {table}{filter} GROUP BY {col} ORDER BY count DESC"
    );
    let rows = sqlx::query_as::<_, StatCount>(&sql)
        .fetch_all(&st.pool)
        .await?;
    let mut csv = String::from("\u{feff}维度,数量\n");
    for r in &rows {
        csv.push_str(&format!("{},{}\n", r.label.replace(',', "，"), r.count));
    }
    axum::response::Response::builder()
        .header("Content-Type", "text/csv; charset=utf-8")
        .header(
            "Content-Disposition",
            format!(
                "attachment; filename=\"report-{}-{}.csv\"",
                q.domain, q.group_by
            ),
        )
        .body(axum::body::Body::from(csv))
        .map_err(|e| AppError::Internal(format!("构造CSV失败: {e}")))
}
