//! 仓储层：4 张表的 sqlx 查询
use oa_common::{AppError, AppResult};
use oa_infra::DbPool;

use crate::entity::{CompanyRow, DeptRow, PositionRow, RoleRow};

const COMPANY_COLS: &str =
    "id, parent_id, comp_code, comp_name, short_name, comp_type, legal_person, address,
     contact, contact_tel, sort_no, status, remark, created_at, updated_at";
const DEPT_COLS: &str =
    "id, company_id, parent_id, dept_code, dept_name, dept_level, leader_id, leader_name,
     path, sort_no, status, remark, created_at, updated_at";
const POSITION_COLS: &str =
    "id, pos_code, pos_name, category, duty, level_no, parent_id, sort_no, status, created_at, updated_at";
const ROLE_COLS: &str =
    "id, role_code, role_name, data_scope, is_builtin, status, sort_no, remark, created_at, updated_at";

// ───── Company ─────

pub async fn list_companies(pool: &DbPool) -> AppResult<Vec<CompanyRow>> {
    let sql = format!(
        "SELECT {COMPANY_COLS} FROM org_company
         WHERE deleted_at IS NULL ORDER BY sort_no, id"
    );
    Ok(sqlx::query_as::<_, CompanyRow>(&sql)
        .fetch_all(pool)
        .await?)
}

pub async fn find_company(pool: &DbPool, id: i64) -> AppResult<Option<CompanyRow>> {
    let sql = format!("SELECT {COMPANY_COLS} FROM org_company WHERE id = ? AND deleted_at IS NULL");
    Ok(sqlx::query_as::<_, CompanyRow>(&sql)
        .bind(id)
        .fetch_optional(pool)
        .await?)
}

pub struct NewCompany<'a> {
    pub parent_id: Option<i64>,
    pub comp_code: &'a str,
    pub comp_name: &'a str,
    pub short_name: Option<&'a str>,
    pub comp_type: i64,
    pub legal_person: Option<&'a str>,
    pub address: Option<&'a str>,
    pub contact: Option<&'a str>,
    pub contact_tel: Option<&'a str>,
    pub remark: Option<&'a str>,
    pub creator_id: i64,
}

pub async fn insert_company(pool: &DbPool, c: NewCompany<'_>) -> AppResult<i64> {
    let id = oa_infra::insert_returning_id!(
        pool,
        "INSERT INTO org_company
            (parent_id, comp_code, comp_name, short_name, comp_type,
             legal_person, address, contact, contact_tel, remark,
             status, sort_no, created_by, updated_by)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, 1, 0, ?, ?)",
        c.parent_id,
        c.comp_code,
        c.comp_name,
        c.short_name,
        c.comp_type,
        c.legal_person,
        c.address,
        c.contact,
        c.contact_tel,
        c.remark,
        c.creator_id,
        c.creator_id,
    )?;
    Ok(id)
}

pub struct UpdateCompany<'a> {
    pub comp_name: Option<&'a str>,
    pub short_name: Option<&'a str>,
    pub legal_person: Option<&'a str>,
    pub address: Option<&'a str>,
    pub contact: Option<&'a str>,
    pub contact_tel: Option<&'a str>,
    pub remark: Option<&'a str>,
    pub status: Option<i64>,
    pub updater_id: i64,
}

pub async fn update_company(pool: &DbPool, id: i64, u: UpdateCompany<'_>) -> AppResult<()> {
    let n = sqlx::query(&format!(
        "UPDATE org_company SET
            comp_name    = COALESCE(?, comp_name),
            short_name   = COALESCE(?, short_name),
            legal_person = COALESCE(?, legal_person),
            address      = COALESCE(?, address),
            contact      = COALESCE(?, contact),
            contact_tel  = COALESCE(?, contact_tel),
            remark       = COALESCE(?, remark),
            status       = COALESCE(?, status),
            updated_by   = ?,
            updated_at   = {now}
         WHERE id = ? AND deleted_at IS NULL",
        now = oa_infra::dialect::NOW
    ))
    .bind(u.comp_name)
    .bind(u.short_name)
    .bind(u.legal_person)
    .bind(u.address)
    .bind(u.contact)
    .bind(u.contact_tel)
    .bind(u.remark)
    .bind(u.status)
    .bind(u.updater_id)
    .bind(id)
    .execute(pool)
    .await?
    .rows_affected();
    if n == 0 {
        return Err(AppError::NotFound(format!("公司 {id} 不存在")));
    }
    Ok(())
}

pub async fn delete_company(pool: &DbPool, id: i64, operator_id: i64) -> AppResult<()> {
    // 检查是否还有部门
    let dept_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM org_dept WHERE company_id = ? AND deleted_at IS NULL",
    )
    .bind(id)
    .fetch_one(pool)
    .await?;
    if dept_count > 0 {
        return Err(AppError::Business(format!(
            "该公司下还有 {dept_count} 个部门，请先迁移或删除"
        )));
    }
    let n = sqlx::query(&format!(
        "UPDATE org_company SET
            deleted_at = {now},
            updated_by = ?,
            status     = 0
         WHERE id = ? AND deleted_at IS NULL",
        now = oa_infra::dialect::NOW
    ))
    .bind(operator_id)
    .bind(id)
    .execute(pool)
    .await?
    .rows_affected();
    if n == 0 {
        return Err(AppError::NotFound(format!("公司 {id} 不存在")));
    }
    Ok(())
}

// ───── Dept ─────

pub async fn list_depts(pool: &DbPool, company_id: Option<i64>) -> AppResult<Vec<DeptRow>> {
    let mut sql = format!("SELECT {DEPT_COLS} FROM org_dept WHERE deleted_at IS NULL");
    if let Some(cid) = company_id {
        sql.push_str(&format!(" AND company_id = {cid}"));
    }
    sql.push_str(" ORDER BY sort_no, id");
    Ok(sqlx::query_as::<_, DeptRow>(&sql).fetch_all(pool).await?)
}

