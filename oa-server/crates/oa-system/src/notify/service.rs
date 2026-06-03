//! 通知中心业务层
use oa_common::{AppError, AppResult, PageResult};
use oa_infra::DbPool;

use crate::notify::dto::{NotificationDTO, NotificationListQuery};
use crate::notify::repo;

#[derive(Clone)]
pub struct NotificationService {
    pool: DbPool,
}

impl NotificationService {
    pub fn new(pool: DbPool) -> Self {
        Self { pool }
    }

    /// 可复用通知发送助手：业务流程任意位置（持有 pool）即可产生真实站内通知。
    /// 事务内（持有 `&mut tx`）的写入请直接走 SQL，见 outbox_consumer。
    pub async fn create(
        &self,
        user_id: i64,
        type_: &str,
        title: &str,
        content: Option<&str>,
        link: Option<&str>,
    ) -> AppResult<i64> {
        repo::insert(&self.pool, user_id, type_, title, content, link).await
    }

    pub async fn list(
        &self,
        user_id: i64,
        q: NotificationListQuery,
    ) -> AppResult<PageResult<NotificationDTO>> {
        let unread_only = q.unread_only.unwrap_or(false);
        let type_ = q.type_.as_deref().filter(|s| !s.is_empty());
        let page_no = q.page_no.unwrap_or(1).max(1);
        let page_size = q.page_size.unwrap_or(20).clamp(1, 200);
        let offset = (page_no - 1) * page_size;

        let total = repo::count(&self.pool, user_id, unread_only, type_).await?;
        let rows = repo::list(&self.pool, user_id, unread_only, type_, offset, page_size).await?;
        let records = rows.into_iter().map(NotificationDTO::from).collect();
        Ok(PageResult::new(page_no, page_size, total as u64, records))
    }

    pub async fn unread_count(&self, user_id: i64) -> AppResult<i64> {
        repo::unread_count(&self.pool, user_id).await
    }

    /// 置顶 / 取消置顶（item2）。
    pub async fn set_pinned(&self, id: i64, user_id: i64, pinned: bool) -> AppResult<()> {
        let n = repo::set_pinned(&self.pool, id, user_id, pinned).await?;
        if n == 0 {
            return Err(AppError::NotFound(format!("通知 {id} 不存在")));
        }
        Ok(())
    }

    pub async fn mark_read(&self, id: i64, user_id: i64) -> AppResult<()> {
        let n = repo::mark_read(&self.pool, id, user_id).await?;
        if n == 0 {
            return Err(AppError::NotFound(format!("通知 {id} 不存在或已读")));
        }
        Ok(())
    }

    pub async fn mark_all_read(&self, user_id: i64) -> AppResult<u64> {
        repo::mark_all_read(&self.pool, user_id).await
    }
}
