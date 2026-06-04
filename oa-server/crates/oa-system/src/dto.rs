//! 请求 / 响应 DTO（用户管理）
use serde::{Deserialize, Serialize};
use validator::Validate;

use crate::entity::UserRow;

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UserListQuery {
    pub keyword: Option<String>,
    pub status: Option<i64>,
    pub dept_id: Option<i64>,
    pub page_no: Option<u32>,
    pub page_size: Option<u32>,
}

#[derive(Debug, Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct UserCreateReq {
    #[validate(length(min = 2, max = 64))]
    pub username: String,
    // 复杂度交 PasswordPolicy（sys.password.*）在 service 层校验；此处仅非空 + 超长上限。
    #[validate(length(min = 1, max = 128))]
    pub password: String,
    #[validate(length(min = 1, max = 64))]
    pub nickname: String,
    pub real_name: Option<String>,
    pub mobile: Option<String>,
    pub email: Option<String>,
    pub emp_no: Option<String>,
    pub dept_id: Option<i64>,
    pub dept_name: Option<String>,
    pub position_name: Option<String>,
    pub gender: Option<i64>,
    /// 账号有效期（YYYY-MM-DD，可空 / 空串 = 永久）。P1-B。
    pub expire_date: Option<String>,
    pub remark: Option<String>,
    #[serde(default)]
    pub role_codes: Vec<String>,
    /// 一人多岗（item10）：岗位 id 列表。首个作为主岗，其 pos_name 回填 position_name。
    #[serde(default)]
    pub position_ids: Vec<i64>,
}

#[derive(Debug, Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct UserUpdateReq {
    pub nickname: Option<String>,
    pub real_name: Option<String>,
    pub mobile: Option<String>,
    pub email: Option<String>,
    pub emp_no: Option<String>,
    pub dept_id: Option<i64>,
    pub dept_name: Option<String>,
    pub position_name: Option<String>,
    pub gender: Option<i64>,
    /// 账号有效期（YYYY-MM-DD，空串 = 永久）。P1-B。
    pub expire_date: Option<String>,
    pub remark: Option<String>,
    pub role_codes: Option<Vec<String>>,
    /// 一人多岗（item10）：岗位 id 列表。Some=替换该用户岗位（首个作主岗回填名）；None=不变。
    pub position_ids: Option<Vec<i64>>,
}

#[derive(Debug, Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct ResetPasswordReq {
    // 复杂度交 PasswordPolicy（sys.password.*）在 service 层校验；此处仅非空 + 超长上限。
    #[validate(length(min = 1, max = 128))]
    pub new_password: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UserDTO {
    pub id: String,
    pub username: String,
    pub nickname: String,
    pub real_name: Option<String>,
    pub gender: Option<i64>,
    pub avatar_url: Option<String>,
    pub mobile: Option<String>,
    pub email: Option<String>,
    pub emp_no: Option<String>,
    pub company_id: Option<String>,
    pub dept_id: Option<String>,
    pub dept_name: Option<String>,
    pub position_name: Option<String>,
    pub status: i64,
    pub is_admin: bool,
    pub expire_date: Option<String>,
    pub last_login_at: Option<String>,
    pub last_login_ip: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub roles: Vec<String>,
    /// 一人多岗（item10）：用户所属岗位 id 列表（字符串化，与其它 id 字段口径一致）。
    /// from_row 初始化为空，由 service 层填充（get/search）。
    #[serde(default)]
    pub position_ids: Vec<String>,
}

fn mask_mobile(m: &str) -> String {
    if m.len() < 11 {
        return m.to_string();
    }
    format!("{}****{}", &m[..3], &m[m.len() - 4..])
}

impl UserDTO {
    /// 转换为 DTO；带 mask 标记决定是否脱敏（默认脱敏）
    pub fn from_row(row: UserRow, roles: Vec<String>, mask: bool) -> Self {
        let mobile = row.mobile.map(|m| if mask { mask_mobile(&m) } else { m });
        Self {
            id: row.id.to_string(),
            username: row.username,
            nickname: row.nickname,
            real_name: row.real_name,
            gender: row.gender,
            avatar_url: row.avatar_url,
            mobile,
            email: row.email,
            emp_no: row.emp_no,
            company_id: row.company_id.map(|x| x.to_string()),
            dept_id: row.dept_id.map(|x| x.to_string()),
            dept_name: row.dept_name,
            position_name: row.position_name,
            status: row.status,
            is_admin: row.is_admin == 1,
            expire_date: row.expire_date,
            last_login_at: row.last_login_at,
            last_login_ip: row.last_login_ip,
            created_at: row.created_at,
            updated_at: row.updated_at,
            roles,
            position_ids: vec![],
        }
    }
}