pub async fn find_dept(pool: &DbPool, id: i64) -> AppResult<Option<DeptRow>> {
    let sql = format!("SELECT {DEPT_COLS} FROM org_dept WHERE id = ? AND deleted_at IS NULL");
    Ok(sqlx::query_as::<_, DeptRow>(&sql)
        .bind(id)
        .fetch_optional(pool)
        .await?)
}

pub struct NewDept<'a> {
    pub company_id: i64,
    pub parent_id: Option<i64>,
    pub dept_code: &'a str,
    pub dept_name: &'a str,
    pub dept_level: i64,
    pub leader_id: Option<i64>,
    pub leader_name: Option<&'a str>,
    pub remark: Option<&'a str>,
    pub creator_id: i64,
}

pub async fn insert_dept(pool: &DbPool, d: NewDept<'_>) -> AppResult<i64> {
    // 先 INSERT 获取 id，再用 id 计算 path
    let id: i64 = oa_infra::insert_returning_id!(
        pool,
        "INSERT INTO org_dept
            (company_id, parent_id, dept_code, dept_name, dept_level,
             leader_id, leader_name, remark, status, sort_no,
             created_by, updated_by)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, 1, 0, ?, ?)",
        d.company_id,
        d.parent_id,
        d.dept_code,
        d.dept_name,
        d.dept_level,
        d.leader_id,
        d.leader_name,
        d.remark,
        d.creator_id,
        d.creator_id,
    )?;

    // 计算物化路径
    let path = if let Some(pid) = d.parent_id {
        let parent_path: Option<String> =
            sqlx::query_scalar("SELECT path FROM org_dept WHERE id = ?")
                .bind(pid)
                .fetch_optional(pool)
                .await?;
        format!("{}/{}", parent_path.unwrap_or_default(), id)
    } else {
        format!("/{id}")
    };
    sqlx::query("UPDATE org_dept SET path = ? WHERE id = ?")
        .bind(&path)
        .bind(id)
        .execute(pool)
        .await?;
    Ok(id)
}

pub struct UpdateDept<'a> {
    pub dept_name: Option<&'a str>,
    pub leader_id: Option<i64>,
    pub leader_name: Option<&'a str>,
    pub remark: Option<&'a str>,
    pub status: Option<i64>,
    pub updater_id: i64,
}

pub async fn update_dept(pool: &DbPool, id: i64, u: UpdateDept<'_>) -> AppResult<()> {
    let n = sqlx::query(&format!(
        "UPDATE org_dept SET
            dept_name   = COALESCE(?, dept_name),
            leader_id   = COALESCE(?, leader_id),
            leader_name = COALESCE(?, leader_name),
            remark      = COALESCE(?, remark),
            status      = COALESCE(?, status),
            updated_by  = ?,
            updated_at  = {now}
         WHERE id = ? AND deleted_at IS NULL",
        now = oa_infra::dialect::NOW
    ))
    .bind(u.dept_name)
    .bind(u.leader_id)
    .bind(u.leader_name)
    .bind(u.remark)
    .bind(u.status)
    .bind(u.updater_id)
    .bind(id)
    .execute(pool)
    .await?
    .rows_affected();
    if n == 0 {
        return Err(AppError::NotFound(format!("部门 {id} 不存在")));
    }
    Ok(())
}

pub async fn delete_dept(pool: &DbPool, id: i64, operator_id: i64) -> AppResult<()> {
    // 检查子部门
    let sub: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM org_dept WHERE parent_id = ? AND deleted_at IS NULL",
    )
    .bind(id)
    .fetch_one(pool)
    .await?;
    if sub > 0 {
        return Err(AppError::Business(format!("该部门下还有 {sub} 个子部门")));
    }
    // 检查员工
    let users: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM sys_user WHERE dept_id = ? AND deleted_at IS NULL",
    )
    .bind(id)
    .fetch_one(pool)
    .await?;
    if users > 0 {
        return Err(AppError::Business(format!("该部门下还有 {users} 名员工")));
    }
    let n = sqlx::query(&format!(
        "UPDATE org_dept SET
            deleted_at = {now},
            updated_by = ?,
            status     = 0
         WHERE id = ? AND deleted_at IS NULL",
        now = oa_infra::dialect::NOW
    ))
    .bind(operator_id)
    .bind(id)
    .execute(pool)
    .await?
    .rows_affected();
    if n == 0 {
        return Err(AppError::NotFound(format!("部门 {id} 不存在")));
    }
    Ok(())
}

pub async fn find_dept_by_name_in_company(
    pool: &DbPool,
    company_id: i64,
    name: &str,
) -> AppResult<Option<DeptRow>> {
    let sql = format!(
        "SELECT {DEPT_COLS} FROM org_dept
         WHERE company_id = ? AND dept_name = ? AND deleted_at IS NULL LIMIT 1"
    );
    Ok(sqlx::query_as::<_, DeptRow>(&sql)
        .bind(company_id)
        .bind(name)
        .fetch_optional(pool)
        .await?)
}

// ───── Position ─────

pub async fn list_positions(pool: &DbPool) -> AppResult<Vec<PositionRow>> {
    let sql = format!(
        "SELECT {POSITION_COLS} FROM org_position
         WHERE deleted_at IS NULL ORDER BY sort_no, id"
    );
    Ok(sqlx::query_as::<_, PositionRow>(&sql)
        .fetch_all(pool)
        .await?)
}

pub async fn find_position(pool: &DbPool, id: i64) -> AppResult<Option<PositionRow>> {
    let sql =
        format!("SELECT {POSITION_COLS} FROM org_position WHERE id = ? AND deleted_at IS NULL");
    Ok(sqlx::query_as::<_, PositionRow>(&sql)
        .bind(id)
        .fetch_optional(pool)
        .await?)
}

pub struct NewPosition<'a> {
    pub pos_code: &'a str,
    pub pos_name: &'a str,
    pub category: Option<&'a str>,
    pub duty: Option<&'a str>,
    pub level_no: Option<i64>,
    pub parent_id: Option<i64>,
    pub creator_id: i64,
}

