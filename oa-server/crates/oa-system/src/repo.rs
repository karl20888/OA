//! sys_user / sys_user_role / sys_log_op 仓储层（裸 sqlx，不依赖 query! 宏）
use oa_common::{AppError, AppResult};
use oa_infra::DbPool;

use crate::entity::{LogOpRow, UserRow};

/// 用户列表筛选条件
#[derive(Debug, Default, Clone)]
pub struct UserFilter {
    pub keyword: Option<String>,
    pub status: Option<i64>,
    pub dept_id: Option<i64>,
    /// 数据范围附加 WHERE 片段（含前导 " AND ..."），由 service 层依登录者数据权限算出。
    /// 片段中只允许内联 i64（dept/company/user id），不接受用户输入，故无注入风险。
    pub extra_where: Option<String>,
}

const USER_COLUMNS: &str = "
    id, username, password_hash, nickname, real_name, gender, avatar_url,
    mobile, email, emp_no, company_id, dept_id, dept_name, position_id, position_name,
    status, is_admin, hire_date, resign_date, expire_date,
    last_login_at, last_login_ip, pwd_changed_at, pwd_failed_cnt, remark,
    created_at, created_by, updated_at, updated_by, deleted_at
";

// ───── User ─────

pub async fn count_users(pool: &DbPool, f: &UserFilter) -> AppResult<i64> {
    let mut sql = String::from("SELECT COUNT(*) FROM sys_user WHERE deleted_at IS NULL");
    let mut binds: Vec<String> = vec![];
    if let Some(k) = &f.keyword {
        sql.push_str(" AND (username LIKE ? OR nickname LIKE ? OR mobile LIKE ?)");
        let like = format!("%{k}%");
        binds.push(like.clone());
        binds.push(like.clone());
        binds.push(like);
    }
    if let Some(s) = f.status {
        sql.push_str(&format!(" AND status = {s}"));
    }
    if let Some(d) = f.dept_id {
        sql.push_str(&format!(" AND dept_id = {d}"));
    }
    if let Some(w) = &f.extra_where {
        sql.push_str(w);
    }
    let mut q = sqlx::query_scalar::<_, i64>(&sql);
    for b in &binds {
        q = q.bind(b);
    }
    Ok(q.fetch_one(pool).await?)
}

pub async fn list_users(
    pool: &DbPool,
    f: &UserFilter,
    offset: u32,
    limit: u32,
) -> AppResult<Vec<UserRow>> {
    let mut sql = format!(
        "SELECT {cols} FROM sys_user WHERE deleted_at IS NULL",
        cols = USER_COLUMNS
    );
    let mut binds: Vec<String> = vec![];
    if let Some(k) = &f.keyword {
        sql.push_str(" AND (username LIKE ? OR nickname LIKE ? OR mobile LIKE ?)");
        let like = format!("%{k}%");
        binds.push(like.clone());
        binds.push(like.clone());
        binds.push(like);
    }
    if let Some(s) = f.status {
        sql.push_str(&format!(" AND status = {s}"));
    }
    if let Some(d) = f.dept_id {
        sql.push_str(&format!(" AND dept_id = {d}"));
    }
    if let Some(w) = &f.extra_where {
        sql.push_str(w);
    }
    sql.push_str(&format!(" ORDER BY id DESC LIMIT {limit} OFFSET {offset}"));

    let mut q = sqlx::query_as::<_, UserRow>(&sql);
    for b in &binds {
        q = q.bind(b);
    }
    Ok(q.fetch_all(pool).await?)
}

pub async fn find_by_id(pool: &DbPool, id: i64) -> AppResult<Option<UserRow>> {
    let sql = format!(
        "SELECT {cols} FROM sys_user WHERE id = ? AND deleted_at IS NULL",
        cols = USER_COLUMNS
    );
    Ok(sqlx::query_as::<_, UserRow>(&sql)
        .bind(id)
        .fetch_optional(pool)
        .await?)
}

pub async fn find_by_username(pool: &DbPool, username: &str) -> AppResult<Option<UserRow>> {
    let sql = format!(
        "SELECT {cols} FROM sys_user WHERE username = ? AND deleted_at IS NULL",
        cols = USER_COLUMNS
    );
    Ok(sqlx::query_as::<_, UserRow>(&sql)
        .bind(username)
        .fetch_optional(pool)
        .await?)
}

pub async fn count_total(pool: &DbPool) -> AppResult<i64> {
    Ok(
        sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM sys_user WHERE deleted_at IS NULL")
            .fetch_one(pool)
            .await?,
    )
}

