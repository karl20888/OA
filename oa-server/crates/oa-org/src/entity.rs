//! org_company / org_dept / org_position / org_role 行结构
use serde::Serialize;
use sqlx::FromRow;

#[derive(Debug, Clone, FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CompanyRow {
    pub id: i64,
    pub parent_id: Option<i64>,
    pub comp_code: String,
    pub comp_name: String,
    pub short_name: Option<String>,
    pub comp_type: i64,
    pub legal_person: Option<String>,
    pub address: Option<String>,
    pub contact: Option<String>,
    pub contact_tel: Option<String>,
    pub sort_no: i64,
    pub status: i64,
    pub remark: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeptRow {
    pub id: i64,
    pub company_id: i64,
    pub parent_id: Option<i64>,
    pub dept_code: String,
    pub dept_name: String,
    pub dept_level: i64,
    pub leader_id: Option<i64>,
    pub leader_name: Option<String>,
    pub path: Option<String>,
    pub sort_no: i64,
    pub status: i64,
    pub remark: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PositionRow {
    pub id: i64,
    pub pos_code: String,
    pub pos_name: String,
    pub category: Option<String>,
    pub duty: Option<String>,
    pub level_no: Option<i64>,
    pub parent_id: Option<i64>,
    pub sort_no: i64,
    pub status: i64,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RoleRow {
    pub id: i64,
    pub role_code: String,
    pub role_name: String,
    pub data_scope: i64,
    pub is_builtin: i64,
    pub status: i64,
    pub sort_no: i64,
    pub remark: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

/// 人员调动留痕行（P2-B / 需求3.2 item7）。id 类列原生 i64，DTO 化时再字符串化。
#[derive(Debug, Clone, FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TransferLogRow {
    pub id: i64,
    pub user_id: i64,
    pub user_name: Option<String>,
    pub from_dept_id: Option<i64>,
    pub from_dept_name: Option<String>,
    pub to_dept_id: Option<i64>,
    pub to_dept_name: Option<String>,
    pub operator_id: Option<i64>,
    pub operator_name: Option<String>,
    pub reason: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PermissionRow {
    pub id: i64,
    pub parent_id: Option<i64>,
    pub perm_code: String,
    pub perm_name: String,
    pub perm_type: i64, // 1菜单 2按钮 3接口 4数据
    pub path: Option<String>,
    pub api: Option<String>,
    pub icon: Option<String>,
    pub sort_no: i64,
    pub visible: i64,
    pub status: i64,
    pub remark: Option<String>,
}