pub async fn insert_position(pool: &DbPool, p: NewPosition<'_>) -> AppResult<i64> {
    let id = oa_infra::insert_returning_id!(
        pool,
        "INSERT INTO org_position
            (pos_code, pos_name, category, duty, level_no, parent_id,
             status, sort_no, created_by, updated_by)
         VALUES (?, ?, ?, ?, ?, ?, 1, 0, ?, ?)",
        p.pos_code,
        p.pos_name,
        p.category,
        p.duty,
        p.level_no,
        p.parent_id,
        p.creator_id,
        p.creator_id,
    )?;
    Ok(id)
}

pub struct UpdatePosition<'a> {
    pub pos_name: Option<&'a str>,
    pub category: Option<&'a str>,
    pub duty: Option<&'a str>,
    pub level_no: Option<i64>,
    pub parent_id: Option<i64>,
    pub updater_id: i64,
}

pub async fn update_position(pool: &DbPool, id: i64, u: UpdatePosition<'_>) -> AppResult<()> {
    let n = sqlx::query(&format!(
        "UPDATE org_position SET
            pos_name = COALESCE(?, pos_name),
            category = COALESCE(?, category),
            duty = COALESCE(?, duty),
            level_no = COALESCE(?, level_no),
            parent_id = COALESCE(?, parent_id),
            updated_at = {now}, updated_by = ?
         WHERE id = ? AND deleted_at IS NULL",
        now = oa_infra::dialect::NOW
    ))
    .bind(u.pos_name)
    .bind(u.category)
    .bind(u.duty)
    .bind(u.level_no)
    .bind(u.parent_id)
    .bind(u.updater_id)
    .bind(id)
    .execute(pool)
    .await?
    .rows_affected();
    if n == 0 {
        return Err(AppError::NotFound(format!("岗位 {id} 不存在")));
    }
    Ok(())
}

/// 岗位移动（item11）：改 parent_id（岗位无物化 path 列，故不级联）+ 同级重排 sort_no。
/// 调用前由 service 做自环/子孙检测（不能挂到自身或自己的子孙下）。
pub async fn move_position(
    pool: &DbPool,
    id: i64,
    new_parent_id: Option<i64>,
    before_id: Option<i64>,
    operator_id: i64,
) -> AppResult<()> {
    let mut tx = pool.begin().await?;
    let n = sqlx::query(&format!(
        "UPDATE org_position SET
            parent_id  = ?,
            updated_by = ?,
            updated_at = {now}
         WHERE id = ? AND deleted_at IS NULL",
        now = oa_infra::dialect::NOW
    ))
    .bind(new_parent_id)
    .bind(operator_id)
    .bind(id)
    .execute(&mut *tx)
    .await?
    .rows_affected();
    if n == 0 {
        return Err(AppError::NotFound(format!("岗位 {id} 不存在")));
    }

    // 同级重排：把本岗位按 before_id 插到新父层，整层 sort_no 重写为 0,1,2…
    // 岗位无 company 维度，按 parent 分层（根层 parent_id IS NULL）。
    let sibling_ids: Vec<i64> = if let Some(pid) = new_parent_id {
        sqlx::query_scalar(
            "SELECT id FROM org_position
             WHERE parent_id = ? AND deleted_at IS NULL
             ORDER BY sort_no, id",
        )
        .bind(pid)
        .fetch_all(&mut *tx)
        .await?
    } else {
        sqlx::query_scalar(
            "SELECT id FROM org_position
             WHERE parent_id IS NULL AND deleted_at IS NULL
             ORDER BY sort_no, id",
        )
        .fetch_all(&mut *tx)
        .await?
    };
    let ordered = reorder_siblings(&sibling_ids, id, before_id);
    for (idx, sid) in ordered.iter().enumerate() {
        sqlx::query(&format!(
            "UPDATE org_position SET sort_no = ?, updated_at = {now} WHERE id = ?",
            now = oa_infra::dialect::NOW
        ))
        .bind(idx as i64)
        .bind(sid)
        .execute(&mut *tx)
        .await?;
    }

    tx.commit().await?;
    Ok(())
}

