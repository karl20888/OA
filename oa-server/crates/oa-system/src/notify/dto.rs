//! 通知 DTO / 查询参数
use serde::{Deserialize, Serialize};

use crate::notify::entity::NotificationRow;

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NotificationListQuery {
    /// 仅看未读（true）；缺省 / false 看全部
    pub unread_only: Option<bool>,
    /// 按类型筛选（flow/announce/system/todo），缺省=全部
    #[serde(rename = "type")]
    pub type_: Option<String>,
    pub page_no: Option<u32>,
    pub page_size: Option<u32>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NotificationDTO {
    pub id: String,
    #[serde(rename = "type")]
    pub type_: String,
    pub title: String,
    pub content: Option<String>,
    pub link: Option<String>,
    pub is_read: bool,
    pub is_pinned: bool,
    pub read_at: Option<String>,
    pub created_at: String,
}

impl From<NotificationRow> for NotificationDTO {
    fn from(r: NotificationRow) -> Self {
        Self {
            id: r.id.to_string(),
            type_: r.type_,
            title: r.title,
            content: r.content,
            link: r.link,
            is_read: r.is_read != 0,
            is_pinned: r.is_pinned != 0,
            read_at: r.read_at,
            created_at: r.created_at,
        }
    }
}
