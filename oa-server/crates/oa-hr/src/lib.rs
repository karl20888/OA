//! oa-hr: 人事协同模块（需求 §3.7 / 设计文档 16）MVP。
//!
//! 覆盖：员工档案 CRUD/检索（身份证列表脱敏）、合同管理（含到期提醒）、培训计划、奖惩记录、统计。
//! 定位：轻量化人事，不做薪酬/社保核算。后续扩展：批量导入导出、入离调转流程联动、合同续签流程。
use axum::{
    extract::{Path, State},
    routing::{delete, get, post, put},
    Json, Router,
};
use oa_auth::AuthUser;
use oa_common::{ApiResponse, AppError, AppResult, PageResult};
use oa_infra::DbPool;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Clone)]
pub struct HrState {
    pub pool: DbPool,
}

/// 挂到 /api/v1/hr/* 下
pub fn hr_router(pool: DbPool) -> Router {
    Router::new()
        .route("/employees/search", post(search_employees))
        .route("/employees", post(create_employee))
        .route(
            "/employees/:id",
            get(get_employee)
                .put(update_employee)
                .delete(delete_employee),
        )
        .route("/contracts", get(list_contracts).post(create_contract))
        .route("/contracts/expiring", get(expiring_contracts))
        .route(
            "/contracts/remind-expiring",
            post(remind_expiring_contracts),
        )
        .route("/contracts/stats", get(contract_stats))
        .route("/employees/import", post(import_employees))
        .route("/contracts/:id/renew", post(renew_contract))
        .route(
            "/contracts/:id",
            put(update_contract).delete(delete_contract),
        )
        .route("/trainings", get(list_trainings).post(create_training))
        .route("/trainings/:id/enroll", post(enroll_training))
        .route("/trainings/:id/signin", post(signin_training))
        .route("/trainings/:id/exam", post(exam_training))
        .route("/trainings/:id/enrolls", get(list_enrolls))
        .route(
            "/trainings/:id",
            put(update_training).delete(delete_training),
        )
        .route("/rewards", get(list_rewards).post(create_reward))
        .route("/rewards/stats", get(reward_stats))
        .route("/rewards/:id", delete(delete_reward))
        .route("/rewards/:id/approve", post(approve_reward))
        // 考勤（item17）
        .route("/attendance/punch", post(punch_attendance))
        .route("/attendance/search", get(search_attendance))
        .route("/attendance/monthly", get(monthly_attendance))
        .route("/attendance/appeals", get(list_appeals).post(create_appeal))
        .route("/attendance/appeals/:id/approve", post(approve_appeal))
        .route("/stats", get(hr_stats))
        .with_state(HrState { pool })
}

/// 身份证脱敏：保留前 6 后 4，中间打码（§16.2.2 敏感字段）。
fn mask_idcard<S>(v: &Option<String>, s: S) -> Result<S::Ok, S::Error>
where
    S: serde::Serializer,
{
    // 按「字符」而非「字节」切片：id_card 是无格式校验的自由文本，若含中文/emoji 等多字节
    // 字符，按字节下标 6 / len-4 切片可能落在码点中间触发 panic（发生在响应序列化阶段会中断整页）。
    match v {
        Some(id) => {
            let chars: Vec<char> = id.chars().collect();
            if chars.len() >= 10 {
                let head: String = chars[..6].iter().collect();
                let tail: String = chars[chars.len() - 4..].iter().collect();
                s.serialize_str(&format!("{head}******{tail}"))
            } else {
                s.serialize_str("****")
            }
        }
        None => s.serialize_none(),
    }
}

// ───────── 员工档案 ─────────

#[derive(Debug, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct EmployeeRow {
    pub id: i64,
    pub user_id: Option<i64>,
    pub emp_no: String,
    pub real_name: String,
    pub gender: i64,
    #[serde(serialize_with = "mask_idcard")]
    pub id_card: Option<String>,
    pub birth_date: Option<String>,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub education: Option<String>,
    pub school: Option<String>,
    pub major: Option<String>,
    pub dept_id: Option<i64>,
    pub dept_name: Option<String>,
    pub position: Option<String>,
    pub hire_date: Option<String>,
    pub regular_date: Option<String>,
    pub status: String,
    pub emergency_contact: Option<String>,
    pub address: Option<String>,
    pub remark: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    #[serde(skip_serializing)]
    pub deleted_at: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EmpSearchReq {
    pub keyword: Option<String>,
    pub status: Option<String>,
    pub dept_id: Option<i64>,
    pub page_no: Option<u32>,
    pub page_size: Option<u32>,
}

