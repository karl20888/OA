//! DB 行结构（与 sys_dict / sys_dict_item / sys_config 表对齐）
use serde::Serialize;
use sqlx::FromRow;

#[derive(Debug, Clone, FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DictRow {
    pub id: i64,
    pub dict_code: String,
    pub dict_name: String,
    pub status: i64,
    pub remark: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    #[serde(skip_serializing)]
    pub deleted_at: Option<String>,
}

#[derive(Debug, Clone, FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DictItemRow {
    pub id: i64,
    pub dict_code: String,
    pub item_label: String,
    pub item_value: String,
    pub sort_no: i64,
    pub status: i64,
    pub remark: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConfigRow {
    pub id: i64,
    pub config_key: String,
    pub config_value: Option<String>,
    pub config_name: String,
    pub remark: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    #[serde(skip_serializing)]
    pub deleted_at: Option<String>,
}

/// 节假日（办公日历，item1）
#[derive(Debug, Clone, FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HolidayRow {
    pub id: i64,
    pub holiday_date: String,
    pub name: String,
    pub kind: String,
    pub created_at: String,
}