#[allow(clippy::too_many_arguments)]
pub struct NewUser<'a> {
    pub username: &'a str,
    pub password_hash: &'a str,
    pub nickname: &'a str,
    pub real_name: Option<&'a str>,
    pub mobile: Option<&'a str>,
    pub email: Option<&'a str>,
    pub emp_no: Option<&'a str>,
    pub dept_id: Option<i64>,
    pub dept_name: Option<&'a str>,
    pub position_name: Option<&'a str>,
    pub gender: Option<i64>,
    pub expire_date: Option<&'a str>,
    pub remark: Option<&'a str>,
    pub creator_id: i64,
    pub is_admin: i64,
}

pub async fn insert_user(pool: &DbPool, u: NewUser<'_>) -> AppResult<i64> {
    let id = oa_infra::insert_returning_id!(
        pool,
        "INSERT INTO sys_user
            (username, password_hash, nickname, real_name, mobile, email, emp_no,
             dept_id, dept_name, position_name, gender, expire_date, remark, is_admin,
             status, pwd_failed_cnt, created_by, updated_by)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, 1, 0, ?, ?)",
        u.username,
        u.password_hash,
        u.nickname,
        u.real_name,
        u.mobile,
        u.email,
        u.emp_no,
        u.dept_id,
        u.dept_name,
        u.position_name,
        u.gender,
        u.expire_date,
        u.remark,
        u.is_admin,
        u.creator_id,
        u.creator_id,
    )?;
    Ok(id)
}

pub struct UpdateUser<'a> {
    pub nickname: Option<&'a str>,
    pub real_name: Option<&'a str>,
    pub mobile: Option<&'a str>,
    pub email: Option<&'a str>,
    pub emp_no: Option<&'a str>,
    pub dept_id: Option<i64>,
    pub dept_name: Option<&'a str>,
    pub position_name: Option<&'a str>,
    pub gender: Option<i64>,
    pub expire_date: Option<&'a str>,
    pub remark: Option<&'a str>,
    pub updater_id: i64,
}

pub async fn update_user(pool: &DbPool, id: i64, u: UpdateUser<'_>) -> AppResult<()> {
    let n = sqlx::query(&format!(
        "UPDATE sys_user SET
            nickname     = COALESCE(?, nickname),
            real_name    = COALESCE(?, real_name),
            mobile       = COALESCE(?, mobile),
            email        = COALESCE(?, email),
            emp_no       = COALESCE(?, emp_no),
            dept_id      = COALESCE(?, dept_id),
            dept_name    = COALESCE(?, dept_name),
            position_name= COALESCE(?, position_name),
            gender       = COALESCE(?, gender),
            expire_date  = COALESCE(?, expire_date),
            remark       = COALESCE(?, remark),
            updated_by   = ?,
            updated_at   = {now}
         WHERE id = ? AND deleted_at IS NULL",
        now = oa_infra::dialect::NOW
    ))
    .bind(u.nickname)
    .bind(u.real_name)
    .bind(u.mobile)
    .bind(u.email)
    .bind(u.emp_no)
    .bind(u.dept_id)
    .bind(u.dept_name)
    .bind(u.position_name)
    .bind(u.gender)
    .bind(u.expire_date)
    .bind(u.remark)
    .bind(u.updater_id)
    .bind(id)
    .execute(pool)
    .await?
    .rows_affected();
    if n == 0 {
        return Err(AppError::NotFound(format!("用户 {id} 不存在")));
    }
    Ok(())
}

pub async fn set_status(pool: &DbPool, id: i64, status: i64, operator_id: i64) -> AppResult<()> {
    // 禁用(0)/离职(2) 等非启用态：同步递增 token_version，立即吊销该用户已签发的全部 token。
    // 启用(1) 不递增（用户本无有效会话需要踢）。
    let bump = if status != 1 {
        ", token_version = token_version + 1"
    } else {
        ""
    };
    let n = sqlx::query(&format!(
        "UPDATE sys_user SET status = ?, updated_by = ?, updated_at = {now}{bump}
         WHERE id = ? AND deleted_at IS NULL",
        now = oa_infra::dialect::NOW
    ))
    .bind(status)
    .bind(operator_id)
    .bind(id)
    .execute(pool)
    .await?
    .rows_affected();
    if n == 0 {
        return Err(AppError::NotFound(format!("用户 {id} 不存在")));
    }
    Ok(())
}

pub async fn set_password(
    pool: &DbPool,
    id: i64,
    new_hash: &str,
    operator_id: i64,
) -> AppResult<()> {
    // 改密同步递增 token_version：旧 token（含 refresh）立即失效，强制重新登录。
    let n = sqlx::query(&format!(
        "UPDATE sys_user SET
            password_hash  = ?,
            pwd_failed_cnt = 0,
            pwd_changed_at = {now},
            token_version  = token_version + 1,
            updated_by     = ?,
            updated_at     = {now}
         WHERE id = ? AND deleted_at IS NULL",
        now = oa_infra::dialect::NOW
    ))
    .bind(new_hash)
    .bind(operator_id)
    .bind(id)
    .execute(pool)
    .await?
    .rows_affected();
    if n == 0 {
        return Err(AppError::NotFound(format!("用户 {id} 不存在")));
    }
    Ok(())
}