async fn search_employees(
    State(st): State<HrState>,
    u: AuthUser,
    Json(req): Json<EmpSearchReq>,
) -> AppResult<ApiResponse<PageResult<EmployeeRow>>> {
    let page_no = req.page_no.unwrap_or(1).max(1);
    let page_size = req.page_size.unwrap_or(20).clamp(1, 200);
    let offset = (page_no - 1) * page_size;

    let mut cond = String::from(" WHERE deleted_at IS NULL");
    // 数据范围注入（item13/F）：本人=员工本人账号(user_id)、本部门/含下级=dept_id；
    // 超管/全部范围不加限制。hr_employee 无 company_id，公司档回退本人。
    if let Some(ew) = oa_org::scope_where_for(
        &st.pool,
        u.user_id,
        &oa_common::data_scope::ScopeCols {
            id_col: "user_id",
            dept_col: Some("dept_id"),
            company_col: None,
        },
    )
    .await?
    {
        cond.push_str(&ew);
    }
    let mut binds: Vec<String> = vec![];
    if let Some(k) = req.keyword.as_ref().filter(|s| !s.is_empty()) {
        cond.push_str(" AND (emp_no LIKE ? OR real_name LIKE ? OR phone LIKE ?)");
        let like = format!("%{k}%");
        binds.push(like.clone());
        binds.push(like.clone());
        binds.push(like);
    }
    if let Some(s) = req.status.as_ref().filter(|s| !s.is_empty()) {
        cond.push_str(" AND status = ?");
        binds.push(s.clone());
    }
    if let Some(d) = req.dept_id {
        cond.push_str(&format!(" AND dept_id = {d}"));
    }

    let count_sql = format!("SELECT COUNT(*) FROM hr_employee{cond}");
    let mut cq = sqlx::query_scalar::<_, i64>(&count_sql);
    for b in &binds {
        cq = cq.bind(b);
    }
    let total = cq.fetch_one(&st.pool).await?;

    let list_sql = format!(
        "SELECT * FROM hr_employee{cond} ORDER BY id DESC LIMIT {page_size} OFFSET {offset}"
    );
    let mut lq = sqlx::query_as::<_, EmployeeRow>(&list_sql);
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

async fn get_employee(
    State(st): State<HrState>,
    _u: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<ApiResponse<EmployeeRow>> {
    let row = sqlx::query_as::<_, EmployeeRow>(
        "SELECT * FROM hr_employee WHERE id = ? AND deleted_at IS NULL",
    )
    .bind(id)
    .fetch_optional(&st.pool)
    .await?
    .ok_or_else(|| AppError::NotFound(format!("员工 {id} 不存在")))?;
    Ok(ApiResponse::ok(row))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EmployeeReq {
    pub user_id: Option<i64>,
    pub emp_no: String,
    pub real_name: String,
    pub gender: Option<i64>,
    pub id_card: Option<String>,
    pub birth_date: Option<String>,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub education: Option<String>,
    pub school: Option<String>,
    pub major: Option<String>,
    pub dept_id: Option<i64>,
    pub dept_name: Option<String>,
    pub position: Option<String>,
    pub hire_date: Option<String>,
    pub regular_date: Option<String>,
    pub emergency_contact: Option<String>,
    pub address: Option<String>,
    pub remark: Option<String>,
}

async fn create_employee(
    State(st): State<HrState>,
    u: AuthUser,
    Json(req): Json<EmployeeReq>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    oa_org::ensure_perm(&st.pool, u.user_id, "hr.employee.create").await?;
    if req.emp_no.trim().is_empty() || req.real_name.trim().is_empty() {
        return Err(AppError::BadRequest("工号/姓名必填".into()));
    }
    let exists: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM hr_employee WHERE emp_no = ? AND deleted_at IS NULL",
    )
    .bind(&req.emp_no)
    .fetch_one(&st.pool)
    .await?;
    if exists > 0 {
        return Err(AppError::Business(format!("工号 {} 已存在", req.emp_no)));
    }
    let id = oa_infra::insert_returning_id!(
        &st.pool,
        "INSERT INTO hr_employee
            (user_id, emp_no, real_name, gender, id_card, birth_date, phone, email,
             education, school, major, dept_id, dept_name, position, hire_date, regular_date,
             status, emergency_contact, address, remark, created_by, updated_by)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, 'active', ?, ?, ?, ?, ?)",
        req.user_id,
        &req.emp_no,
        &req.real_name,
        req.gender.unwrap_or(0),
        &req.id_card,
        &req.birth_date,
        &req.phone,
        &req.email,
        &req.education,
        &req.school,
        &req.major,
        req.dept_id,
        &req.dept_name,
        &req.position,
        &req.hire_date,
        &req.regular_date,
        &req.emergency_contact,
        &req.address,
        &req.remark,
        u.user_id,
        u.user_id,
    )?;
    Ok(ApiResponse::ok(serde_json::json!({ "id": id })))
}

#[derive(Debug, Deserialize)]
pub struct EmployeeImportReq {
    pub rows: Vec<EmployeeReq>,
}

/// 员工档案批量导入（P3-F2 / item12）：前端解析 CSV/Excel 为 JSON 行后提交，
/// 后端逐行落库；工号为空或已存在则跳过（幂等，可重复导入不重复建档）。
async fn import_employees(
    State(st): State<HrState>,
    u: AuthUser,
    Json(req): Json<EmployeeImportReq>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    oa_org::ensure_perm(&st.pool, u.user_id, "hr.employee.create").await?;
    let mut imported = 0i64;
    let mut skipped = 0i64;
    for r in &req.rows {
        if r.emp_no.trim().is_empty() || r.real_name.trim().is_empty() {
            skipped += 1;
            continue;
        }
        let exists: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM hr_employee WHERE emp_no = ? AND deleted_at IS NULL",
        )
        .bind(&r.emp_no)
        .fetch_one(&st.pool)
        .await?;
        if exists > 0 {
            skipped += 1;
            continue;
        }
        sqlx::query(
            "INSERT INTO hr_employee
                (user_id, emp_no, real_name, gender, id_card, birth_date, phone, email,
                 education, school, major, dept_id, dept_name, position, hire_date, regular_date,
                 status, emergency_contact, address, remark, created_by, updated_by)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, 'active', ?, ?, ?, ?, ?)",
        )
        .bind(r.user_id)
        .bind(&r.emp_no)
        .bind(&r.real_name)
        .bind(r.gender.unwrap_or(0))
        .bind(&r.id_card)
        .bind(&r.birth_date)
        .bind(&r.phone)
        .bind(&r.email)
        .bind(&r.education)
        .bind(&r.school)
        .bind(&r.major)
        .bind(r.dept_id)
        .bind(&r.dept_name)
        .bind(&r.position)
        .bind(&r.hire_date)
        .bind(&r.regular_date)
        .bind(&r.emergency_contact)
        .bind(&r.address)
        .bind(&r.remark)
        .bind(u.user_id)
        .bind(u.user_id)
        .execute(&st.pool)
        .await?;
        imported += 1;
    }
    Ok(ApiResponse::ok(
        serde_json::json!({ "imported": imported, "skipped": skipped }),
    ))
}

