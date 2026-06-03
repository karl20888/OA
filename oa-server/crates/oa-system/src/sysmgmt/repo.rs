//! sys_dict / sys_dict_item / sys_config / sys_log_op 仓储层（裸 sqlx）
//!
//! 运行期 SQL 用 `oa_infra::dialect::NOW` + `insert_returning_id!` 宏，
//! 保证 SQLite / MySQL 双库可跑。
use oa_common::{AppError, AppResult};
use oa_infra::DbPool;

use crate::entity::LogOpRow;
use crate::sysmgmt::entity::{ConfigRow, DictItemRow, DictRow, HolidayRow};

// ════════════════════════ sys_dict ════════════════════════

const DICT_COLS: &str =
    "id, dict_code, dict_name, status, remark, created_at, updated_at, deleted_at";

pub async fn list_dicts(
    pool: &DbPool,
    keyword: Option<&str>,
    status: Option<i64>,
) -> AppResult<Vec<DictRow>> {
    let mut sql = format!("SELECT {DICT_COLS} FROM sys_dict WHERE deleted_at IS NULL");
    let mut binds: Vec<String> = vec![];
    if let Some(k) = keyword.filter(|s| !s.is_empty()) {
        sql.push_str(" AND (dict_code LIKE ? OR dict_name LIKE ?)");
        let like = format!("%{k}%");
        binds.push(like.clone());
        binds.push(like);
    }
    if let Some(s) = status {
        sql.push_str(&format!(" AND status = {s}"));
    }
    sql.push_str(" ORDER BY id ASC");
    let mut q = sqlx::query_as::<_, DictRow>(&sql);
    for b in &binds {
        q = q.bind(b);
    }
    Ok(q.fetch_all(pool).await?)
}

pub async fn find_dict_by_id(pool: &DbPool, id: i64) -> AppResult<Option<DictRow>> {
    let sql = format!("SELECT {DICT_COLS} FROM sys_dict WHERE id = ? AND deleted_at IS NULL");
    Ok(sqlx::query_as::<_, DictRow>(&sql)
        .bind(id)
        .fetch_optional(pool)
        .await?)
}

pub async fn find_dict_by_code(pool: &DbPool, code: &str) -> AppResult<Option<DictRow>> {
    let sql =
        format!("SELECT {DICT_COLS} FROM sys_dict WHERE dict_code = ? AND deleted_at IS NULL");
    Ok(sqlx::query_as::<_, DictRow>(&sql)
        .bind(code)
        .fetch_optional(pool)
        .await?)
}

pub async fn insert_dict(
    pool: &DbPool,
    dict_code: &str,
    dict_name: &str,
    status: i64,
    remark: Option<&str>,
) -> AppResult<i64> {
    let id = oa_infra::insert_returning_id!(
        pool,
        "INSERT INTO sys_dict (dict_code, dict_name, status, remark) VALUES (?, ?, ?, ?)",
        dict_code,
        dict_name,
        status,
        remark,
    )?;
    Ok(id)
}

pub async fn update_dict(
    pool: &DbPool,
    id: i64,
    dict_name: Option<&str>,
    status: Option<i64>,
    remark: Option<&str>,
) -> AppResult<()> {
    let n = sqlx::query(&format!(
        "UPDATE sys_dict SET
            dict_name = COALESCE(?, dict_name),
            status    = COALESCE(?, status),
            remark    = COALESCE(?, remark),
            updated_at = {now}
         WHERE id = ? AND deleted_at IS NULL",
        now = oa_infra::dialect::NOW
    ))
    .bind(dict_name)
    .bind(status)
    .bind(remark)
    .bind(id)
    .execute(pool)
    .await?
    .rows_affected();
    if n == 0 {
        return Err(AppError::NotFound(format!("字典 {id} 不存在")));
    }
    Ok(())
}