/// 岗位的直接父 id（用于自环检测向上遍历）。岗位不存在/已删返回 None。
pub async fn position_parent_id(pool: &DbPool, id: i64) -> AppResult<Option<i64>> {
    let pid: Option<Option<i64>> = sqlx::query_scalar(
        "SELECT parent_id FROM org_position WHERE id = ? AND deleted_at IS NULL",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    Ok(pid.flatten())
}

// ───── 岗位-用户（一岗多人/一人多岗）─────

pub async fn add_user_position(pool: &DbPool, user_id: i64, position_id: i64) -> AppResult<()> {
    let ii = oa_infra::dialect::INSERT_OR_IGNORE_INTO;
    sqlx::query(&format!(
        "{ii} user_position(user_id, position_id) VALUES (?, ?)"
    ))
    .bind(user_id)
    .bind(position_id)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn remove_user_position(pool: &DbPool, user_id: i64, position_id: i64) -> AppResult<()> {
    sqlx::query("DELETE FROM user_position WHERE user_id = ? AND position_id = ?")
        .bind(user_id)
        .bind(position_id)
        .execute(pool)
        .await?;
    Ok(())
}

/// 岗位下的用户 (id, username, nickname)
pub async fn users_of_position(
    pool: &DbPool,
    position_id: i64,
) -> AppResult<Vec<(i64, String, Option<String>)>> {
    let rows: Vec<(i64, String, Option<String>)> = sqlx::query_as(
        "SELECT u.id, u.username, u.nickname
         FROM user_position up JOIN sys_user u ON u.id = up.user_id
         WHERE up.position_id = ? AND u.deleted_at IS NULL
         ORDER BY u.id",
    )
    .bind(position_id)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

/// 用户的岗位 id 列表（一人多岗）
pub async fn positions_of_user(pool: &DbPool, user_id: i64) -> AppResult<Vec<i64>> {
    let rows: Vec<(i64,)> =
        sqlx::query_as("SELECT position_id FROM user_position WHERE user_id = ?")
            .bind(user_id)
            .fetch_all(pool)
            .await?;
    Ok(rows.into_iter().map(|(v,)| v).collect())
}

/// 批量取多个用户的岗位 id（消除用户列表 N+1：一次 IN 查询代替逐行 positions_of_user）。
/// ids 全是 i64（来自本页 rows），内联安全，与 roles_of_users 的做法一致。
pub async fn positions_of_users(pool: &DbPool, ids: &[i64]) -> AppResult<Vec<(i64, i64)>> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let in_list = ids
        .iter()
        .map(|i| i.to_string())
        .collect::<Vec<_>>()
        .join(",");
    let sql = format!(
        "SELECT user_id, position_id FROM user_position
         WHERE user_id IN ({in_list}) ORDER BY user_id, position_id"
    );
    let rows: Vec<(i64, i64)> = sqlx::query_as(&sql).fetch_all(pool).await?;
    Ok(rows)
}

/// 替换式设置用户的岗位关联（item10 一人多岗）：DELETE 旧绑定 → INSERT 新绑定。
/// 参考 sys_user_role 的 replace_roles 写法；空集 = 清空该用户全部岗位。
pub async fn replace_user_positions(
    pool: &DbPool,
    user_id: i64,
    position_ids: &[i64],
) -> AppResult<()> {
    let mut tx = pool.begin().await?;
    sqlx::query("DELETE FROM user_position WHERE user_id = ?")
        .bind(user_id)
        .execute(&mut *tx)
        .await?;
    for pid in position_ids {
        sqlx::query("INSERT INTO user_position(user_id, position_id) VALUES (?, ?)")
            .bind(user_id)
            .bind(pid)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;
    Ok(())
}

/// 取岗位展示名（pos_name）。岗位不存在/已删返回 None。用于回填用户主岗名。
pub async fn position_name_of(pool: &DbPool, position_id: i64) -> AppResult<Option<String>> {
    Ok(
        sqlx::query_scalar("SELECT pos_name FROM org_position WHERE id = ? AND deleted_at IS NULL")
            .bind(position_id)
            .fetch_optional(pool)
            .await?,
    )
}

/// 取部门展示名（dept_name）。部门不存在/已删返回 None。用于回填用户部门名。
pub async fn dept_name_of(pool: &DbPool, dept_id: i64) -> AppResult<Option<String>> {
    Ok(
        sqlx::query_scalar("SELECT dept_name FROM org_dept WHERE id = ? AND deleted_at IS NULL")
            .bind(dept_id)
            .fetch_optional(pool)
            .await?,
    )
}

/// 取用户展示名（nickname / real_name 择一非空）。用于部门负责人姓名回填（item9）。
pub async fn user_display_name(pool: &DbPool, user_id: i64) -> AppResult<Option<String>> {
    let row: Option<(Option<String>, Option<String>)> = sqlx::query_as(
        "SELECT nickname, real_name FROM sys_user WHERE id = ? AND deleted_at IS NULL",
    )
    .bind(user_id)
    .fetch_optional(pool)
    .await?;
    Ok(row.and_then(|(nickname, real_name)| {
        let nn = nickname.filter(|s| !s.is_empty());
        let rn = real_name.filter(|s| !s.is_empty());
        nn.or(rn)
    }))
}

// ───── 岗位-权限绑定 ─────

pub async fn perms_of_position(pool: &DbPool, position_id: i64) -> AppResult<Vec<String>> {
    let rows: Vec<(String,)> =
        sqlx::query_as("SELECT perm_code FROM position_permission WHERE position_id = ?")
            .bind(position_id)
            .fetch_all(pool)
            .await?;
    Ok(rows.into_iter().map(|(c,)| c).collect())
}

/// 替换式绑定岗位权限（校验 perm_code 存在，复用角色授权的白名单校验思路）
pub async fn replace_position_perms(
    pool: &DbPool,
    position_id: i64,
    perm_codes: &[String],
) -> AppResult<()> {
    if !perm_codes.is_empty() {
        let valid: std::collections::HashSet<String> =
            sqlx::query_as::<_, (String,)>("SELECT perm_code FROM org_permission")
                .fetch_all(pool)
                .await?
                .into_iter()
                .map(|(c,)| c)
                .collect();
        if let Some(bad) = perm_codes.iter().find(|p| !valid.contains(*p)) {
            return Err(AppError::BadRequest(format!("非法权限码: {bad}")));
        }
    }
    let mut tx = pool.begin().await?;
    sqlx::query("DELETE FROM position_permission WHERE position_id = ?")
        .bind(position_id)
        .execute(&mut *tx)
        .await?;
    for p in perm_codes {
        sqlx::query("INSERT INTO position_permission(position_id, perm_code) VALUES (?, ?)")
            .bind(position_id)
            .bind(p)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;
    Ok(())
}

pub async fn delete_position(pool: &DbPool, id: i64, operator_id: i64) -> AppResult<()> {
    let n = sqlx::query(&format!(
        "UPDATE org_position SET
            deleted_at = {now},
            updated_by = ?
         WHERE id = ? AND deleted_at IS NULL",
        now = oa_infra::dialect::NOW
    ))
    .bind(operator_id)
    .bind(id)
    .execute(pool)
    .await?
    .rows_affected();
    if n == 0 {
        return Err(AppError::NotFound(format!("岗位 {id} 不存在")));
    }
    Ok(())
}

// ───── Role ─────

pub async fn list_roles(pool: &DbPool) -> AppResult<Vec<RoleRow>> {
    let sql =
        format!("SELECT {ROLE_COLS} FROM org_role WHERE deleted_at IS NULL ORDER BY sort_no, id");
    Ok(sqlx::query_as::<_, RoleRow>(&sql).fetch_all(pool).await?)
}

pub async fn find_role(pool: &DbPool, id: i64) -> AppResult<Option<RoleRow>> {
    let sql = format!("SELECT {ROLE_COLS} FROM org_role WHERE id = ? AND deleted_at IS NULL");
    Ok(sqlx::query_as::<_, RoleRow>(&sql)
        .bind(id)
        .fetch_optional(pool)
        .await?)
}

pub async fn find_role_by_code(pool: &DbPool, code: &str) -> AppResult<Option<RoleRow>> {
    let sql =
        format!("SELECT {ROLE_COLS} FROM org_role WHERE role_code = ? AND deleted_at IS NULL");
    Ok(sqlx::query_as::<_, RoleRow>(&sql)
        .bind(code)
        .fetch_optional(pool)
        .await?)
}

pub struct NewRole<'a> {
    pub role_code: &'a str,
    pub role_name: &'a str,
    pub data_scope: i64,
    pub remark: Option<&'a str>,
    pub creator_id: i64,
}

pub async fn insert_role(pool: &DbPool, r: NewRole<'_>) -> AppResult<i64> {
    let id = oa_infra::insert_returning_id!(
        pool,
        "INSERT INTO org_role
            (role_code, role_name, data_scope, remark,
             is_builtin, status, sort_no, created_by, updated_by)
         VALUES (?, ?, ?, ?, 0, 1, 99, ?, ?)",
        r.role_code,
        r.role_name,
        r.data_scope,
        r.remark,
        r.creator_id,
        r.creator_id,
    )?;
    Ok(id)
}

pub struct UpdateRole<'a> {
    pub role_name: Option<&'a str>,
    pub data_scope: Option<i64>,
    pub remark: Option<&'a str>,
    pub updater_id: i64,
}

pub async fn update_role(pool: &DbPool, id: i64, u: UpdateRole<'_>) -> AppResult<()> {
    let n = sqlx::query(&format!(
        "UPDATE org_role SET
            role_name  = COALESCE(?, role_name),
            data_scope = COALESCE(?, data_scope),
            remark     = COALESCE(?, remark),
            updated_by = ?,
            updated_at = {now}
         WHERE id = ? AND deleted_at IS NULL AND is_builtin = 0",
        now = oa_infra::dialect::NOW
    ))
    .bind(u.role_name)
    .bind(u.data_scope)
    .bind(u.remark)
    .bind(u.updater_id)
    .bind(id)
    .execute(pool)
    .await?
    .rows_affected();
    if n == 0 {
        return Err(AppError::Business(
            "角色不存在或为内置角色（不可修改）".into(),
        ));
    }
    Ok(())
}

pub async fn delete_role(pool: &DbPool, id: i64, operator_id: i64) -> AppResult<()> {
    let r = find_role(pool, id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("角色 {id} 不存在")))?;
    if r.is_builtin == 1 {
        return Err(AppError::Business("内置角色不可删除".into()));
    }
    // 检查绑定用户
    let bound: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM sys_user_role WHERE role_code = ?")
        .bind(&r.role_code)
        .fetch_one(pool)
        .await?;
    if bound > 0 {
        return Err(AppError::Business(format!("该角色还有 {bound} 个用户在用")));
    }
    sqlx::query(&format!(
        "UPDATE org_role SET deleted_at = {now}, updated_by = ? WHERE id = ?",
        now = oa_infra::dialect::NOW
    ))
    .bind(operator_id)
    .bind(id)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn count_users_per_role(pool: &DbPool) -> AppResult<Vec<(String, i64)>> {
    let rows: Vec<(String, i64)> = sqlx::query_as(
        "SELECT role_code, COUNT(*) FROM sys_user_role
         GROUP BY role_code",
    )
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

/// 某角色下绑定的用户清单：(id, username, nickname, real_name, dept_name, status)
pub async fn users_of_role(
    pool: &DbPool,
    role_code: &str,
) -> AppResult<Vec<(i64, String, String, Option<String>, Option<String>, i64)>> {
    let rows = sqlx::query_as(
        "SELECT u.id, u.username, u.nickname, u.real_name, d.dept_name, u.status
         FROM sys_user_role ur
         JOIN sys_user u ON u.id = ur.user_id AND u.deleted_at IS NULL
         LEFT JOIN org_dept d ON d.id = u.dept_id AND d.deleted_at IS NULL
         WHERE ur.role_code = ?
         ORDER BY u.id",
    )
    .bind(role_code)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

/// 计算同级重排后的有序 id 列表（纯函数，便于单测）。
///
/// - `ordered`：该层按当前 `sort_no, id` 排好序的全部兄弟 id（含 `moved_id`）。
/// - `moved_id`：被拖动的节点。
/// - `before_id`：要插到哪个兄弟之前；`None` 或不在列表中 → 追加到末尾。
///
/// 返回新的有序 id 列表，调用方据下标写回 `sort_no`（0,1,2,…）。
pub(crate) fn reorder_siblings(ordered: &[i64], moved_id: i64, before_id: Option<i64>) -> Vec<i64> {
    let mut rest: Vec<i64> = ordered.iter().copied().filter(|&x| x != moved_id).collect();
    let pos = match before_id {
        Some(b) => rest.iter().position(|&x| x == b).unwrap_or(rest.len()),
        None => rest.len(),
    };
    rest.insert(pos, moved_id);
    rest
}

// ───── Dept move (path cascade) ─────

pub async fn move_dept(
    pool: &DbPool,
    id: i64,
    new_parent_id: Option<i64>,
    before_id: Option<i64>,
    operator_id: i64,
) -> AppResult<()> {
    // 自环检测：new_parent 不能是 id 自己或其子孙
    if let Some(pid) = new_parent_id {
        if pid == id {
            return Err(AppError::Business("不能把部门挂到自己下面".into()));
        }
        let p_path: Option<String> =
            sqlx::query_scalar("SELECT path FROM org_dept WHERE id = ? AND deleted_at IS NULL")
                .bind(pid)
                .fetch_optional(pool)
                .await?;
        let p_path = p_path.unwrap_or_default();
        if p_path.split('/').any(|s| s == id.to_string()) {
            return Err(AppError::Business("不能挂到自己的子孙下".into()));
        }
    }

    let mut tx = pool.begin().await?;

    // 取当前节点 path 与新父 path
    let old_path: String =
        sqlx::query_scalar("SELECT COALESCE(path, '') FROM org_dept WHERE id = ?")
            .bind(id)
            .fetch_one(&mut *tx)
            .await?;

    let new_path: String = if let Some(pid) = new_parent_id {
        let pp: String = sqlx::query_scalar("SELECT COALESCE(path, '') FROM org_dept WHERE id = ?")
            .bind(pid)
            .fetch_one(&mut *tx)
            .await?;
        format!("{pp}/{id}")
    } else {
        format!("/{id}")
    };

    sqlx::query(&format!(
        "UPDATE org_dept SET
            parent_id  = ?,
            path       = ?,
            updated_by = ?,
            updated_at = {now}
         WHERE id = ?",
        now = oa_infra::dialect::NOW
    ))
    .bind(new_parent_id)
    .bind(&new_path)
    .bind(operator_id)
    .bind(id)
    .execute(&mut *tx)
    .await?;

    // 级联更新所有子孙 path：用 path LIKE 'old_path/%' 前缀替换。
    // 字符串拼接与子串截取的方言差异通过 dialect 片段屏蔽:
    //   SQLite -> path = ? || substr(path, length(?) + 1)
    //   MySQL  -> path = CONCAT(?, SUBSTRING(path, LENGTH(?) + 1))
    // 占位符顺序两分支一致(2 个用于 path 表达式 + 1 个用于 LIKE),bind 链复用。
    let like = format!("{old_path}/%");
    let path_expr = oa_infra::dialect::concat(
        "?",
        &oa_infra::dialect::substr_from("path", "length(?) + 1"),
    );
    sqlx::query(&format!(
        "UPDATE org_dept SET
            path = {path_expr},
            updated_at = {now}
         WHERE path LIKE ?",
        now = oa_infra::dialect::NOW
    ))
    .bind(&new_path)
    .bind(&old_path)
    .bind(&like)
    .execute(&mut *tx)
    .await?;

    // ② 同级重排：把本节点按 before_id 插到新父层，整层 sort_no 重写为 0,1,2…
    //    根层需按 company_id 隔离（不同公司的根部门各自成层）。
    let company_id: i64 = sqlx::query_scalar("SELECT company_id FROM org_dept WHERE id = ?")
        .bind(id)
        .fetch_one(&mut *tx)
        .await?;

    let sibling_ids: Vec<i64> = if let Some(pid) = new_parent_id {
        sqlx::query_scalar(
            "SELECT id FROM org_dept
             WHERE company_id = ? AND parent_id = ? AND deleted_at IS NULL
             ORDER BY sort_no, id",
        )
        .bind(company_id)
        .bind(pid)
        .fetch_all(&mut *tx)
        .await?
    } else {
        sqlx::query_scalar(
            "SELECT id FROM org_dept
             WHERE company_id = ? AND parent_id IS NULL AND deleted_at IS NULL
             ORDER BY sort_no, id",
        )
        .bind(company_id)
        .fetch_all(&mut *tx)
        .await?
    };

    let ordered = reorder_siblings(&sibling_ids, id, before_id);
    for (idx, sid) in ordered.iter().enumerate() {
        sqlx::query(&format!(
            "UPDATE org_dept SET sort_no = ?, updated_at = {now} WHERE id = ?",
            now = oa_infra::dialect::NOW
        ))
        .bind(idx as i64)
        .bind(sid)
        .execute(&mut *tx)
        .await?;
    }

    tx.commit().await?;
    Ok(())
}

// ───── Permission ─────

const PERM_COLS: &str = "id, parent_id, perm_code, perm_name, perm_type, path, api, icon,
     sort_no, visible, status, remark";

pub async fn list_permissions(pool: &DbPool) -> AppResult<Vec<crate::entity::PermissionRow>> {
    let sql = format!(
        "SELECT {PERM_COLS} FROM org_permission
         WHERE deleted_at IS NULL ORDER BY sort_no, id"
    );
    Ok(sqlx::query_as::<_, crate::entity::PermissionRow>(&sql)
        .fetch_all(pool)
        .await?)
}

pub async fn perms_of_role(pool: &DbPool, role_code: &str) -> AppResult<Vec<String>> {
    let rows: Vec<(String,)> =
        sqlx::query_as("SELECT perm_code FROM org_role_permission WHERE role_code = ?")
            .bind(role_code)
            .fetch_all(pool)
            .await?;
    Ok(rows.into_iter().map(|(c,)| c).collect())
}

pub async fn replace_role_perms(
    pool: &DbPool,
    role_code: &str,
    perm_codes: &[String],
) -> AppResult<()> {
    // 校验授予的 perm_code 必须真实存在于 org_permission，拒绝注入任意/不存在的权限码
    // （org_role_permission 无外键约束，否则可塞入与未来业务 crate ensure_perm 撞码的伪权限）。
    if !perm_codes.is_empty() {
        let valid: std::collections::HashSet<String> =
            sqlx::query_as::<_, (String,)>("SELECT perm_code FROM org_permission")
                .fetch_all(pool)
                .await?
                .into_iter()
                .map(|(c,)| c)
                .collect();
        if let Some(bad) = perm_codes.iter().find(|p| !valid.contains(*p)) {
            return Err(AppError::BadRequest(format!("非法权限码: {bad}")));
        }
    }

    let mut tx = pool.begin().await?;
    sqlx::query("DELETE FROM org_role_permission WHERE role_code = ?")
        .bind(role_code)
        .execute(&mut *tx)
        .await?;
    for p in perm_codes {
        sqlx::query("INSERT INTO org_role_permission(role_code, perm_code) VALUES (?, ?)")
            .bind(role_code)
            .bind(p)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;
    Ok(())
}

/// 取用户的所有权限点（去重）。= 角色权限 ∪ 岗位绑定权限（item4 人员异动权限自动刷新：
/// 权限实时按 user_position 计算，增删岗位即时反映，无需手动刷新）。
pub async fn perms_of_user(pool: &DbPool, user_id: i64) -> AppResult<Vec<String>> {
    let rows: Vec<(String,)> = sqlx::query_as(
        "SELECT DISTINCT perm_code FROM (
            SELECT rp.perm_code
            FROM sys_user_role ur
            JOIN org_role_permission rp ON rp.role_code = ur.role_code
            WHERE ur.user_id = ?
          UNION
            SELECT pp.perm_code
            FROM user_position up
            JOIN position_permission pp ON pp.position_id = up.position_id
            WHERE up.user_id = ?
         ) t",
    )
    .bind(user_id)
    .bind(user_id)
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(|(c,)| c).collect())
}

/// 取用户的有效数据范围（多角色取最大）
pub async fn data_scope_of_user(pool: &DbPool, user_id: i64) -> AppResult<i64> {
    let max_scope: Option<i64> = sqlx::query_scalar(
        "SELECT MAX(r.data_scope)
         FROM sys_user_role ur
         JOIN org_role r ON r.role_code = ur.role_code
         WHERE ur.user_id = ? AND r.deleted_at IS NULL",
    )
    .bind(user_id)
    .fetch_one(pool)
    .await?;
    Ok(max_scope.unwrap_or(1))
}

/// 取用户的数据范围基础属性：(is_admin, dept_id, company_id)。用户不存在时按最严格 (false, None, None)。
pub async fn user_scope_base(
    pool: &DbPool,
    user_id: i64,
) -> AppResult<(bool, Option<i64>, Option<i64>)> {
    let row: Option<(i64, Option<i64>, Option<i64>)> =
        sqlx::query_as("SELECT is_admin, dept_id, company_id FROM sys_user WHERE id = ?")
            .bind(user_id)
            .fetch_optional(pool)
            .await?;
    Ok(row
        .map(|(a, d, c)| (a == 1, d, c))
        .unwrap_or((false, None, None)))
}

/// 取用户的部门及其下级 dept_ids（包含自己）
pub async fn dept_ids_under(pool: &DbPool, root_dept_id: i64) -> AppResult<Vec<i64>> {
    let path: Option<String> = sqlx::query_scalar("SELECT path FROM org_dept WHERE id = ?")
        .bind(root_dept_id)
        .fetch_optional(pool)
        .await?;
    let path = match path {
        Some(p) if !p.is_empty() => p,
        _ => return Ok(vec![root_dept_id]),
    };
    let like = format!("{path}/%");
    let rows: Vec<(i64,)> = sqlx::query_as(
        "SELECT id FROM org_dept
         WHERE (id = ? OR path LIKE ?) AND deleted_at IS NULL",
    )
    .bind(root_dept_id)
    .bind(&like)
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(|(v,)| v).collect())
}

/// RBAC 写守卫：`super_admin` 角色直接放行；否则校验用户是否拥有该 `perm_code`，
/// 无权返回 `AppError::Forbidden`（HTTP 403 / code 3001）。
///
/// 供 oa-org / oa-system 及各业务 crate 的写端点（POST/PUT/DELETE）在 handler 开头调用：
/// `oa_org::ensure_perm(&pool, user_id, "asset.create").await?;`
pub async fn ensure_perm(pool: &DbPool, user_id: i64, perm_code: &str) -> AppResult<()> {
    // super_admin 拥有全部权限，直接放行（兜底，不依赖逐条 seed）
    let is_super: i64 = sqlx::query_scalar(
        "SELECT EXISTS(
            SELECT 1 FROM sys_user_role
            WHERE user_id = ? AND role_code = 'super_admin'
        )",
    )
    .bind(user_id)
    .fetch_one(pool)
    .await?;
    if is_super != 0 {
        return Ok(());
    }
    let has: i64 = sqlx::query_scalar(
        "SELECT EXISTS(
            SELECT 1 FROM sys_user_role ur
            JOIN org_role_permission rp ON rp.role_code = ur.role_code
            WHERE ur.user_id = ? AND rp.perm_code = ?
        )",
    )
    .bind(user_id)
    .bind(perm_code)
    .fetch_one(pool)
    .await?;
    if has != 0 {
        Ok(())
    } else {
        Err(AppError::Forbidden)
    }
}

