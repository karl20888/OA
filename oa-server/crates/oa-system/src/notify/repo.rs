//! sys_notification 仓储层（裸 sqlx）
//!
//! 运行期 SQL 用 `oa_infra::dialect::NOW` + `insert_returning_id!` 宏，保证双库可跑。
//! 所有读写都带 `user_id` 限定，防越权读 / 改他人通知。
use oa_common::AppResult;
use oa_infra::DbPool;

use crate::notify::entity::NotificationRow;

const COLS: &str =
    "id, user_id, type, title, content, link, is_read, is_pinned, read_at, created_at";

pub async fn list(
    pool: &DbPool,
    user_id: i64,
    unread_only: bool,
    type_: Option<&str>,
    offset: u32,
    limit: u32,
) -> AppResult<Vec<NotificationRow>> {
    let mut sql = format!("SELECT {COLS} FROM sys_notification WHERE user_id = ?");
    if unread_only {
        sql.push_str(" AND is_read = 0");
    }
    if type_.is_some() {
        sql.push_str(" AND type = ?");
    }
    // 置顶优先 + 未读优先 + 时间倒序；limit/offset 为白名单标量，内联安全；type 走 bind
    sql.push_str(&format!(
        " ORDER BY is_pinned DESC, is_read ASC, id DESC LIMIT {limit} OFFSET {offset}"
    ));
    let mut q = sqlx::query_as::<_, NotificationRow>(&sql).bind(user_id);
    if let Some(t) = type_ {
        q = q.bind(t);
    }
    Ok(q.fetch_all(pool).await?)
}

pub async fn count(
    pool: &DbPool,
    user_id: i64,
    unread_only: bool,
    type_: Option<&str>,
) -> AppResult<i64> {
    let mut sql = String::from("SELECT COUNT(*) FROM sys_notification WHERE user_id = ?");
    if type_.is_some() {
        sql.push_str(" AND type = ?");
    }
    if unread_only {
        sql.push_str(" AND is_read = 0");
    }
    let mut q = sqlx::query_scalar::<_, i64>(&sql).bind(user_id);
    if let Some(t) = type_ {
        q = q.bind(t);
    }
    Ok(q.fetch_one(pool).await?)
}

/// 置顶 / 取消置顶（带 user_id 限定防越权）。返回影响行数。
pub async fn set_pinned(pool: &DbPool, id: i64, user_id: i64, pinned: bool) -> AppResult<u64> {
    let n = sqlx::query("UPDATE sys_notification SET is_pinned = ? WHERE id = ? AND user_id = ?")
        .bind(if pinned { 1_i64 } else { 0 })
        .bind(id)
        .bind(user_id)
        .execute(pool)
        .await?
        .rows_affected();
    Ok(n)
}

pub async fn unread_count(pool: &DbPool, user_id: i64) -> AppResult<i64> {
    Ok(sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM sys_notification WHERE user_id = ? AND is_read = 0",
    )
    .bind(user_id)
    .fetch_one(pool)
    .await?)
}

/// 标记单条已读（带 user_id 限定防越权）；返回影响行数（0 表示不存在或已读）。
pub async fn mark_read(pool: &DbPool, id: i64, user_id: i64) -> AppResult<u64> {
    let n = sqlx::query(&format!(
        "UPDATE sys_notification SET is_read = 1, read_at = {now}
         WHERE id = ? AND user_id = ? AND is_read = 0",
        now = oa_infra::dialect::NOW
    ))
    .bind(id)
    .bind(user_id)
    .execute(pool)
    .await?
    .rows_affected();
    Ok(n)
}

/// 标记当前用户全部未读为已读，返回影响行数。
pub async fn mark_all_read(pool: &DbPool, user_id: i64) -> AppResult<u64> {
    let n = sqlx::query(&format!(
        "UPDATE sys_notification SET is_read = 1, read_at = {now}
         WHERE user_id = ? AND is_read = 0",
        now = oa_infra::dialect::NOW
    ))
    .bind(user_id)
    .execute(pool)
    .await?
    .rows_affected();
    Ok(n)
}

/// 插入一条通知，返回新 id。可复用的底层写入。
pub async fn insert(
    pool: &DbPool,
    user_id: i64,
    type_: &str,
    title: &str,
    content: Option<&str>,
    link: Option<&str>,
) -> AppResult<i64> {
    let id = oa_infra::insert_returning_id!(
        pool,
        "INSERT INTO sys_notification (user_id, type, title, content, link) VALUES (?, ?, ?, ?, ?)",
        user_id,
        type_,
        title,
        content,
        link,
    )?;
    Ok(id)
}