pub async fn soft_delete_dict(pool: &DbPool, id: i64) -> AppResult<()> {
    let n = sqlx::query(&format!(
        "UPDATE sys_dict SET deleted_at = {now} WHERE id = ? AND deleted_at IS NULL",
        now = oa_infra::dialect::NOW
    ))
    .bind(id)
    .execute(pool)
    .await?
    .rows_affected();
    if n == 0 {
        return Err(AppError::NotFound(format!("字典 {id} 不存在")));
    }
    Ok(())
}

// ════════════════════════ sys_dict_item ════════════════════════

const ITEM_COLS: &str =
    "id, dict_code, item_label, item_value, sort_no, status, remark, created_at, updated_at";

pub async fn list_dict_items(pool: &DbPool, dict_code: &str) -> AppResult<Vec<DictItemRow>> {
    let sql = format!(
        "SELECT {ITEM_COLS} FROM sys_dict_item WHERE dict_code = ? ORDER BY sort_no ASC, id ASC"
    );
    Ok(sqlx::query_as::<_, DictItemRow>(&sql)
        .bind(dict_code)
        .fetch_all(pool)
        .await?)
}

pub async fn find_dict_item_by_id(pool: &DbPool, id: i64) -> AppResult<Option<DictItemRow>> {
    let sql = format!("SELECT {ITEM_COLS} FROM sys_dict_item WHERE id = ?");
    Ok(sqlx::query_as::<_, DictItemRow>(&sql)
        .bind(id)
        .fetch_optional(pool)
        .await?)
}

pub async fn insert_dict_item(
    pool: &DbPool,
    dict_code: &str,
    item_label: &str,
    item_value: &str,
    sort_no: i64,
    status: i64,
    remark: Option<&str>,
) -> AppResult<i64> {
    let id = oa_infra::insert_returning_id!(
        pool,
        "INSERT INTO sys_dict_item (dict_code, item_label, item_value, sort_no, status, remark)
         VALUES (?, ?, ?, ?, ?, ?)",
        dict_code,
        item_label,
        item_value,
        sort_no,
        status,
        remark,
    )?;
    Ok(id)
}

pub async fn update_dict_item(
    pool: &DbPool,
    id: i64,
    item_label: Option<&str>,
    item_value: Option<&str>,
    sort_no: Option<i64>,
    status: Option<i64>,
    remark: Option<&str>,
) -> AppResult<()> {
    let n = sqlx::query(&format!(
        "UPDATE sys_dict_item SET
            item_label = COALESCE(?, item_label),
            item_value = COALESCE(?, item_value),
            sort_no    = COALESCE(?, sort_no),
            status     = COALESCE(?, status),
            remark     = COALESCE(?, remark),
            updated_at = {now}
         WHERE id = ?",
        now = oa_infra::dialect::NOW
    ))
    .bind(item_label)
    .bind(item_value)
    .bind(sort_no)
    .bind(status)
    .bind(remark)
    .bind(id)
    .execute(pool)
    .await?
    .rows_affected();
    if n == 0 {
        return Err(AppError::NotFound(format!("字典项 {id} 不存在")));
    }
    Ok(())
}