/// 构造 IN 子句占位符串：n=3 → "?,?,?"；n=0 → ""（调用方需自行短路空集）。
pub fn build_in_placeholders(n: usize) -> String {
    std::iter::repeat_n("?", n).collect::<Vec<_>>().join(",")
}

/// 按 id 批量取用户姓名信息：(id, nickname, real_name)。
/// 空集直接返回空 Vec（不发 SQL，避免 `IN ()` 语法错）。
/// H-2：脱敏，不再返回 username（登录名），只返回展示用 nickname/real_name。
pub async fn users_names_by_ids(
    pool: &DbPool,
    ids: &[i64],
) -> AppResult<Vec<(i64, Option<String>, Option<String>)>> {
    if ids.is_empty() {
        return Ok(vec![]);
    }
    let sql = format!(
        "SELECT id, nickname, real_name FROM sys_user
         WHERE deleted_at IS NULL AND id IN ({})
         ORDER BY id",
        build_in_placeholders(ids.len())
    );
    let mut q = sqlx::query_as::<_, (i64, Option<String>, Option<String>)>(&sql);
    for id in ids {
        q = q.bind(id);
    }
    Ok(q.fetch_all(pool).await?)
}

// ───── 人员调动（P2-B / 需求3.2 item7）─────

/// `user_transfer_base` 的原始查询行：(dept_id, dept_name, nickname, real_name)。
type TransferBaseRow = (Option<i64>, Option<String>, Option<String>, Option<String>);