async fn update_employee(
    State(st): State<HrState>,
    u: AuthUser,
    Path(id): Path<i64>,
    Json(req): Json<EmployeeReq>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    oa_org::ensure_perm(&st.pool, u.user_id, "hr.employee.update").await?;
    let n = sqlx::query(&format!(
        "UPDATE hr_employee SET
            real_name = ?, gender = ?, id_card = ?, birth_date = ?, phone = ?, email = ?,
            education = ?, school = ?, major = ?, dept_id = ?, dept_name = ?, position = ?,
            hire_date = ?, regular_date = ?, emergency_contact = ?, address = ?, remark = ?,
            updated_by = ?, updated_at = {now}
         WHERE id = ? AND deleted_at IS NULL",
        now = oa_infra::dialect::NOW
    ))
    .bind(&req.real_name)
    .bind(req.gender.unwrap_or(0))
    .bind(&req.id_card)
    .bind(&req.birth_date)
    .bind(&req.phone)
    .bind(&req.email)
    .bind(&req.education)
    .bind(&req.school)
    .bind(&req.major)
    .bind(req.dept_id)
    .bind(&req.dept_name)
    .bind(&req.position)
    .bind(&req.hire_date)
    .bind(&req.regular_date)
    .bind(&req.emergency_contact)
    .bind(&req.address)
    .bind(&req.remark)
    .bind(u.user_id)
    .bind(id)
    .execute(&st.pool)
    .await?
    .rows_affected();
    if n == 0 {
        return Err(AppError::NotFound(format!("员工 {id} 不存在")));
    }
    Ok(ApiResponse::ok(serde_json::json!({ "ok": true })))
}

async fn delete_employee(
    State(st): State<HrState>,
    u: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    oa_org::ensure_perm(&st.pool, u.user_id, "hr.employee.delete").await?;
    let n = sqlx::query(&format!(
        "UPDATE hr_employee SET deleted_at = {now}, updated_by = ?
         WHERE id = ? AND deleted_at IS NULL",
        now = oa_infra::dialect::NOW
    ))
    .bind(u.user_id)
    .bind(id)
    .execute(&st.pool)
    .await?
    .rows_affected();
    if n == 0 {
        return Err(AppError::NotFound(format!("员工 {id} 不存在")));
    }
    Ok(ApiResponse::ok(serde_json::json!({ "ok": true })))
}

// ───────── 合同 ─────────