pub async fn delete_dict_item(pool: &DbPool, id: i64) -> AppResult<()> {
    let n = sqlx::query("DELETE FROM sys_dict_item WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await?
        .rows_affected();
    if n == 0 {
        return Err(AppError::NotFound(format!("字典项 {id} 不存在")));
    }
    Ok(())
}

// ════════════════════════ sys_config ════════════════════════

const CONFIG_COLS: &str =
    "id, config_key, config_value, config_name, remark, created_at, updated_at, deleted_at";

pub async fn list_configs(pool: &DbPool, keyword: Option<&str>) -> AppResult<Vec<ConfigRow>> {
    let mut sql = format!("SELECT {CONFIG_COLS} FROM sys_config WHERE deleted_at IS NULL");
    let mut binds: Vec<String> = vec![];
    if let Some(k) = keyword.filter(|s| !s.is_empty()) {
        sql.push_str(" AND (config_key LIKE ? OR config_name LIKE ?)");
        let like = format!("%{k}%");
        binds.push(like.clone());
        binds.push(like);
    }
    sql.push_str(" ORDER BY id ASC");
    let mut q = sqlx::query_as::<_, ConfigRow>(&sql);
    for b in &binds {
        q = q.bind(b);
    }
    Ok(q.fetch_all(pool).await?)
}

pub async fn find_config_by_id(pool: &DbPool, id: i64) -> AppResult<Option<ConfigRow>> {
    let sql = format!("SELECT {CONFIG_COLS} FROM sys_config WHERE id = ? AND deleted_at IS NULL");
    Ok(sqlx::query_as::<_, ConfigRow>(&sql)
        .bind(id)
        .fetch_optional(pool)
        .await?)
}

pub async fn find_config_by_key(pool: &DbPool, key: &str) -> AppResult<Option<ConfigRow>> {
    let sql =
        format!("SELECT {CONFIG_COLS} FROM sys_config WHERE config_key = ? AND deleted_at IS NULL");
    Ok(sqlx::query_as::<_, ConfigRow>(&sql)
        .bind(key)
        .fetch_optional(pool)
        .await?)
}

pub async fn insert_config(
    pool: &DbPool,
    config_key: &str,
    config_name: &str,
    config_value: Option<&str>,
    remark: Option<&str>,
) -> AppResult<i64> {
    let id = oa_infra::insert_returning_id!(
        pool,
        "INSERT INTO sys_config (config_key, config_name, config_value, remark)
         VALUES (?, ?, ?, ?)",
        config_key,
        config_name,
        config_value,
        remark,
    )?;
    Ok(id)
}

pub async fn update_config(
    pool: &DbPool,
    id: i64,
    config_name: Option<&str>,
    config_value: Option<&str>,
    remark: Option<&str>,
) -> AppResult<()> {
    let n = sqlx::query(&format!(
        "UPDATE sys_config SET
            config_name  = COALESCE(?, config_name),
            config_value = COALESCE(?, config_value),
            remark       = COALESCE(?, remark),
            updated_at   = {now}
         WHERE id = ? AND deleted_at IS NULL",
        now = oa_infra::dialect::NOW
    ))
    .bind(config_name)
    .bind(config_value)
    .bind(remark)
    .bind(id)
    .execute(pool)
    .await?
    .rows_affected();
    if n == 0 {
        return Err(AppError::NotFound(format!("参数 {id} 不存在")));
    }
    Ok(())
}

pub async fn soft_delete_config(pool: &DbPool, id: i64) -> AppResult<()> {
    let n = sqlx::query(&format!(
        "UPDATE sys_config SET deleted_at = {now} WHERE id = ? AND deleted_at IS NULL",
        now = oa_infra::dialect::NOW
    ))
    .bind(id)
    .execute(pool)
    .await?
    .rows_affected();
    if n == 0 {
        return Err(AppError::NotFound(format!("参数 {id} 不存在")));
    }
    Ok(())
}

// ════════════════════════ sys_log_op 查询 ════════════════════════

/// 操作日志查询条件（service 层组装，仅内联白名单标量；字符串走 bind）。
#[derive(Debug, Default, Clone)]
pub struct LogFilter {
    pub operator: Option<String>,
    pub module: Option<String>,
    pub keyword: Option<String>,
    pub start_at: Option<String>,
    pub end_at: Option<String>,
}

fn log_where(f: &LogFilter, binds: &mut Vec<String>) -> String {
    let mut w = String::from(" WHERE 1=1");
    if let Some(o) = f.operator.as_ref().filter(|s| !s.is_empty()) {
        w.push_str(" AND username = ?");
        binds.push(o.clone());
    }
    if let Some(m) = f.module.as_ref().filter(|s| !s.is_empty()) {
        w.push_str(" AND module = ?");
        binds.push(m.clone());
    }
    if let Some(k) = f.keyword.as_ref().filter(|s| !s.is_empty()) {
        w.push_str(" AND (url LIKE ? OR action LIKE ?)");
        let like = format!("%{k}%");
        binds.push(like.clone());
        binds.push(like);
    }
    if let Some(s) = f.start_at.as_ref().filter(|s| !s.is_empty()) {
        w.push_str(" AND op_at >= ?");
        binds.push(s.clone());
    }
    if let Some(e) = f.end_at.as_ref().filter(|s| !s.is_empty()) {
        w.push_str(" AND op_at <= ?");
        binds.push(e.clone());
    }
    w
}

pub async fn count_logs(pool: &DbPool, f: &LogFilter) -> AppResult<i64> {
    let mut binds: Vec<String> = vec![];
    let sql = format!(
        "SELECT COUNT(*) FROM sys_log_op{}",
        log_where(f, &mut binds)
    );
    let mut q = sqlx::query_scalar::<_, i64>(&sql);
    for b in &binds {
        q = q.bind(b);
    }
    Ok(q.fetch_one(pool).await?)
}

pub async fn search_logs(
    pool: &DbPool,
    f: &LogFilter,
    offset: u32,
    limit: u32,
) -> AppResult<Vec<LogOpRow>> {
    let mut binds: Vec<String> = vec![];
    let sql = format!(
        "SELECT * FROM sys_log_op{} ORDER BY op_at DESC, id DESC LIMIT {limit} OFFSET {offset}",
        log_where(f, &mut binds)
    );
    let mut q = sqlx::query_as::<_, LogOpRow>(&sql);
    for b in &binds {
        q = q.bind(b);
    }
    Ok(q.fetch_all(pool).await?)
}

// ════════════════════════ 品牌 / 节假日（item1）════════════════════════

/// 读品牌/办公参数（公开）：返回 sys.* 键值对（logo/系统名/版权/登录背景/办公时间/时区/语言包）。
pub async fn brand_config(pool: &DbPool) -> AppResult<Vec<(String, Option<String>)>> {
    Ok(sqlx::query_as::<_, (String, Option<String>)>(
        "SELECT config_key, config_value FROM sys_config
         WHERE deleted_at IS NULL AND config_key LIKE 'sys.%'",
    )
    .fetch_all(pool)
    .await?)
}

/// 批量按 key 更新参数值（一键/批量修改）。返回成功更新条数。
pub async fn batch_update_config(pool: &DbPool, items: &[(String, String)]) -> AppResult<u64> {
    let mut tx = pool.begin().await?;
    let mut n = 0u64;
    for (k, v) in items {
        n += sqlx::query(&format!(
            "UPDATE sys_config SET config_value = ?, updated_at = {now}
             WHERE config_key = ? AND deleted_at IS NULL",
            now = oa_infra::dialect::NOW
        ))
        .bind(v)
        .bind(k)
        .execute(&mut *tx)
        .await?
        .rows_affected();
    }
    tx.commit().await?;
    Ok(n)
}

pub async fn list_holidays(pool: &DbPool) -> AppResult<Vec<HolidayRow>> {
    Ok(sqlx::query_as::<_, HolidayRow>(
        "SELECT id, holiday_date, name, kind, created_at FROM sys_holiday ORDER BY holiday_date",
    )
    .fetch_all(pool)
    .await?)
}

pub async fn insert_holiday(pool: &DbPool, date: &str, name: &str, kind: &str) -> AppResult<i64> {
    let id = oa_infra::insert_returning_id!(
        pool,
        "INSERT INTO sys_holiday(holiday_date, name, kind) VALUES (?, ?, ?)",
        date,
        name,
        kind,
    )?;
    Ok(id)
}

pub async fn delete_holiday(pool: &DbPool, id: i64) -> AppResult<()> {
    let n = sqlx::query("DELETE FROM sys_holiday WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await?
        .rows_affected();
    if n == 0 {
        return Err(AppError::NotFound(format!("节假日 {id} 不存在")));
    }
    Ok(())
}
