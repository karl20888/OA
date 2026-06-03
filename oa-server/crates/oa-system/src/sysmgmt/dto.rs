//! 请求 / 响应 DTO（字典 / 参数 / 日志）
use serde::Deserialize;
use validator::Validate;

// ───────────────────────── 字典类型 ─────────────────────────

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DictListQuery {
    pub keyword: Option<String>,
    pub status: Option<i64>,
}

#[derive(Debug, Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct DictCreateReq {
    #[validate(length(min = 1, max = 64))]
    pub dict_code: String,
    #[validate(length(min = 1, max = 64))]
    pub dict_name: String,
    pub status: Option<i64>,
    pub remark: Option<String>,
}

#[derive(Debug, Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct DictUpdateReq {
    #[validate(length(min = 1, max = 64))]
    pub dict_name: Option<String>,
    pub status: Option<i64>,
    pub remark: Option<String>,
}

// ───────────────────────── 字典明细项 ─────────────────────────

#[derive(Debug, Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct DictItemCreateReq {
    #[validate(length(min = 1, max = 64))]
    pub item_label: String,
    #[validate(length(min = 1, max = 64))]
    pub item_value: String,
    pub sort_no: Option<i64>,
    pub status: Option<i64>,
    pub remark: Option<String>,
}

#[derive(Debug, Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct DictItemUpdateReq {
    #[validate(length(min = 1, max = 64))]
    pub item_label: Option<String>,
    #[validate(length(min = 1, max = 64))]
    pub item_value: Option<String>,
    pub sort_no: Option<i64>,
    pub status: Option<i64>,
    pub remark: Option<String>,
}

// ───────────────────────── 系统参数 ─────────────────────────

#[derive(Debug, Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct ConfigCreateReq {
    #[validate(length(min = 1, max = 128))]
    pub config_key: String,
    #[validate(length(min = 1, max = 128))]
    pub config_name: String,
    pub config_value: Option<String>,
    pub remark: Option<String>,
}

#[derive(Debug, Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct ConfigUpdateReq {
    #[validate(length(min = 1, max = 128))]
    pub config_name: Option<String>,
    pub config_value: Option<String>,
    pub remark: Option<String>,
}

/// 批量改参数（item1：批量修改）
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BatchConfigItem {
    pub config_key: String,
    pub config_value: String,
}
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BatchConfigReq {
    pub items: Vec<BatchConfigItem>,
}

/// 节假日（item1）
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HolidayReq {
    pub holiday_date: String,
    pub name: String,
    pub kind: Option<String>,
}

// ───────────────────────── 操作日志查询 ─────────────────────────

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LogSearchReq {
    /// 操作人用户名（精确）
    pub operator: Option<String>,
    /// 模块（精确，如 users / dicts）
    pub module: Option<String>,
    /// 关键字（模糊匹配 url / action）
    pub keyword: Option<String>,
    /// 起始时间（op_at >= ，格式 YYYY-MM-DD 或完整时间戳）
    pub start_at: Option<String>,
    /// 结束时间（op_at <= ）
    pub end_at: Option<String>,
    pub page_no: Option<u32>,
    pub page_size: Option<u32>,
}