#[derive(Debug, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct ContractRow {
    pub id: i64,
    pub employee_id: i64,
    pub emp_name: Option<String>,
    pub contract_no: String,
    pub r#type: String,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
    pub status: String,
    pub remark: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ContractReq {
    pub employee_id: i64,
    pub emp_name: Option<String>,
    pub contract_no: String,
    pub r#type: Option<String>,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
    pub status: Option<String>,
    pub remark: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ContractQuery {
    pub employee_id: Option<i64>,
}

async fn list_contracts(
    State(st): State<HrState>,
    _u: AuthUser,
    axum::extract::Query(q): axum::extract::Query<ContractQuery>,
) -> AppResult<ApiResponse<Vec<ContractRow>>> {
    let rows = if let Some(eid) = q.employee_id {
        sqlx::query_as::<_, ContractRow>(
            "SELECT id, employee_id, emp_name, contract_no, type, start_date, end_date, status, remark, created_at
             FROM hr_contract WHERE employee_id = ? ORDER BY id DESC",
        )
        .bind(eid)
        .fetch_all(&st.pool)
        .await?
    } else {
        sqlx::query_as::<_, ContractRow>(
            "SELECT id, employee_id, emp_name, contract_no, type, start_date, end_date, status, remark, created_at
             FROM hr_contract ORDER BY id DESC LIMIT 500",
        )
        .fetch_all(&st.pool)
        .await?
    };
    Ok(ApiResponse::ok(rows))
}

/// 到期提醒：90 天内到期且生效中的合同（§16.3.2 到期前 90/60/30/7 天提醒）。
async fn expiring_contracts(
    State(st): State<HrState>,
    _u: AuthUser,
) -> AppResult<ApiResponse<Vec<ContractRow>>> {
    let rows = sqlx::query_as::<_, ContractRow>(
        &format!("SELECT id, employee_id, emp_name, contract_no, type, start_date, end_date, status, remark, created_at
         FROM hr_contract
         WHERE status = 'active' AND end_date IS NOT NULL
           AND end_date <= {d_today_p90}
         ORDER BY end_date", d_today_p90 = oa_infra::dialect::today_days(90)),
    )
    .fetch_all(&st.pool)
    .await?;
    Ok(ApiResponse::ok(rows))
}

/// `remind_expiring_contracts` 的查询行：(合同id, 员工登录user_id, 员工名, 合同号, 到期日)。
type ExpiringContractRow = (i64, Option<i64>, Option<String>, Option<String>, Option<String>);

/// 合同到期提醒（P3-F2 / item12）：扫描 90 天内到期的在期合同，给关联员工的登录账号
/// 发站内通知（按 合同+员工 去重，避免重复提醒刷屏）。返回本次新发提醒数。
async fn remind_expiring_contracts(
    State(st): State<HrState>,
    u: AuthUser,
) -> AppResult<ApiResponse<serde_json::Value>> {
    oa_org::ensure_perm(&st.pool, u.user_id, "hr.contract.view").await?;
    // 关联 hr_employee 取员工登录账号 user_id（无账号者跳过，无法定向通知）。
    let rows: Vec<ExpiringContractRow> = sqlx::query_as(&format!(
        "SELECT c.id, e.user_id, c.emp_name, c.contract_no, c.end_date
             FROM hr_contract c LEFT JOIN hr_employee e ON c.employee_id = e.id
             WHERE c.status = 'active' AND c.end_date IS NOT NULL
               AND c.end_date <= {d_today_p90} AND c.end_date >= {today}",
        d_today_p90 = oa_infra::dialect::today_days(90),
        today = oa_infra::dialect::TODAY
    ))
    .fetch_all(&st.pool)
    .await?;
    let mut notified = 0i64;
    for (cid, uid, emp_name, contract_no, end_date) in rows {
        let Some(uid) = uid else { continue };
        let dedup = format!("contract-expire:{cid}");
        let title = format!(
            "劳动合同即将到期：{}",
            emp_name.as_deref().unwrap_or("员工")
        );
        let content = format!(
            "合同编号 {} 将于 {} 到期，请及时办理续签。",
            contract_no.as_deref().unwrap_or("-"),
            end_date.as_deref().unwrap_or("-")
        );
        let r = sqlx::query(&format!(
            "{ii} sys_notification (user_id, type, title, content, link, is_read, dedup_key)
             VALUES (?, 'hr', ?, ?, '/hr/employees', 0, ?)",
            ii = oa_infra::dialect::INSERT_OR_IGNORE_INTO
        ))
        .bind(uid)
        .bind(&title)
        .bind(&content)
        .bind(&dedup)
        .execute(&st.pool)
        .await?;
        if r.rows_affected() > 0 {
            notified += 1;
        }
    }
    Ok(ApiResponse::ok(serde_json::json!({ "notified": notified })))
}

async fn create_contract(
    State(st): State<HrState>,
    u: AuthUser,
    Json(req): Json<ContractReq>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    oa_org::ensure_perm(&st.pool, u.user_id, "hr.contract.write").await?;
    if req.contract_no.trim().is_empty() {
        return Err(AppError::BadRequest("合同编号必填".into()));
    }
    let id = oa_infra::insert_returning_id!(
        &st.pool,
        "INSERT INTO hr_contract(employee_id, emp_name, contract_no, type, start_date, end_date, status, remark, created_by)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
        req.employee_id,
        &req.emp_name,
        &req.contract_no,
        req.r#type.as_deref().unwrap_or("labor"),
        &req.start_date,
        &req.end_date,
        req.status.as_deref().unwrap_or("active"),
        &req.remark,
        u.user_id,
    )?;
    Ok(ApiResponse::ok(serde_json::json!({ "id": id })))
}

async fn update_contract(
    State(st): State<HrState>,
    u: AuthUser,
    Path(id): Path<i64>,
    Json(req): Json<ContractReq>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    oa_org::ensure_perm(&st.pool, u.user_id, "hr.contract.write").await?;
    let n = sqlx::query(
        "UPDATE hr_contract SET emp_name = ?, type = ?, start_date = ?, end_date = ?, status = ?, remark = ?
         WHERE id = ?",
    )
    .bind(&req.emp_name)
    .bind(req.r#type.as_deref().unwrap_or("labor"))
    .bind(&req.start_date)
    .bind(&req.end_date)
    .bind(req.status.as_deref().unwrap_or("active"))
    .bind(&req.remark)
    .bind(id)
    .execute(&st.pool)
    .await?
    .rows_affected();
    if n == 0 {
        return Err(AppError::NotFound(format!("合同 {id} 不存在")));
    }
    Ok(ApiResponse::ok(serde_json::json!({ "ok": true })))
}

async fn delete_contract(
    State(st): State<HrState>,
    u: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    oa_org::ensure_perm(&st.pool, u.user_id, "hr.contract.write").await?;
    sqlx::query("DELETE FROM hr_contract WHERE id = ?")
        .bind(id)
        .execute(&st.pool)
        .await?;
    Ok(ApiResponse::ok(serde_json::json!({ "ok": true })))
}

// ───────── 培训 ─────────

#[derive(Debug, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct TrainingRow {
    pub id: i64,
    pub name: String,
    pub category: Option<String>,
    pub train_date: Option<String>,
    pub trainer: Option<String>,
    pub status: String,
    pub remark: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrainingReq {
    pub name: String,
    pub category: Option<String>,
    pub train_date: Option<String>,
    pub trainer: Option<String>,
    pub status: Option<String>,
    pub remark: Option<String>,
}

async fn list_trainings(
    State(st): State<HrState>,
    _u: AuthUser,
) -> AppResult<ApiResponse<Vec<TrainingRow>>> {
    let rows = sqlx::query_as::<_, TrainingRow>(
        "SELECT id, name, category, train_date, trainer, status, remark, created_at
         FROM hr_training ORDER BY id DESC LIMIT 500",
    )
    .fetch_all(&st.pool)
    .await?;
    Ok(ApiResponse::ok(rows))
}

async fn create_training(
    State(st): State<HrState>,
    u: AuthUser,
    Json(req): Json<TrainingReq>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    oa_org::ensure_perm(&st.pool, u.user_id, "hr.training.write").await?;
    if req.name.trim().is_empty() {
        return Err(AppError::BadRequest("培训名称必填".into()));
    }
    let id = oa_infra::insert_returning_id!(
        &st.pool,
        "INSERT INTO hr_training(name, category, train_date, trainer, status, remark, created_by)
         VALUES (?, ?, ?, ?, ?, ?, ?)",
        &req.name,
        &req.category,
        &req.train_date,
        &req.trainer,
        req.status.as_deref().unwrap_or("planned"),
        &req.remark,
        u.user_id,
    )?;
    Ok(ApiResponse::ok(serde_json::json!({ "id": id })))
}

async fn update_training(
    State(st): State<HrState>,
    u: AuthUser,
    Path(id): Path<i64>,
    Json(req): Json<TrainingReq>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    oa_org::ensure_perm(&st.pool, u.user_id, "hr.training.write").await?;
    let n = sqlx::query(
        "UPDATE hr_training SET name = ?, category = ?, train_date = ?, trainer = ?, status = ?, remark = ?
         WHERE id = ?",
    )
    .bind(&req.name)
    .bind(&req.category)
    .bind(&req.train_date)
    .bind(&req.trainer)
    .bind(req.status.as_deref().unwrap_or("planned"))
    .bind(&req.remark)
    .bind(id)
    .execute(&st.pool)
    .await?
    .rows_affected();
    if n == 0 {
        return Err(AppError::NotFound(format!("培训 {id} 不存在")));
    }
    Ok(ApiResponse::ok(serde_json::json!({ "ok": true })))
}

async fn delete_training(
    State(st): State<HrState>,
    u: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    oa_org::ensure_perm(&st.pool, u.user_id, "hr.training.write").await?;
    sqlx::query("DELETE FROM hr_training WHERE id = ?")
        .bind(id)
        .execute(&st.pool)
        .await?;
    Ok(ApiResponse::ok(serde_json::json!({ "ok": true })))
}

// ───────── 奖惩 ─────────

#[derive(Debug, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct RewardRow {
    pub id: i64,
    pub employee_id: i64,
    pub emp_name: Option<String>,
    pub r#type: String,
    pub title: String,
    pub reason: Option<String>,
    pub amount: Option<f64>,
    pub reward_date: Option<String>,
    pub remark: Option<String>,
    #[sqlx(default)]
    pub status: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RewardReq {
    pub employee_id: i64,
    pub emp_name: Option<String>,
    pub r#type: Option<String>,
    pub title: String,
    pub reason: Option<String>,
    pub amount: Option<f64>,
    pub reward_date: Option<String>,
    pub remark: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RewardQuery {
    pub employee_id: Option<i64>,
}

async fn list_rewards(
    State(st): State<HrState>,
    _u: AuthUser,
    axum::extract::Query(q): axum::extract::Query<RewardQuery>,
) -> AppResult<ApiResponse<Vec<RewardRow>>> {
    let rows = if let Some(eid) = q.employee_id {
        sqlx::query_as::<_, RewardRow>(
            "SELECT id, employee_id, emp_name, type, title, reason, amount, reward_date, remark, status, created_at
             FROM hr_reward WHERE employee_id = ? AND deleted_at IS NULL ORDER BY id DESC",
        )
        .bind(eid)
        .fetch_all(&st.pool)
        .await?
    } else {
        sqlx::query_as::<_, RewardRow>(
            "SELECT id, employee_id, emp_name, type, title, reason, amount, reward_date, remark, status, created_at
             FROM hr_reward WHERE deleted_at IS NULL ORDER BY id DESC LIMIT 500",
        )
        .fetch_all(&st.pool)
        .await?
    };
    Ok(ApiResponse::ok(rows))
}

async fn create_reward(
    State(st): State<HrState>,
    u: AuthUser,
    Json(req): Json<RewardReq>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    oa_org::ensure_perm(&st.pool, u.user_id, "hr.reward.write").await?;
    if req.title.trim().is_empty() {
        return Err(AppError::BadRequest("奖惩标题必填".into()));
    }
    let id = oa_infra::insert_returning_id!(
        &st.pool,
        "INSERT INTO hr_reward(employee_id, emp_name, type, title, reason, amount, reward_date, remark, status, created_by)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, 'pending', ?)",
        req.employee_id,
        &req.emp_name,
        req.r#type.as_deref().unwrap_or("reward"),
        &req.title,
        &req.reason,
        req.amount,
        &req.reward_date,
        &req.remark,
        u.user_id,
    )?;
    Ok(ApiResponse::ok(serde_json::json!({ "id": id })))
}

async fn delete_reward(
    State(st): State<HrState>,
    u: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    oa_org::ensure_perm(&st.pool, u.user_id, "hr.reward.write").await?;
    // 软删（归档，item21）：保留记录可追溯
    sqlx::query(&format!(
        "UPDATE hr_reward SET deleted_at = {now} WHERE id = ?",
        now = oa_infra::dialect::NOW
    ))
    .bind(id)
    .execute(&st.pool)
    .await?;
    Ok(ApiResponse::ok(serde_json::json!({ "ok": true })))
}

/// 奖惩审批（item21）：pending → effective。
async fn approve_reward(
    State(st): State<HrState>,
    u: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    oa_org::ensure_perm(&st.pool, u.user_id, "hr.reward.write").await?;
    let n = sqlx::query(
        "UPDATE hr_reward SET status = 'effective' WHERE id = ? AND deleted_at IS NULL",
    )
    .bind(id)
    .execute(&st.pool)
    .await?
    .rows_affected();
    if n == 0 {
        return Err(AppError::NotFound(format!("奖惩 {id} 不存在")));
    }
    Ok(ApiResponse::ok(
        serde_json::json!({ "ok": true, "status": "effective" }),
    ))
}

/// 奖惩统计分析（item21）：按 type（reward/punish）分组 + 总数。
async fn reward_stats(
    State(st): State<HrState>,
    _u: AuthUser,
) -> AppResult<ApiResponse<serde_json::Value>> {
    let by_type: Vec<(String, i64)> = sqlx::query_as(
        "SELECT type, COUNT(*) FROM hr_reward WHERE deleted_at IS NULL GROUP BY type",
    )
    .fetch_all(&st.pool)
    .await?;
    let total: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM hr_reward WHERE deleted_at IS NULL")
        .fetch_one(&st.pool)
        .await?;
    Ok(ApiResponse::ok(serde_json::json!({
        "total": total,
        "byType": by_type.into_iter().map(|(k, v)| serde_json::json!({"type": k, "count": v})).collect::<Vec<_>>(),
    })))
}

// ───────── 合同续签 / 统计（item19）─────────

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RenewReq {
    pub contract_no: String,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
    pub remark: Option<String>,
}

/// 续签（item19）：原合同置 archived，新建合同 parent_contract_id 指向原合同、renew_count+1。
async fn renew_contract(
    State(st): State<HrState>,
    u: AuthUser,
    Path(id): Path<i64>,
    Json(req): Json<RenewReq>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    oa_org::ensure_perm(&st.pool, u.user_id, "hr.contract.write").await?;
    let old = sqlx::query_as::<_, ContractRow>(
        "SELECT id, employee_id, emp_name, contract_no, type, start_date, end_date, status, remark, created_at
         FROM hr_contract WHERE id = ?",
    )
    .bind(id)
    .fetch_optional(&st.pool)
    .await?
    .ok_or_else(|| AppError::NotFound(format!("合同 {id} 不存在")))?;

    let mut tx = st.pool.begin().await?;
    sqlx::query("UPDATE hr_contract SET status = 'archived' WHERE id = ?")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    sqlx::query(
        "INSERT INTO hr_contract(employee_id, emp_name, contract_no, type, start_date, end_date, status, remark, parent_contract_id, renew_count, created_by)
         VALUES (?, ?, ?, ?, ?, ?, 'active', ?, ?, ?, ?)",
    )
    .bind(old.employee_id)
    .bind(&old.emp_name)
    .bind(&req.contract_no)
    .bind(&old.r#type)
    .bind(&req.start_date)
    .bind(&req.end_date)
    .bind(&req.remark)
    .bind(id)
    .bind(1_i64)
    .bind(u.user_id)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(ApiResponse::ok(serde_json::json!({ "ok": true })))
}

/// 合同台账统计（item19）：按 type / status 分组。
async fn contract_stats(
    State(st): State<HrState>,
    _u: AuthUser,
) -> AppResult<ApiResponse<serde_json::Value>> {
    let by_type: Vec<(String, i64)> =
        sqlx::query_as("SELECT type, COUNT(*) FROM hr_contract GROUP BY type")
            .fetch_all(&st.pool)
            .await?;
    let by_status: Vec<(String, i64)> =
        sqlx::query_as("SELECT status, COUNT(*) FROM hr_contract GROUP BY status")
            .fetch_all(&st.pool)
            .await?;
    Ok(ApiResponse::ok(serde_json::json!({
        "byType": by_type.into_iter().map(|(k, v)| serde_json::json!({"type": k, "count": v})).collect::<Vec<_>>(),
        "byStatus": by_status.into_iter().map(|(k, v)| serde_json::json!({"status": k, "count": v})).collect::<Vec<_>>(),
    })))
}

// ───────── 培训 报名/签到/考核（item20）─────────

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EnrollReq {
    pub employee_id: i64,
    pub emp_name: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExamReq {
    pub employee_id: i64,
    pub emp_name: Option<String>,
    pub score: Option<f64>,
}

#[derive(Debug, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct EnrollRow {
    pub id: i64,
    pub employee_id: i64,
    pub emp_name: Option<String>,
    pub status: String,
    pub enrolled_at: String,
}

async fn enroll_training(
    State(st): State<HrState>,
    u: AuthUser,
    Path(id): Path<i64>,
    Json(req): Json<EnrollReq>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    oa_org::ensure_perm(&st.pool, u.user_id, "hr.training.write").await?;
    let ii = oa_infra::dialect::INSERT_OR_IGNORE_INTO;
    let n = sqlx::query(&format!(
        "{ii} hr_training_enroll(training_id, employee_id, emp_name) VALUES (?, ?, ?)"
    ))
    .bind(id)
    .bind(req.employee_id)
    .bind(&req.emp_name)
    .execute(&st.pool)
    .await?
    .rows_affected();
    if n == 0 {
        return Err(AppError::Business("该员工已报名此培训".into()));
    }
    Ok(ApiResponse::ok(serde_json::json!({ "ok": true })))
}

async fn signin_training(
    State(st): State<HrState>,
    u: AuthUser,
    Path(id): Path<i64>,
    Json(req): Json<EnrollReq>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    oa_org::ensure_perm(&st.pool, u.user_id, "hr.training.write").await?;
    let rid = oa_infra::insert_returning_id!(
        &st.pool,
        "INSERT INTO hr_training_signin(training_id, employee_id, emp_name) VALUES (?, ?, ?)",
        id,
        req.employee_id,
        &req.emp_name,
    )?;
    Ok(ApiResponse::ok(serde_json::json!({ "id": rid })))
}

async fn exam_training(
    State(st): State<HrState>,
    u: AuthUser,
    Path(id): Path<i64>,
    Json(req): Json<ExamReq>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    oa_org::ensure_perm(&st.pool, u.user_id, "hr.training.write").await?;
    let pass = if req.score.unwrap_or(0.0) >= 60.0 {
        1_i64
    } else {
        0
    };
    let rid = oa_infra::insert_returning_id!(
        &st.pool,
        "INSERT INTO hr_training_exam(training_id, employee_id, emp_name, score, pass) VALUES (?, ?, ?, ?, ?)",
        id,
        req.employee_id,
        &req.emp_name,
        req.score,
        pass,
    )?;
    Ok(ApiResponse::ok(
        serde_json::json!({ "id": rid, "pass": pass == 1 }),
    ))
}

async fn list_enrolls(
    State(st): State<HrState>,
    _u: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<ApiResponse<Vec<EnrollRow>>> {
    let rows = sqlx::query_as::<_, EnrollRow>(
        "SELECT id, employee_id, emp_name, status, enrolled_at
         FROM hr_training_enroll WHERE training_id = ? ORDER BY id",
    )
    .bind(id)
    .fetch_all(&st.pool)
    .await?;
    Ok(ApiResponse::ok(rows))
}

// ───────── 考勤（item17）─────────

#[derive(Debug, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct AttendanceRow {
    pub id: i64,
    pub employee_id: i64,
    pub emp_name: Option<String>,
    pub work_date: String,
    pub clock_in: Option<String>,
    pub clock_out: Option<String>,
    pub source: String,
    pub status: String,
    pub exception_remark: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PunchReq {
    pub employee_id: i64,
    pub emp_name: Option<String>,
    pub source: Option<String>,
}

/// 打卡（item17）：当日首次=上班，二次=下班；跨库安全（先查后插/改，不依赖 UPSERT 方言）。
async fn punch_attendance(
    State(st): State<HrState>,
    _u: AuthUser,
    Json(req): Json<PunchReq>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    let today = oa_infra::dialect::TODAY;
    let now = oa_infra::dialect::NOW;
    let existing: Option<(i64, Option<String>)> = sqlx::query_as(&format!(
        "SELECT id, clock_out FROM hr_attendance WHERE employee_id = ? AND work_date = {today}"
    ))
    .bind(req.employee_id)
    .fetch_optional(&st.pool)
    .await?;
    let action = match existing {
        None => {
            sqlx::query(&format!(
                "INSERT INTO hr_attendance(employee_id, emp_name, work_date, clock_in, source)
                 VALUES (?, ?, {today}, {now}, ?)"
            ))
            .bind(req.employee_id)
            .bind(&req.emp_name)
            .bind(req.source.as_deref().unwrap_or("web"))
            .execute(&st.pool)
            .await?;
            "上班打卡"
        }
        Some((id, None)) => {
            sqlx::query(&format!(
                "UPDATE hr_attendance SET clock_out = {now} WHERE id = ?"
            ))
            .bind(id)
            .execute(&st.pool)
            .await?;
            "下班打卡"
        }
        Some((_, Some(_))) => "今日已完成上下班打卡",
    };
    Ok(ApiResponse::ok(
        serde_json::json!({ "ok": true, "action": action }),
    ))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AttendanceQuery {
    pub employee_id: Option<i64>,
    pub month: Option<String>, // YYYY-MM
}

async fn search_attendance(
    State(st): State<HrState>,
    _u: AuthUser,
    axum::extract::Query(q): axum::extract::Query<AttendanceQuery>,
) -> AppResult<ApiResponse<Vec<AttendanceRow>>> {
    let mut sql = String::from(
        "SELECT id, employee_id, emp_name, work_date, clock_in, clock_out, source, status, exception_remark FROM hr_attendance WHERE 1=1",
    );
    if q.employee_id.is_some() {
        sql.push_str(" AND employee_id = ?");
    }
    if q.month.is_some() {
        sql.push_str(" AND work_date LIKE ?");
    }
    sql.push_str(" ORDER BY work_date DESC LIMIT 500");
    let mut query = sqlx::query_as::<_, AttendanceRow>(&sql);
    if let Some(e) = q.employee_id {
        query = query.bind(e);
    }
    if let Some(m) = q.month.as_ref() {
        query = query.bind(format!("{m}%"));
    }
    Ok(ApiResponse::ok(query.fetch_all(&st.pool).await?))
}

/// 月度考勤报表（item17）：按状态汇总当月天数。
async fn monthly_attendance(
    State(st): State<HrState>,
    _u: AuthUser,
    axum::extract::Query(q): axum::extract::Query<AttendanceQuery>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    let month = q.month.clone().unwrap_or_default();
    let by_status: Vec<(String, i64)> = sqlx::query_as(
        "SELECT status, COUNT(*) FROM hr_attendance WHERE work_date LIKE ?
         AND (? = 0 OR employee_id = ?) GROUP BY status",
    )
    .bind(format!("{month}%"))
    .bind(q.employee_id.unwrap_or(0))
    .bind(q.employee_id.unwrap_or(0))
    .fetch_all(&st.pool)
    .await?;
    let total: i64 = by_status.iter().map(|(_, c)| c).sum();
    Ok(ApiResponse::ok(serde_json::json!({
        "month": month,
        "total": total,
        "byStatus": by_status.into_iter().map(|(k, v)| serde_json::json!({"status": k, "days": v})).collect::<Vec<_>>(),
    })))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppealReq {
    pub employee_id: i64,
    pub emp_name: Option<String>,
    pub appeal_date: Option<String>,
    pub reason: Option<String>,
    pub attendance_id: Option<i64>,
}

#[derive(Debug, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct AppealRow {
    pub id: i64,
    pub employee_id: i64,
    pub emp_name: Option<String>,
    pub appeal_date: Option<String>,
    pub reason: Option<String>,
    pub status: String,
    pub created_at: String,
}

async fn create_appeal(
    State(st): State<HrState>,
    _u: AuthUser,
    Json(req): Json<AppealReq>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    let id = oa_infra::insert_returning_id!(
        &st.pool,
        "INSERT INTO hr_attendance_appeal(attendance_id, employee_id, emp_name, appeal_date, reason)
         VALUES (?, ?, ?, ?, ?)",
        req.attendance_id,
        req.employee_id,
        &req.emp_name,
        &req.appeal_date,
        &req.reason,
    )?;
    Ok(ApiResponse::ok(serde_json::json!({ "id": id })))
}

async fn list_appeals(
    State(st): State<HrState>,
    _u: AuthUser,
) -> AppResult<ApiResponse<Vec<AppealRow>>> {
    let rows = sqlx::query_as::<_, AppealRow>(
        "SELECT id, employee_id, emp_name, appeal_date, reason, status, created_at
         FROM hr_attendance_appeal ORDER BY id DESC LIMIT 500",
    )
    .fetch_all(&st.pool)
    .await?;
    Ok(ApiResponse::ok(rows))
}

/// 考勤异常申诉审批（item17）：pending → approved。
async fn approve_appeal(
    State(st): State<HrState>,
    u: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    oa_org::ensure_perm(&st.pool, u.user_id, "hr.attendance.write").await?;
    let n = sqlx::query("UPDATE hr_attendance_appeal SET status = 'approved' WHERE id = ?")
        .bind(id)
        .execute(&st.pool)
        .await?
        .rows_affected();
    if n == 0 {
        return Err(AppError::NotFound(format!("申诉 {id} 不存在")));
    }
    Ok(ApiResponse::ok(
        serde_json::json!({ "ok": true, "status": "approved" }),
    ))
}

// ───────── 统计 ─────────

async fn hr_stats(
    State(st): State<HrState>,
    _u: AuthUser,
) -> AppResult<ApiResponse<serde_json::Value>> {
    let emp_total: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM hr_employee WHERE deleted_at IS NULL")
            .fetch_one(&st.pool)
            .await?;
    let active: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM hr_employee WHERE deleted_at IS NULL AND status = 'active'",
    )
    .fetch_one(&st.pool)
    .await?;
    let expiring: i64 = sqlx::query_scalar(&format!(
        "SELECT COUNT(*) FROM hr_contract WHERE status = 'active' AND end_date IS NOT NULL
         AND end_date <= {d_today_p90}",
        d_today_p90 = oa_infra::dialect::today_days(90)
    ))
    .fetch_one(&st.pool)
    .await?;
    let rewards: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM hr_reward")
        .fetch_one(&st.pool)
        .await?;
    let trainings: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM hr_training")
        .fetch_one(&st.pool)
        .await?;
    Ok(ApiResponse::ok(serde_json::json!({
        "empTotal": emp_total,
        "active": active,
        "contractExpiring": expiring,
        "rewards": rewards,
        "trainings": trainings,
    })))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::Serialize;
    use serde_json::Value;

    /// 最小测试结构体：只含 id_card 字段，用于驱动 mask_idcard 序列化。
    #[derive(Serialize)]
    struct Wrapper {
        #[serde(serialize_with = "mask_idcard")]
        id_card: Option<String>,
    }

    fn masked(id: Option<&str>) -> Value {
        let w = Wrapper {
            id_card: id.map(|s| s.to_string()),
        };
        let json = serde_json::to_value(&w).expect("序列化不应失败");
        json["id_card"].clone()
    }

    // ── None 输出 null ────────────────────────────────────────────
    #[test]
    fn none_serializes_to_null() {
        assert_eq!(masked(None), Value::Null);
    }

    // ── 标准 18 位身份证：前 6 后 4，中间 6 星 ─────────────────────
    #[test]
    fn standard_18_digit_id_is_masked_correctly() {
        let result = masked(Some("110101199003077777"));
        assert_eq!(result, "110101******7777");
    }

    // ── 恰好 10 位（边界值）：正常脱敏 ──────────────────────────────
    #[test]
    fn exactly_10_chars_masks_correctly() {
        // 前 6 = "123456"，后 4 = "7890"
        let result = masked(Some("1234567890"));
        assert_eq!(result, "123456******7890");
    }

    // ── 少于 10 位：统一返回 "****" ─────────────────────────────────
    #[test]
    fn less_than_10_chars_returns_stars() {
        assert_eq!(masked(Some("12345")), "****");
        assert_eq!(masked(Some("123456789")), "****"); // 9 位
        assert_eq!(masked(Some("a")), "****");
        assert_eq!(masked(Some("")), "****"); // 0 位
    }

    // ── 含中文（多字节 UTF-8）不 panic，按字符数正确处理 ────────────
    #[test]
    fn chinese_chars_do_not_panic_and_mask_correctly() {
        // "张三李四王五赵六陈七" = 10 个汉字（>= 10）→ 正常脱敏：前 6 后 4
        let result = masked(Some("张三李四王五赵六陈七"));
        assert_eq!(result, "张三李四王五******赵六陈七");

        // 9 个汉字 → 少于 10 → "****"
        let result9 = masked(Some("一二三四五六七八九"));
        assert_eq!(result9, "****");

        // 10 个汉字 → 前 6 后 4
        let result10 = masked(Some("一二三四五六七八九十"));
        assert_eq!(result10, "一二三四五六******七八九十");
    }

    // ── 含 emoji（4 字节 UTF-8）不 panic ────────────────────────────
    #[test]
    fn emoji_chars_do_not_panic() {
        // 10 个 emoji（每个 4 字节）
        let emoji10 = "😀😁😂😃😄😅😆😇😈😉";
        let result = masked(Some(emoji10));
        // 前 6 emoji + ****** + 后 4 emoji，序列化不应 panic
        assert!(
            result.is_string(),
            "含 emoji 的输入序列化应返回字符串而非 panic"
        );
        let s = result.as_str().unwrap();
        assert!(s.contains("******"), "应含遮码星号");
    }

    // ── 混合 ASCII + 汉字 + emoji（多字节混合），不 panic ────────────
    #[test]
    fn mixed_multibyte_does_not_panic() {
        // 6 ASCII + 4 汉字 = 10 chars → 正常脱敏
        let mixed = "ABC123一二三四";
        let result = masked(Some(mixed));
        assert_eq!(result, "ABC123******一二三四");
    }
}
