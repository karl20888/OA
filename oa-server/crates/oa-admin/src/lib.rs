//! oa-admin: 行政办公模块（需求 §3.6 / 设计文档 15）MVP。
//!
//! 覆盖：会议室 + 会议预约（含时间冲突检测）、办公用品（库存 / 申领 / 低库存预警）、统计。
//! 挂在 /api/v1/office/*（避开 /admin —— 那是流程数据报表）。
//! 后续扩展：印章台账/用印、车辆/派车/行车记录、考勤打卡/月报/申诉、日程。
use axum::{
    extract::{Path, State},
    routing::{get, post},
    Json, Router,
};
use oa_auth::AuthUser;
use oa_common::{ApiResponse, AppError, AppResult};
use oa_infra::DbPool;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Clone)]
pub struct OfficeState {
    pub pool: DbPool,
}

/// 挂到 /api/v1/office/* 下
pub fn office_router(pool: DbPool) -> Router {
    Router::new()
        .route("/rooms", get(list_rooms).post(create_room))
        .route("/meetings", get(list_meetings).post(create_meeting))
        .route("/meetings/:id/cancel", post(cancel_meeting))
        .route("/supplies", get(list_supplies).post(create_supply))
        .route("/supplies/low", get(low_supplies))
        .route("/supplies/:id/claim", post(claim_supply))
        // 印章台账（item15）
        .route("/seals", get(list_seals).post(create_seal))
        .route("/seals/:id/borrow", post(borrow_seal))
        .route("/seals/:id/return", post(return_seal))
        .route("/seals/:id/records", get(seal_records))
        .route("/seals/use-pending", get(seal_use_pending))
        .route("/seals/register-use", post(register_seal_use))
        // 车辆管理（item16）
        .route("/vehicles", get(list_vehicles).post(create_vehicle))
        .route("/vehicles/alerts", get(vehicle_alerts))
        .route("/vehicles/pending-dispatch", get(pending_dispatch))
        .route("/vehicles/dispatch", post(dispatch_vehicle))
        .route("/vehicles/:id/trips", get(list_trips).post(create_trip))
        // 日程任务（item18）
        .route("/schedules", get(list_schedules).post(create_schedule))
        .route("/tasks", get(list_tasks).post(create_task))
        .route("/tasks/overdue", get(overdue_tasks))
        .route("/tasks/:id/progress", post(update_task_progress))
        .route("/tasks/:id/accept", post(accept_task))
        .route("/stats", get(office_stats))
        .with_state(OfficeState { pool })
}

// ───────── 会议室 ─────────

#[derive(Debug, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct RoomRow {
    pub id: i64,
    pub name: String,
    pub location: Option<String>,
    pub capacity: i64,
    pub status: String,
    pub created_at: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoomReq {
    pub name: String,
    pub location: Option<String>,
    pub capacity: Option<i64>,
}

async fn list_rooms(
    State(st): State<OfficeState>,
    _u: AuthUser,
) -> AppResult<ApiResponse<Vec<RoomRow>>> {
    let rows = sqlx::query_as::<_, RoomRow>(
        "SELECT id, name, location, capacity, status, created_at FROM admin_meeting_room ORDER BY id",
    )
    .fetch_all(&st.pool)
    .await?;
    Ok(ApiResponse::ok(rows))
}

async fn create_room(
    State(st): State<OfficeState>,
    u: AuthUser,
    Json(req): Json<RoomReq>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    oa_org::ensure_perm(&st.pool, u.user_id, "office.room.write").await?;
    if req.name.trim().is_empty() {
        return Err(AppError::BadRequest("会议室名称必填".into()));
    }
    let id = oa_infra::insert_returning_id!(
        &st.pool,
        "INSERT INTO admin_meeting_room(name, location, capacity, status)
         VALUES (?, ?, ?, 'enabled')",
        &req.name,
        &req.location,
        req.capacity.unwrap_or(0),
    )?;
    Ok(ApiResponse::ok(serde_json::json!({ "id": id })))
}

// ───────── 会议预约（冲突检测） ─────────