/// 取用户当前的 (dept_id, dept_name, 展示名)。用户不存在/已删返回 None。
/// 展示名取 nickname / real_name 择一非空（与 user_display_name 同口径）。
pub async fn user_transfer_base(
    pool: &DbPool,
    user_id: i64,
) -> AppResult<Option<(Option<i64>, Option<String>, Option<String>)>> {
    let row: Option<TransferBaseRow> =
        sqlx::query_as(
            "SELECT dept_id, dept_name, nickname, real_name
             FROM sys_user WHERE id = ? AND deleted_at IS NULL",
        )
        .bind(user_id)
        .fetch_optional(pool)
        .await?;
    Ok(row.map(|(dept_id, dept_name, nickname, real_name)| {
        let nn = nickname.filter(|s| !s.is_empty());
        let rn = real_name.filter(|s| !s.is_empty());
        (dept_id, dept_name, nn.or(rn))
    }))
}

/// 执行调动：UPDATE sys_user 的部门 → INSERT org_transfer_log 一条留痕。
/// 单事务保证「改部门」与「留痕」原子。不走审批、直接生效。
#[allow(clippy::too_many_arguments)]
pub async fn do_transfer(
    pool: &DbPool,
    user_id: i64,
    user_name: Option<&str>,
    from_dept_id: Option<i64>,
    from_dept_name: Option<&str>,
    to_dept_id: i64,
    to_dept_name: Option<&str>,
    operator_id: i64,
    operator_name: &str,
    reason: Option<&str>,
) -> AppResult<()> {
    let mut tx = pool.begin().await?;
    let n = sqlx::query(&format!(
        "UPDATE sys_user SET
            dept_id    = ?,
            dept_name  = ?,
            updated_at = {now},
            updated_by = ?
         WHERE id = ? AND deleted_at IS NULL",
        now = oa_infra::dialect::NOW
    ))
    .bind(to_dept_id)
    .bind(to_dept_name)
    .bind(operator_id)
    .bind(user_id)
    .execute(&mut *tx)
    .await?
    .rows_affected();
    if n == 0 {
        return Err(AppError::NotFound(format!("用户 {user_id} 不存在")));
    }
    sqlx::query(
        "INSERT INTO org_transfer_log
            (user_id, user_name, from_dept_id, from_dept_name,
             to_dept_id, to_dept_name, operator_id, operator_name, reason)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(user_id)
    .bind(user_name)
    .bind(from_dept_id)
    .bind(from_dept_name)
    .bind(to_dept_id)
    .bind(to_dept_name)
    .bind(operator_id)
    .bind(operator_name)
    .bind(reason)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(())
}

/// 查询调动留痕（按 created_at DESC，limit 200）。userId/deptId 可选过滤；
/// deptId 命中「调出」或「调入」任一侧。
pub async fn list_transfer_logs(
    pool: &DbPool,
    user_id: Option<i64>,
    dept_id: Option<i64>,
    limit: i64,
) -> AppResult<Vec<crate::entity::TransferLogRow>> {
    let cols = "id, user_id, user_name, from_dept_id, from_dept_name,
                to_dept_id, to_dept_name, operator_id, operator_name, reason, created_at";
    let mut sql = format!("SELECT {cols} FROM org_transfer_log WHERE 1=1");
    if user_id.is_some() {
        sql.push_str(" AND user_id = ?");
    }
    if dept_id.is_some() {
        sql.push_str(" AND (from_dept_id = ? OR to_dept_id = ?)");
    }
    sql.push_str(" ORDER BY created_at DESC, id DESC LIMIT ?");
    let mut q = sqlx::query_as::<_, crate::entity::TransferLogRow>(&sql);
    if let Some(uid) = user_id {
        q = q.bind(uid);
    }
    if let Some(did) = dept_id {
        q = q.bind(did).bind(did);
    }
    q = q.bind(limit);
    Ok(q.fetch_all(pool).await?)
}

#[cfg(test)]
mod tests {
    use super::build_in_placeholders;
    use super::reorder_siblings;

    #[test]
    fn placeholders_zero_is_empty() {
        assert_eq!(build_in_placeholders(0), "");
    }

    #[test]
    fn placeholders_one() {
        assert_eq!(build_in_placeholders(1), "?");
    }

    #[test]
    fn placeholders_three() {
        assert_eq!(build_in_placeholders(3), "?,?,?");
    }

    #[test]
    fn reorder_move_to_end_when_before_none() {
        // before_id=None → 追加到末尾
        assert_eq!(reorder_siblings(&[1, 2, 3], 2, None), vec![1, 3, 2]);
    }

    #[test]
    fn reorder_insert_before_target() {
        // 把 1 插到 3 之前
        assert_eq!(reorder_siblings(&[1, 2, 3], 1, Some(3)), vec![2, 1, 3]);
    }

    #[test]
    fn reorder_insert_to_front() {
        // 把 3 插到 1 之前 → 排头
        assert_eq!(reorder_siblings(&[1, 2, 3], 3, Some(1)), vec![3, 1, 2]);
    }

    #[test]
    fn reorder_before_id_not_found_goes_end() {
        // before_id 不在列表 → 末尾
        assert_eq!(reorder_siblings(&[1, 2, 3], 1, Some(99)), vec![2, 3, 1]);
    }

    #[test]
    fn reorder_before_id_is_self_goes_end() {
        // before_id 指向自己 → 自己被移除后找不到 → 末尾
        assert_eq!(reorder_siblings(&[1, 2, 3], 2, Some(2)), vec![1, 3, 2]);
    }

    #[test]
    fn reorder_moved_not_in_list_just_inserts() {
        // moved 不在原列表（理论上不会发生，防御性）→ 按 before 插入
        assert_eq!(reorder_siblings(&[1, 2], 9, Some(2)), vec![1, 9, 2]);
    }
}
