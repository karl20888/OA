//! DB 行结构（与 sys_user / sys_user_role / sys_log_op 表对齐）
use serde::Serialize;
use sqlx::FromRow;

#[derive(Debug, Clone, FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UserRow {
    pub id: i64,
    pub username: String,
    #[serde(skip_serializing)]
    pub password_hash: String,
    pub nickname: String,
    pub real_name: Option<String>,
    pub gender: Option<i64>,
    pub avatar_url: Option<String>,
    pub mobile: Option<String>,
    pub email: Option<String>,
    pub emp_no: Option<String>,
    pub company_id: Option<i64>,
    pub dept_id: Option<i64>,
    pub dept_name: Option<String>,
    pub position_id: Option<i64>,
    pub position_name: Option<String>,
    pub status: i64,
    pub is_admin: i64,
    pub hire_date: Option<String>,
    pub resign_date: Option<String>,
    pub expire_date: Option<String>,
    pub last_login_at: Option<String>,
    pub last_login_ip: Option<String>,
    pub pwd_changed_at: Option<String>,
    pub pwd_failed_cnt: i64,
    pub remark: Option<String>,
    pub created_at: String,
    pub created_by: i64,
    pub updated_at: String,
    pub updated_by: i64,
    pub deleted_at: Option<String>,
}

#[derive(Debug, Clone, FromRow, Serialize)]
pub struct LogOpRow {
    pub id: i64,
    pub trace_id: Option<String>,
    pub user_id: Option<i64>,
    pub username: Option<String>,
    pub module: String,
    pub action: String,
    pub biz_type: Option<String>,
    pub biz_id: Option<String>,
    pub method: Option<String>,
    pub url: Option<String>,
    pub ip: Option<String>,
    pub ua: Option<String>,
    pub param: Option<String>,
    pub result: i64,
    pub status_code: Option<i64>,
    pub err_msg: Option<String>,
    pub cost_ms: Option<i64>,
    pub op_at: String,
}