#[derive(Debug, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct MeetingRow {
    pub id: i64,
    pub room_id: i64,
    pub room_name: Option<String>,
    pub title: String,
    pub start_time: String,
    pub end_time: String,
    pub organizer_id: Option<i64>,
    pub organizer_name: Option<String>,
    pub status: String,
    pub remark: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MeetingReq {
    pub room_id: i64,
    pub room_name: Option<String>,
    pub title: String,
    pub start_time: String,
    pub end_time: String,
    pub remark: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MeetingQuery {
    pub room_id: Option<i64>,
}

async fn list_meetings(
    State(st): State<OfficeState>,
    _u: AuthUser,
    axum::extract::Query(q): axum::extract::Query<MeetingQuery>,
) -> AppResult<ApiResponse<Vec<MeetingRow>>> {
    let rows = if let Some(rid) = q.room_id {
        sqlx::query_as::<_, MeetingRow>(
            "SELECT id, room_id, room_name, title, start_time, end_time, organizer_id, organizer_name, status, remark, created_at
             FROM admin_meeting WHERE room_id = ? ORDER BY start_time DESC LIMIT 500",
        )
        .bind(rid)
        .fetch_all(&st.pool)
        .await?
    } else {
        sqlx::query_as::<_, MeetingRow>(
            "SELECT id, room_id, room_name, title, start_time, end_time, organizer_id, organizer_name, status, remark, created_at
             FROM admin_meeting ORDER BY start_time DESC LIMIT 500",
        )
        .fetch_all(&st.pool)
        .await?
    };
    Ok(ApiResponse::ok(rows))
}

async fn create_meeting(
    State(st): State<OfficeState>,
    u: AuthUser,
    Json(req): Json<MeetingReq>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    oa_org::ensure_perm(&st.pool, u.user_id, "office.meeting.write").await?;
    if req.title.trim().is_empty() || req.start_time.is_empty() || req.end_time.is_empty() {
        return Err(AppError::BadRequest("标题/起止时间必填".into()));
    }
    if req.end_time <= req.start_time {
        return Err(AppError::BadRequest("结束时间须晚于开始时间".into()));
    }
    // 冲突检测 + 插入合成单条原子语句 INSERT ... SELECT ... WHERE NOT EXISTS：
    // 把「检查重叠」与「写入」放进同一条 SQL，消除原先 COUNT 与 INSERT 之间的 TOCTOU 窗口
    // （并发同会议室同时段双订）。rows_affected/返回行为 0 即冲突。重叠判据不变：
    // 同会议室、status='booked'、start_time < 新end 且 end_time > 新start（半开区间，相接不算冲突）。
    const INSERT_IF_FREE: &str = "INSERT INTO admin_meeting(room_id, room_name, title, start_time, end_time, organizer_id, organizer_name, status, remark, created_by)
         SELECT ?, ?, ?, ?, ?, ?, ?, 'booked', ?, ?
         WHERE NOT EXISTS (
             SELECT 1 FROM admin_meeting
             WHERE room_id = ? AND status = 'booked' AND start_time < ? AND end_time > ?
         )";
    let conflict_err = || AppError::Business("该会议室在此时间段已被预约（冲突检测）".into());

    #[cfg(feature = "mysql")]
    let id: i64 = {
        let res = sqlx::query(INSERT_IF_FREE)
            .bind(req.room_id)
            .bind(&req.room_name)
            .bind(&req.title)
            .bind(&req.start_time)
            .bind(&req.end_time)
            .bind(u.user_id)
            .bind(&u.username)
            .bind(&req.remark)
            .bind(u.user_id)
            .bind(req.room_id)
            .bind(&req.end_time)
            .bind(&req.start_time)
            .execute(&st.pool)
            .await?;
        if res.rows_affected() == 0 {
            return Err(conflict_err());
        }
        res.last_insert_id() as i64
    };
    #[cfg(not(feature = "mysql"))]
    let id: i64 = {
        let sql = format!("{INSERT_IF_FREE} RETURNING id");
        let row = sqlx::query(&sql)
            .bind(req.room_id)
            .bind(&req.room_name)
            .bind(&req.title)
            .bind(&req.start_time)
            .bind(&req.end_time)
            .bind(u.user_id)
            .bind(&u.username)
            .bind(&req.remark)
            .bind(u.user_id)
            .bind(req.room_id)
            .bind(&req.end_time)
            .bind(&req.start_time)
            .fetch_optional(&st.pool)
            .await?;
        match row {
            Some(r) => sqlx::Row::get(&r, "id"),
            None => return Err(conflict_err()),
        }
    };
    Ok(ApiResponse::ok(serde_json::json!({ "id": id })))
}

async fn cancel_meeting(
    State(st): State<OfficeState>,
    u: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    oa_org::ensure_perm(&st.pool, u.user_id, "office.meeting.write").await?;
    let n = sqlx::query("UPDATE admin_meeting SET status = 'cancelled' WHERE id = ?")
        .bind(id)
        .execute(&st.pool)
        .await?
        .rows_affected();
    if n == 0 {
        return Err(AppError::NotFound(format!("会议 {id} 不存在")));
    }
    Ok(ApiResponse::ok(serde_json::json!({ "ok": true })))
}

// ───────── 办公用品 ─────────

#[derive(Debug, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct SupplyRow {
    pub id: i64,
    pub sku: String,
    pub name: String,
    pub category: Option<String>,
    pub unit: Option<String>,
    pub stock: i64,
    pub low_threshold: i64,
    pub created_at: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SupplyReq {
    pub sku: String,
    pub name: String,
    pub category: Option<String>,
    pub unit: Option<String>,
    pub stock: Option<i64>,
    pub low_threshold: Option<i64>,
}

async fn list_supplies(
    State(st): State<OfficeState>,
    _u: AuthUser,
) -> AppResult<ApiResponse<Vec<SupplyRow>>> {
    let rows = sqlx::query_as::<_, SupplyRow>(
        "SELECT id, sku, name, category, unit, stock, low_threshold, created_at
         FROM admin_supply ORDER BY id",
    )
    .fetch_all(&st.pool)
    .await?;
    Ok(ApiResponse::ok(rows))
}

/// 低库存预警：stock <= low_threshold。
async fn low_supplies(
    State(st): State<OfficeState>,
    _u: AuthUser,
) -> AppResult<ApiResponse<Vec<SupplyRow>>> {
    let rows = sqlx::query_as::<_, SupplyRow>(
        "SELECT id, sku, name, category, unit, stock, low_threshold, created_at
         FROM admin_supply WHERE stock <= low_threshold ORDER BY stock",
    )
    .fetch_all(&st.pool)
    .await?;
    Ok(ApiResponse::ok(rows))
}

async fn create_supply(
    State(st): State<OfficeState>,
    u: AuthUser,
    Json(req): Json<SupplyReq>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    oa_org::ensure_perm(&st.pool, u.user_id, "office.supply.write").await?;
    if req.sku.trim().is_empty() || req.name.trim().is_empty() {
        return Err(AppError::BadRequest("SKU/名称必填".into()));
    }
    let exists: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM admin_supply WHERE sku = ?")
        .bind(&req.sku)
        .fetch_one(&st.pool)
        .await?;
    if exists > 0 {
        return Err(AppError::Business(format!("SKU {} 已存在", req.sku)));
    }
    let id = oa_infra::insert_returning_id!(
        &st.pool,
        "INSERT INTO admin_supply(sku, name, category, unit, stock, low_threshold)
         VALUES (?, ?, ?, ?, ?, ?)",
        &req.sku,
        &req.name,
        &req.category,
        req.unit.as_deref().unwrap_or("个"),
        req.stock.unwrap_or(0),
        req.low_threshold.unwrap_or(10),
    )?;
    Ok(ApiResponse::ok(serde_json::json!({ "id": id })))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClaimReq {
    pub qty: i64,
    pub remark: Option<String>,
}

/// 申领：校验库存充足 → 事务内扣减库存 + 写申领记录。
async fn claim_supply(
    State(st): State<OfficeState>,
    u: AuthUser,
    Path(id): Path<i64>,
    Json(req): Json<ClaimReq>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    oa_org::ensure_perm(&st.pool, u.user_id, "office.supply.write").await?;
    if req.qty <= 0 {
        return Err(AppError::BadRequest("申领数量须大于 0".into()));
    }
    let supply = sqlx::query_as::<_, SupplyRow>(
        "SELECT id, sku, name, category, unit, stock, low_threshold, created_at FROM admin_supply WHERE id = ?",
    )
    .bind(id)
    .fetch_optional(&st.pool)
    .await?
    .ok_or_else(|| AppError::NotFound(format!("用品 {id} 不存在")))?;
    if supply.stock < req.qty {
        return Err(AppError::Business(format!(
            "库存不足（现有 {}，申领 {}）",
            supply.stock, req.qty
        )));
    }

    let mut tx = st.pool.begin().await?;
    // 库存守卫下沉到 UPDATE 的 WHERE stock >= qty：让「检查 + 扣减」在单条语句内原子完成，
    // rows_affected == 0 即并发下库存已被他人扣到不足，回滚以避免超发 / 负库存（消除 TOCTOU）。
    let upd = sqlx::query("UPDATE admin_supply SET stock = stock - ? WHERE id = ? AND stock >= ?")
        .bind(req.qty)
        .bind(id)
        .bind(req.qty)
        .execute(&mut *tx)
        .await?;
    if upd.rows_affected() == 0 {
        return Err(AppError::Business(format!(
            "库存不足（现有 {}，申领 {}）",
            supply.stock, req.qty
        )));
    }
    sqlx::query(
        "INSERT INTO admin_supply_claim(supply_id, supply_name, qty, claimant_id, claimant_name, remark)
         VALUES (?, ?, ?, ?, ?, ?)",
    )
    .bind(id)
    .bind(&supply.name)
    .bind(req.qty)
    .bind(u.user_id)
    .bind(&u.username)
    .bind(&req.remark)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;

    let remaining = supply.stock - req.qty;
    Ok(ApiResponse::ok(serde_json::json!({
        "ok": true,
        "remaining": remaining,
        "lowStock": remaining <= supply.low_threshold,
    })))
}

// ───────── 统计 ─────────

async fn office_stats(
    State(st): State<OfficeState>,
    _u: AuthUser,
) -> AppResult<ApiResponse<serde_json::Value>> {
    let rooms: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM admin_meeting_room")
        .fetch_one(&st.pool)
        .await?;
    let meetings: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM admin_meeting WHERE status = 'booked'")
            .fetch_one(&st.pool)
            .await?;
    let supplies: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM admin_supply")
        .fetch_one(&st.pool)
        .await?;
    let low: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM admin_supply WHERE stock <= low_threshold")
            .fetch_one(&st.pool)
            .await?;
    Ok(ApiResponse::ok(serde_json::json!({
        "rooms": rooms,
        "bookedMeetings": meetings,
        "supplies": supplies,
        "lowStock": low,
    })))
}

// ═══════════════════════ 印章台账（item15）═══════════════════════

#[derive(Debug, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct SealRow {
    pub id: i64,
    pub name: String,
    pub seal_type: Option<String>,
    pub keeper_name: Option<String>,
    pub status: String,
    pub location: Option<String>,
    pub remark: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SealReq {
    pub name: String,
    pub seal_type: Option<String>,
    pub keeper_name: Option<String>,
    pub location: Option<String>,
    pub remark: Option<String>,
}

async fn list_seals(
    State(st): State<OfficeState>,
    _u: AuthUser,
) -> AppResult<ApiResponse<Vec<SealRow>>> {
    let rows = sqlx::query_as::<_, SealRow>(
        "SELECT id, name, seal_type, keeper_name, status, location, remark, created_at FROM admin_seal ORDER BY id DESC",
    )
    .fetch_all(&st.pool)
    .await?;
    Ok(ApiResponse::ok(rows))
}

async fn create_seal(
    State(st): State<OfficeState>,
    u: AuthUser,
    Json(req): Json<SealReq>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    oa_org::ensure_perm(&st.pool, u.user_id, "office.seal.write").await?;
    if req.name.trim().is_empty() {
        return Err(AppError::BadRequest("印章名称必填".into()));
    }
    let id = oa_infra::insert_returning_id!(
        &st.pool,
        "INSERT INTO admin_seal(name, seal_type, keeper_name, location, remark) VALUES (?, ?, ?, ?, ?)",
        &req.name,
        &req.seal_type,
        &req.keeper_name,
        &req.location,
        &req.remark,
    )?;
    Ok(ApiResponse::ok(serde_json::json!({ "id": id })))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BorrowReq {
    pub borrower_name: Option<String>,
    pub purpose: Option<String>,
    pub expect_return_at: Option<String>,
    pub file_attachment_id: Option<i64>,
}

#[derive(Debug, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct BorrowRow {
    pub id: i64,
    pub borrower_name: Option<String>,
    pub purpose: Option<String>,
    pub borrow_at: String,
    pub returned_at: Option<String>,
    pub status: String,
    pub instance_id: Option<String>,
    pub file_attachment_id: Option<i64>,
}

/// 借用（item15）：印章 normal→borrowed（并发守卫），记借用流水。
async fn borrow_seal(
    State(st): State<OfficeState>,
    u: AuthUser,
    Path(id): Path<i64>,
    Json(req): Json<BorrowReq>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    oa_org::ensure_perm(&st.pool, u.user_id, "office.seal.write").await?;
    let mut tx = st.pool.begin().await?;
    let n =
        sqlx::query("UPDATE admin_seal SET status = 'borrowed' WHERE id = ? AND status = 'normal'")
            .bind(id)
            .execute(&mut *tx)
            .await?
            .rows_affected();
    if n == 0 {
        return Err(AppError::Business("印章不存在或已被借出".into()));
    }
    sqlx::query(
        "INSERT INTO admin_seal_borrow(seal_id, borrower_name, purpose, expect_return_at, file_attachment_id) VALUES (?, ?, ?, ?, ?)",
    )
    .bind(id)
    .bind(&req.borrower_name)
    .bind(&req.purpose)
    .bind(&req.expect_return_at)
    .bind(req.file_attachment_id)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(ApiResponse::ok(serde_json::json!({ "ok": true })))
}

/// 归还（item15）：印章 borrowed→normal，最近借用流水置 returned。
async fn return_seal(
    State(st): State<OfficeState>,
    u: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    oa_org::ensure_perm(&st.pool, u.user_id, "office.seal.write").await?;
    let mut tx = st.pool.begin().await?;
    sqlx::query("UPDATE admin_seal SET status = 'normal' WHERE id = ?")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    sqlx::query(&format!(
        "UPDATE admin_seal_borrow SET status = 'returned', returned_at = {now}
         WHERE seal_id = ? AND status = 'borrowing'",
        now = oa_infra::dialect::NOW
    ))
    .bind(id)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(ApiResponse::ok(serde_json::json!({ "ok": true })))
}

/// 用印记录溯源（item15）。
async fn seal_records(
    State(st): State<OfficeState>,
    _u: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<ApiResponse<Vec<BorrowRow>>> {
    let rows = sqlx::query_as::<_, BorrowRow>(
        "SELECT id, borrower_name, purpose, borrow_at, returned_at, status, instance_id, file_attachment_id
         FROM admin_seal_borrow WHERE seal_id = ? ORDER BY id DESC",
    )
    .bind(id)
    .fetch_all(&st.pool)
    .await?;
    Ok(ApiResponse::ok(rows))
}

// ── 用印登记溯源（P3-E2 / item8）──
// 用印申请已走 Flowable(seal-apply→biz_seal_record);补「批准后用印登记」:
// 从已批准申请登记用印(指定印章+用印文件)→ 落 admin_seal_borrow(instance_id 关联、可溯源)。

#[derive(Debug, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct SealUsePendingRow {
    pub id: i64,
    pub instance_id: String,
    pub applicant_username: Option<String>,
    pub seal_type: Option<String>,
    pub file_name: Option<String>,
    pub copies: Option<i64>,
    pub reason: Option<String>,
    pub approved_at: String,
}

/// 待用印登记队列：已批准(outcome='approve')但尚未登记用印的申请。
async fn seal_use_pending(
    State(st): State<OfficeState>,
    _u: AuthUser,
) -> AppResult<ApiResponse<Vec<SealUsePendingRow>>> {
    let rows = sqlx::query_as::<_, SealUsePendingRow>(
        "SELECT id, instance_id, applicant_username, seal_type, file_name, copies, reason, approved_at
         FROM biz_seal_record
         WHERE outcome = 'approve'
           AND instance_id NOT IN (SELECT instance_id FROM admin_seal_borrow WHERE instance_id IS NOT NULL)
         ORDER BY id DESC",
    )
    .fetch_all(&st.pool)
    .await?;
    Ok(ApiResponse::ok(rows))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RegisterUseReq {
    pub instance_id: String,
    pub seal_id: i64,
    pub file_attachment_id: Option<i64>,
}

/// 用印登记：把已批准用印申请登记到某印章 → 生成用印记录(instance_id 关联、附用印文件)。
async fn register_seal_use(
    State(st): State<OfficeState>,
    u: AuthUser,
    Json(req): Json<RegisterUseReq>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    oa_org::ensure_perm(&st.pool, u.user_id, "office.seal.write").await?;
    // 1. 用印申请须存在且已批准
    let rec = sqlx::query_as::<_, SealUsePendingRow>(
        "SELECT id, instance_id, applicant_username, seal_type, file_name, copies, reason, approved_at
         FROM biz_seal_record WHERE instance_id = ? AND outcome = 'approve'",
    )
    .bind(&req.instance_id)
    .fetch_optional(&st.pool)
    .await?
    .ok_or_else(|| AppError::Business("用印申请不存在或未批准".into()))?;
    // 2. 不可重复登记
    let exists: Option<i64> =
        sqlx::query_scalar("SELECT id FROM admin_seal_borrow WHERE instance_id = ? LIMIT 1")
            .bind(&req.instance_id)
            .fetch_optional(&st.pool)
            .await?;
    if exists.is_some() {
        return Err(AppError::Business("该用印申请已登记".into()));
    }
    // 3. 印章须存在
    let seal_ok: Option<i64> = sqlx::query_scalar("SELECT id FROM admin_seal WHERE id = ?")
        .bind(req.seal_id)
        .fetch_optional(&st.pool)
        .await?;
    if seal_ok.is_none() {
        return Err(AppError::Business("印章不存在".into()));
    }
    // 4. 落用印记录（溯源：申请人/事由/用印文件/关联流程）。用印为瞬时动作,直接置 returned 完成。
    sqlx::query(&format!(
        "INSERT INTO admin_seal_borrow(seal_id, borrower_name, purpose, status, returned_at, instance_id, file_attachment_id)
         VALUES (?, ?, ?, 'returned', {now}, ?, ?)",
        now = oa_infra::dialect::NOW
    ))
    .bind(req.seal_id)
    .bind(&rec.applicant_username)
    .bind(&rec.reason)
    .bind(&rec.instance_id)
    .bind(req.file_attachment_id)
    .execute(&st.pool)
    .await?;
    Ok(ApiResponse::ok(serde_json::json!({ "registered": true })))
}

// ═══════════════════════ 车辆管理（item16）═══════════════════════

#[derive(Debug, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct VehicleRow {
    pub id: i64,
    pub plate_no: String,
    pub brand: Option<String>,
    pub model: Option<String>,
    pub vehicle_type: Option<String>,
    pub status: String,
    pub driver_name: Option<String>,
    pub next_maintain_at: Option<String>,
    pub next_inspect_at: Option<String>,
    pub remark: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VehicleReq {
    pub plate_no: String,
    pub brand: Option<String>,
    pub model: Option<String>,
    pub vehicle_type: Option<String>,
    pub driver_name: Option<String>,
    pub next_maintain_at: Option<String>,
    pub next_inspect_at: Option<String>,
    pub remark: Option<String>,
}

async fn list_vehicles(
    State(st): State<OfficeState>,
    _u: AuthUser,
) -> AppResult<ApiResponse<Vec<VehicleRow>>> {
    let rows = sqlx::query_as::<_, VehicleRow>(
        "SELECT id, plate_no, brand, model, vehicle_type, status, driver_name, next_maintain_at, next_inspect_at, remark, created_at
         FROM admin_vehicle ORDER BY id DESC",
    )
    .fetch_all(&st.pool)
    .await?;
    Ok(ApiResponse::ok(rows))
}

async fn create_vehicle(
    State(st): State<OfficeState>,
    u: AuthUser,
    Json(req): Json<VehicleReq>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    oa_org::ensure_perm(&st.pool, u.user_id, "office.vehicle.write").await?;
    if req.plate_no.trim().is_empty() {
        return Err(AppError::BadRequest("车牌号必填".into()));
    }
    let id = oa_infra::insert_returning_id!(
        &st.pool,
        "INSERT INTO admin_vehicle(plate_no, brand, model, vehicle_type, driver_name, next_maintain_at, next_inspect_at, remark)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
        &req.plate_no,
        &req.brand,
        &req.model,
        &req.vehicle_type,
        &req.driver_name,
        &req.next_maintain_at,
        &req.next_inspect_at,
        &req.remark,
    )?;
    Ok(ApiResponse::ok(serde_json::json!({ "id": id })))
}

/// 保养/年检到期预警（item16，7 天内）。
async fn vehicle_alerts(
    State(st): State<OfficeState>,
    _u: AuthUser,
) -> AppResult<ApiResponse<serde_json::Value>> {
    let maintain = sqlx::query_as::<_, VehicleRow>(&format!(
        "SELECT id, plate_no, brand, model, vehicle_type, status, driver_name, next_maintain_at, next_inspect_at, remark, created_at
         FROM admin_vehicle WHERE next_maintain_at IS NOT NULL AND next_maintain_at <= {p7} AND next_maintain_at >= {today}",
        p7 = oa_infra::dialect::today_days(7), today = oa_infra::dialect::TODAY
    ))
    .fetch_all(&st.pool)
    .await?;
    let inspect = sqlx::query_as::<_, VehicleRow>(&format!(
        "SELECT id, plate_no, brand, model, vehicle_type, status, driver_name, next_maintain_at, next_inspect_at, remark, created_at
         FROM admin_vehicle WHERE next_inspect_at IS NOT NULL AND next_inspect_at <= {p7} AND next_inspect_at >= {today}",
        p7 = oa_infra::dialect::today_days(7), today = oa_infra::dialect::TODAY
    ))
    .fetch_all(&st.pool)
    .await?;
    Ok(ApiResponse::ok(
        serde_json::json!({ "maintainDue": maintain, "inspectDue": inspect }),
    ))
}

#[derive(Debug, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct TripRow {
    pub id: i64,
    pub vehicle_id: i64,
    pub applicant_name: Option<String>,
    pub use_date: Option<String>,
    pub destination: Option<String>,
    pub start_mileage: Option<i64>,
    pub end_mileage: Option<i64>,
    pub fuel_liters: Option<f64>,
    pub driver_name: Option<String>,
    pub instance_id: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TripReq {
    pub applicant_name: Option<String>,
    pub use_date: Option<String>,
    pub destination: Option<String>,
    pub start_mileage: Option<i64>,
    pub end_mileage: Option<i64>,
    pub fuel_liters: Option<f64>,
}

async fn list_trips(
    State(st): State<OfficeState>,
    _u: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<ApiResponse<Vec<TripRow>>> {
    let rows = sqlx::query_as::<_, TripRow>(
        "SELECT id, vehicle_id, applicant_name, use_date, destination, start_mileage, end_mileage, fuel_liters, driver_name, instance_id, created_at
         FROM admin_vehicle_trip WHERE vehicle_id = ? ORDER BY id DESC",
    )
    .bind(id)
    .fetch_all(&st.pool)
    .await?;
    Ok(ApiResponse::ok(rows))
}

async fn create_trip(
    State(st): State<OfficeState>,
    u: AuthUser,
    Path(id): Path<i64>,
    Json(req): Json<TripReq>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    oa_org::ensure_perm(&st.pool, u.user_id, "office.vehicle.write").await?;
    if let (Some(s), Some(e)) = (req.start_mileage, req.end_mileage) {
        if e < s {
            return Err(AppError::BadRequest("结束里程不能小于起始里程".into()));
        }
    }
    let rid = oa_infra::insert_returning_id!(
        &st.pool,
        "INSERT INTO admin_vehicle_trip(vehicle_id, applicant_name, use_date, destination, start_mileage, end_mileage, fuel_liters)
         VALUES (?, ?, ?, ?, ?, ?, ?)",
        id,
        &req.applicant_name,
        &req.use_date,
        &req.destination,
        req.start_mileage,
        req.end_mileage,
        req.fuel_liters,
    )?;
    Ok(ApiResponse::ok(serde_json::json!({ "id": rid })))
}

// ── 派车流程（P3-D / item9）──
// 用车申请已走 Flowable(vehicle-apply→biz_vehicle_record)；此处补「批准后派车指派」：
// 把已批准申请指派给车辆+司机 → 生成行车记录(instance_id 关联)、车辆置 in_use。

#[derive(Debug, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct PendingDispatchRow {
    pub id: i64,
    pub instance_id: String,
    pub applicant_username: Option<String>,
    pub use_date: Option<String>,
    pub destination: Option<String>,
    pub passengers: Option<i64>,
    pub reason: Option<String>,
    pub approved_at: String,
}

/// 待派车队列：已批准(outcome='approve')但尚无行车记录(未派车)的用车申请。
async fn pending_dispatch(
    State(st): State<OfficeState>,
    _u: AuthUser,
) -> AppResult<ApiResponse<Vec<PendingDispatchRow>>> {
    let rows = sqlx::query_as::<_, PendingDispatchRow>(
        "SELECT id, instance_id, applicant_username, use_date, destination, passengers, reason, approved_at
         FROM biz_vehicle_record
         WHERE outcome = 'approve'
           AND instance_id NOT IN (SELECT instance_id FROM admin_vehicle_trip WHERE instance_id IS NOT NULL)
         ORDER BY id DESC",
    )
    .fetch_all(&st.pool)
    .await?;
    Ok(ApiResponse::ok(rows))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DispatchReq {
    pub instance_id: String,
    pub vehicle_id: i64,
    pub driver_name: Option<String>,
}

/// 派车指派：校验申请已批准且未派车、车辆可用 → 事务内生成行车记录 + 车辆置 in_use。
async fn dispatch_vehicle(
    State(st): State<OfficeState>,
    u: AuthUser,
    Json(req): Json<DispatchReq>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    oa_org::ensure_perm(&st.pool, u.user_id, "office.vehicle.write").await?;
    // 1. 用车申请须存在且已批准
    let rec = sqlx::query_as::<_, PendingDispatchRow>(
        "SELECT id, instance_id, applicant_username, use_date, destination, passengers, reason, approved_at
         FROM biz_vehicle_record WHERE instance_id = ? AND outcome = 'approve'",
    )
    .bind(&req.instance_id)
    .fetch_optional(&st.pool)
    .await?
    .ok_or_else(|| AppError::Business("用车申请不存在或未批准".into()))?;
    // 2. 不可重复派车
    let dispatched: Option<i64> =
        sqlx::query_scalar("SELECT id FROM admin_vehicle_trip WHERE instance_id = ? LIMIT 1")
            .bind(&req.instance_id)
            .fetch_optional(&st.pool)
            .await?;
    if dispatched.is_some() {
        return Err(AppError::Business("该用车申请已派车".into()));
    }
    // 3. 车辆须存在且可派(非报废/维修)
    let veh = sqlx::query_as::<_, VehicleRow>(
        "SELECT id, plate_no, brand, model, vehicle_type, status, driver_name, next_maintain_at, next_inspect_at, remark, created_at
         FROM admin_vehicle WHERE id = ?",
    )
    .bind(req.vehicle_id)
    .fetch_optional(&st.pool)
    .await?
    .ok_or_else(|| AppError::Business("车辆不存在".into()))?;
    if veh.status == "scrapped" || veh.status == "repair" {
        return Err(AppError::Business("车辆当前不可派（报废/维修中）".into()));
    }
    let driver = req.driver_name.clone().or_else(|| veh.driver_name.clone());
    // 4. 事务：生成行车记录 + 车辆置 in_use
    let mut tx = st.pool.begin().await?;
    sqlx::query(
        "INSERT INTO admin_vehicle_trip(vehicle_id, applicant_name, use_date, destination, instance_id, driver_name)
         VALUES (?, ?, ?, ?, ?, ?)",
    )
    .bind(req.vehicle_id)
    .bind(&rec.applicant_username)
    .bind(&rec.use_date)
    .bind(&rec.destination)
    .bind(&rec.instance_id)
    .bind(&driver)
    .execute(&mut *tx)
    .await?;
    sqlx::query("UPDATE admin_vehicle SET status = 'in_use' WHERE id = ?")
        .bind(req.vehicle_id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(ApiResponse::ok(serde_json::json!({
        "dispatched": true,
        "plateNo": veh.plate_no,
        "driverName": driver,
    })))
}

// ═══════════════════════ 日程任务（item18）═══════════════════════

#[derive(Debug, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct ScheduleRow {
    pub id: i64,
    pub owner_name: Option<String>,
    pub title: String,
    pub start_time: Option<String>,
    pub end_time: Option<String>,
    pub location: Option<String>,
    pub content: Option<String>,
    pub status: String,
    pub created_at: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScheduleReq {
    pub title: String,
    pub start_time: Option<String>,
    pub end_time: Option<String>,
    pub location: Option<String>,
    pub content: Option<String>,
}

async fn list_schedules(
    State(st): State<OfficeState>,
    u: AuthUser,
) -> AppResult<ApiResponse<Vec<ScheduleRow>>> {
    let rows = sqlx::query_as::<_, ScheduleRow>(
        "SELECT id, owner_name, title, start_time, end_time, location, content, status, created_at
         FROM admin_schedule WHERE owner_id = ? ORDER BY start_time DESC LIMIT 200",
    )
    .bind(u.user_id)
    .fetch_all(&st.pool)
    .await?;
    Ok(ApiResponse::ok(rows))
}

async fn create_schedule(
    State(st): State<OfficeState>,
    u: AuthUser,
    Json(req): Json<ScheduleReq>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    if req.title.trim().is_empty() {
        return Err(AppError::BadRequest("日程标题必填".into()));
    }
    let id = oa_infra::insert_returning_id!(
        &st.pool,
        "INSERT INTO admin_schedule(owner_id, owner_name, title, start_time, end_time, location, content)
         VALUES (?, ?, ?, ?, ?, ?, ?)",
        u.user_id,
        &u.username,
        &req.title,
        &req.start_time,
        &req.end_time,
        &req.location,
        &req.content,
    )?;
    Ok(ApiResponse::ok(serde_json::json!({ "id": id })))
}

#[derive(Debug, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct TaskRow {
    pub id: i64,
    pub title: String,
    pub assigner_name: Option<String>,
    pub assignee_id: Option<i64>,
    pub assignee_name: Option<String>,
    pub priority: String,
    pub progress: i64,
    pub status: String,
    pub due_date: Option<String>,
    pub instance_id: Option<String>,
    pub attachment_id: Option<i64>,
    pub accept_remark: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskReq {
    pub title: String,
    pub assignee_id: Option<i64>,
    pub assignee_name: Option<String>,
    pub dept_id: Option<i64>,
    pub priority: Option<String>,
    pub due_date: Option<String>,
    pub instance_id: Option<String>,
    pub attachment_id: Option<i64>,
}

async fn list_tasks(
    State(st): State<OfficeState>,
    u: AuthUser,
) -> AppResult<ApiResponse<Vec<TaskRow>>> {
    // 数据范围注入（item13/F）：本人=承办人(assignee_id)、本部门/含下级=dept_id;
    // 超管/全部范围不加限制。会议室/用品/印章/车辆为全员共享台账,不做范围过滤。
    let mut cond = String::new();
    if let Some(ew) = oa_org::scope_where_for(
        &st.pool,
        u.user_id,
        &oa_common::data_scope::ScopeCols {
            id_col: "assignee_id",
            dept_col: Some("dept_id"),
            company_col: None,
        },
    )
    .await?
    {
        // 业务表无 deleted_at 基础 WHERE,首个条件用 WHERE 起头(片段形如 " AND ...")。
        cond = format!(" WHERE 1=1{ew}");
    }
    let rows = sqlx::query_as::<_, TaskRow>(&format!(
        "SELECT id, title, assigner_name, assignee_id, assignee_name, priority, progress, status, due_date, instance_id, attachment_id, accept_remark, created_at
         FROM admin_task{cond} ORDER BY id DESC LIMIT 500"
    ))
    .fetch_all(&st.pool)
    .await?;
    Ok(ApiResponse::ok(rows))
}

async fn create_task(
    State(st): State<OfficeState>,
    u: AuthUser,
    Json(req): Json<TaskReq>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    oa_org::ensure_perm(&st.pool, u.user_id, "office.task.write").await?;
    if req.title.trim().is_empty() {
        return Err(AppError::BadRequest("任务标题必填".into()));
    }
    let id = oa_infra::insert_returning_id!(
        &st.pool,
        "INSERT INTO admin_task(title, assigner_name, assignee_id, assignee_name, dept_id, priority, due_date, instance_id, attachment_id)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
        &req.title,
        &u.username,
        req.assignee_id,
        &req.assignee_name,
        req.dept_id,
        req.priority.as_deref().unwrap_or("normal"),
        &req.due_date,
        &req.instance_id,
        req.attachment_id,
    )?;
    Ok(ApiResponse::ok(serde_json::json!({ "id": id })))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProgressReq {
    pub progress: i64,
}

/// 更新任务进度（item18）：progress + 自动推进 status（doing/review）。
async fn update_task_progress(
    State(st): State<OfficeState>,
    u: AuthUser,
    Path(id): Path<i64>,
    Json(req): Json<ProgressReq>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    oa_org::ensure_perm(&st.pool, u.user_id, "office.task.write").await?;
    let p = req.progress.clamp(0, 100);
    let status = if p >= 100 {
        "review"
    } else if p > 0 {
        "doing"
    } else {
        "todo"
    };
    let n = sqlx::query(&format!(
        "UPDATE admin_task SET progress = ?, status = ?, updated_at = {now} WHERE id = ?",
        now = oa_infra::dialect::NOW
    ))
    .bind(p)
    .bind(status)
    .bind(id)
    .execute(&st.pool)
    .await?
    .rows_affected();
    if n == 0 {
        return Err(AppError::NotFound(format!("任务 {id} 不存在")));
    }
    Ok(ApiResponse::ok(
        serde_json::json!({ "ok": true, "status": status }),
    ))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AcceptReq {
    pub remark: Option<String>,
}

/// 任务验收（item18）：status→done + 验收意见。
async fn accept_task(
    State(st): State<OfficeState>,
    u: AuthUser,
    Path(id): Path<i64>,
    Json(req): Json<AcceptReq>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    oa_org::ensure_perm(&st.pool, u.user_id, "office.task.write").await?;
    let n = sqlx::query(&format!(
        "UPDATE admin_task SET status = 'done', progress = 100, accept_remark = ?, updated_at = {now} WHERE id = ?",
        now = oa_infra::dialect::NOW
    ))
    .bind(&req.remark)
    .bind(id)
    .execute(&st.pool)
    .await?
    .rows_affected();
    if n == 0 {
        return Err(AppError::NotFound(format!("任务 {id} 不存在")));
    }
    Ok(ApiResponse::ok(serde_json::json!({ "ok": true })))
}

/// 逾期任务（item18）：未完成且 due_date < 今天。
async fn overdue_tasks(
    State(st): State<OfficeState>,
    _u: AuthUser,
) -> AppResult<ApiResponse<serde_json::Value>> {
    let rows = sqlx::query_as::<_, TaskRow>(&format!(
        "SELECT id, title, assigner_name, assignee_id, assignee_name, priority, progress, status, due_date, instance_id, accept_remark, created_at
         FROM admin_task WHERE status != 'done' AND due_date IS NOT NULL AND due_date < {today} ORDER BY due_date",
        today = oa_infra::dialect::TODAY
    ))
    .fetch_all(&st.pool)
    .await?;
    let count = rows.len();
    Ok(ApiResponse::ok(
        serde_json::json!({ "count": count, "items": rows }),
    ))
}
