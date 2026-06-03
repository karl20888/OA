//! DB 行结构（与 sys_notification 表对齐）
use sqlx::FromRow;

#[derive(Debug, Clone, FromRow)]
pub struct NotificationRow {
    pub id: i64,
    pub user_id: i64,
    #[sqlx(rename = "type")]
    pub type_: String,
    pub title: String,
    pub content: Option<String>,
    pub link: Option<String>,
    pub is_read: i64,
    pub is_pinned: i64,
    pub read_at: Option<String>,
    pub created_at: String,
}