pub async fn soft_delete(pool: &DbPool, id: i64, operator_id: i64) -> AppResult<()> {
    // 注销（软删）同步递增 token_version：旧 token 立即失效。
    let n = sqlx::query(&format!(
        "UPDATE sys_user SET
            deleted_at = {now},
            updated_by = ?,
            status     = 0,
            token_version = token_version + 1
         WHERE id = ? AND deleted_at IS NULL",
        now = oa_infra::dialect::NOW
    ))
    .bind(operator_id)
    .bind(id)
    .execute(pool)
    .await?
    .rows_affected();
    if n == 0 {
        return Err(AppError::NotFound(format!("用户 {id} 不存在")));
    }
    Ok(())
}

pub async fn touch_last_login(pool: &DbPool, id: i64, ip: Option<&str>) -> AppResult<()> {
    sqlx::query(&format!(
        "UPDATE sys_user SET
            last_login_at = {now},
            last_login_ip = ?,
            pwd_failed_cnt = 0
         WHERE id = ?",
        now = oa_infra::dialect::NOW
    ))
    .bind(ip)
    .bind(id)
    .execute(pool)
    .await?;
    Ok(())
}

// ───── User Roles ─────

pub async fn roles_of(pool: &DbPool, user_id: i64) -> AppResult<Vec<String>> {
    let rows: Vec<(String,)> =
        sqlx::query_as("SELECT role_code FROM sys_user_role WHERE user_id = ? ORDER BY role_code")
            .bind(user_id)
            .fetch_all(pool)
            .await?;
    Ok(rows.into_iter().map(|(r,)| r).collect())
}

/// 批量取多个用户的角色（消除用户列表 N+1：一次 IN 查询代替逐行 roles_of）。
/// ids 全是 i64（来自本页 rows），内联安全，与 data_scope_where 内联 i64 的做法一致。
pub async fn roles_of_users(pool: &DbPool, ids: &[i64]) -> AppResult<Vec<(i64, String)>> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let in_list = ids
        .iter()
        .map(|i| i.to_string())
        .collect::<Vec<_>>()
        .join(",");
    let sql = format!(
        "SELECT user_id, role_code FROM sys_user_role
         WHERE user_id IN ({in_list}) ORDER BY user_id, role_code"
    );
    let rows: Vec<(i64, String)> = sqlx::query_as(&sql).fetch_all(pool).await?;
    Ok(rows)
}

pub async fn replace_roles(pool: &DbPool, user_id: i64, roles: &[String]) -> AppResult<()> {
    let mut tx = pool.begin().await?;
    sqlx::query("DELETE FROM sys_user_role WHERE user_id = ?")
        .bind(user_id)
        .execute(&mut *tx)
        .await?;
    for r in roles {
        sqlx::query("INSERT INTO sys_user_role(user_id, role_code) VALUES (?, ?)")
            .bind(user_id)
            .bind(r)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;
    Ok(())
}

// ───── Log Op ─────

#[allow(clippy::too_many_arguments)]
pub async fn insert_log_op(
    pool: &DbPool,
    trace_id: Option<String>,
    user_id: Option<i64>,
    username: Option<String>,
    module: &str,
    action: &str,
    method: Option<&str>,
    url: Option<&str>,
    ip: Option<&str>,
    ua: Option<&str>,
    result: i64,
    status_code: Option<i64>,
    err_msg: Option<&str>,
    cost_ms: i64,
) -> AppResult<()> {
    sqlx::query(
        "INSERT INTO sys_log_op
            (trace_id, user_id, username, module, action,
             method, url, ip, ua, result, status_code, err_msg, cost_ms)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(trace_id)
    .bind(user_id)
    .bind(username)
    .bind(module)
    .bind(action)
    .bind(method)
    .bind(url)
    .bind(ip)
    .bind(ua)
    .bind(result)
    .bind(status_code)
    .bind(err_msg)
    .bind(cost_ms)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn list_log_op(
    pool: &DbPool,
    user_id: Option<i64>,
    limit: u32,
) -> AppResult<Vec<LogOpRow>> {
    let mut sql = String::from("SELECT * FROM sys_log_op WHERE 1=1");
    if let Some(u) = user_id {
        sql.push_str(&format!(" AND user_id = {u}"));
    }
    sql.push_str(&format!(" ORDER BY id DESC LIMIT {limit}"));
    Ok(sqlx::query_as::<_, LogOpRow>(&sql).fetch_all(pool).await?)
}
