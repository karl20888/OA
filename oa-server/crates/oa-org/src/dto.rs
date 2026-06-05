//! 组织模块请求 / 响应 DTO
use serde::{Deserialize, Serialize};
use validator::Validate;

use crate::entity::{CompanyRow, DeptRow, PositionRow};

// ───── Company ─────

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CompanyDTO {
    pub id: String,
    pub parent_id: Option<String>,
    pub comp_code: String,
    pub comp_name: String,
    pub short_name: Option<String>,
    pub comp_type: i64,
    pub legal_person: Option<String>,
    pub address: Option<String>,
    pub contact: Option<String>,
    pub contact_tel: Option<String>,
    pub status: i64,
    pub remark: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

impl From<CompanyRow> for CompanyDTO {
    fn from(r: CompanyRow) -> Self {
        Self {
            id: r.id.to_string(),
            parent_id: r.parent_id.map(|x| x.to_string()),
            comp_code: r.comp_code,
            comp_name: r.comp_name,
            short_name: r.short_name,
            comp_type: r.comp_type,
            legal_person: r.legal_person,
            address: r.address,
            contact: r.contact,
            contact_tel: r.contact_tel,
            status: r.status,
            remark: r.remark,
            created_at: r.created_at,
            updated_at: r.updated_at,
        }
    }
}

#[derive(Debug, Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct CompanyCreateReq {
    pub parent_id: Option<i64>,
    // comp_code 由后端自动生成（codegen::gen_company_code），前端不再传。
    #[validate(length(min = 1, max = 128))]
    pub comp_name: String,
    pub short_name: Option<String>,
    #[serde(default)]
    pub comp_type: i64,
    pub legal_person: Option<String>,
    pub address: Option<String>,
    pub contact: Option<String>,
    pub contact_tel: Option<String>,
    pub remark: Option<String>,
}

#[derive(Debug, Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct CompanyUpdateReq {
    pub comp_name: Option<String>,
    pub short_name: Option<String>,
    pub legal_person: Option<String>,
    pub address: Option<String>,
    pub contact: Option<String>,
    pub contact_tel: Option<String>,
    pub remark: Option<String>,
    /// 状态启停（item6）：1 启用 / 0 停用。None=不变。
    pub status: Option<i64>,
}

// ───── Dept ─────

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeptDTO {
    pub id: String,
    pub company_id: String,
    pub parent_id: Option<String>,
    pub dept_code: String,
    pub dept_name: String,
    pub dept_level: i64,
    pub leader_id: Option<String>,
    pub leader_name: Option<String>,
    pub path: Option<String>,
    pub status: i64,
    pub created_at: String,
    pub updated_at: String,
    /// 子部门（构建树时填充）
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub children: Vec<DeptDTO>,
}

impl From<DeptRow> for DeptDTO {
    fn from(r: DeptRow) -> Self {
        Self {
            id: r.id.to_string(),
            company_id: r.company_id.to_string(),
            parent_id: r.parent_id.map(|x| x.to_string()),
            dept_code: r.dept_code,
            dept_name: r.dept_name,
            dept_level: r.dept_level,
            leader_id: r.leader_id.map(|x| x.to_string()),
            leader_name: r.leader_name,
            path: r.path,
            status: r.status,
            created_at: r.created_at,
            updated_at: r.updated_at,
            children: vec![],
        }
    }
}

#[derive(Debug, Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct DeptCreateReq {
    pub company_id: i64,
    pub parent_id: Option<i64>,
    // dept_code 由后端自动生成（codegen::gen_dept_code），前端不再传。
    #[validate(length(min = 1, max = 128))]
    pub dept_name: String,
    #[serde(default = "default_level")]
    pub dept_level: i64,
    pub leader_id: Option<i64>,
    pub leader_name: Option<String>,
    pub remark: Option<String>,
}
fn default_level() -> i64 {
    1
}

#[derive(Debug, Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct DeptUpdateReq {
    pub dept_name: Option<String>,
    pub leader_id: Option<i64>,
    pub leader_name: Option<String>,
    pub remark: Option<String>,
    /// 状态启停（item6）：1 启用 / 0 停用。None=不变。
    pub status: Option<i64>,
}

// ───── Position ─────

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PositionDTO {
    pub id: String,
    pub pos_code: String,
    pub pos_name: String,
    pub category: Option<String>,
    pub duty: Option<String>,
    pub level_no: Option<i64>,
    pub parent_id: Option<String>,
    pub status: i64,
    /// 子岗位（构建岗位树时填充；扁平列表时为空，序列化省略）。item11。
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub children: Vec<PositionDTO>,
}

impl From<PositionRow> for PositionDTO {
    fn from(r: PositionRow) -> Self {
        Self {
            id: r.id.to_string(),
            pos_code: r.pos_code,
            pos_name: r.pos_name,
            category: r.category,
            duty: r.duty,
            level_no: r.level_no,
            parent_id: r.parent_id.map(|x| x.to_string()),
            status: r.status,
            children: vec![],
        }
    }
}

#[derive(Debug, Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct PositionCreateReq {
    // pos_code 由后端自动生成（codegen::gen_position_code），前端不再传。
    #[validate(length(min = 1, max = 128))]
    pub pos_name: String,
    pub category: Option<String>,
    pub duty: Option<String>,
    pub level_no: Option<i64>,
    pub parent_id: Option<i64>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PositionUpdateReq {
    pub pos_name: Option<String>,
    pub category: Option<String>,
    pub duty: Option<String>,
    pub level_no: Option<i64>,
    pub parent_id: Option<i64>,
}

/// 岗位绑定权限码（替换式）
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PositionPermReq {
    pub perm_codes: Vec<String>,
}

/// 岗位指派用户（单个增/删）
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PositionUserReq {
    pub user_id: i64,
}

// ───── Role ─────

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RoleDTO {
    pub id: String,
    pub role_code: String,
    pub role_name: String,
    pub data_scope: i64,
    pub is_builtin: bool,
    pub status: i64,
    pub remark: Option<String>,
    pub user_count: i64,
}

/// 角色绑定的用户（用于"绑定用户"明细查看）
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RoleUserDTO {
    pub id: String,
    pub username: String,
    pub nickname: String,
    pub real_name: Option<String>,
    pub dept_name: Option<String>,
    pub status: i64,
}

#[derive(Debug, Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct RoleCreateReq {
    // role_code 由后端自动生成（codegen::gen_role_code），前端不再传；既有角色 code 永不变。
    #[validate(length(min = 1, max = 128))]
    pub role_name: String,
    #[serde(default = "default_scope")]
    pub data_scope: i64,
    pub remark: Option<String>,
}
fn default_scope() -> i64 {
    1
}

#[derive(Debug, Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct RoleUpdateReq {
    pub role_name: Option<String>,
    pub data_scope: Option<i64>,
    pub remark: Option<String>,
}

// ───── Permission ─────

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PermissionDTO {
    pub id: String,
    pub parent_id: Option<String>,
    pub perm_code: String,
    pub perm_name: String,
    pub perm_type: i64, // 1菜单 2按钮 3接口 4数据
    pub path: Option<String>,
    pub api: Option<String>,
    pub icon: Option<String>,
    pub sort_no: i64,
    pub visible: bool,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub children: Vec<PermissionDTO>,
}

impl From<crate::entity::PermissionRow> for PermissionDTO {
    fn from(r: crate::entity::PermissionRow) -> Self {
        Self {
            id: r.id.to_string(),
            parent_id: r.parent_id.map(|x| x.to_string()),
            perm_code: r.perm_code,
            perm_name: r.perm_name,
            perm_type: r.perm_type,
            path: r.path,
            api: r.api,
            icon: r.icon,
            sort_no: r.sort_no,
            visible: r.visible == 1,
            children: vec![],
        }
    }
}

// ───── Dept move ─────

#[derive(Debug, Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct DeptMoveReq {
    /// 新父部门 id；null 表示移到顶级
    pub new_parent_id: Option<i64>,
    /// 同级插入锚点：插到该兄弟之前；null = 追加到该层末尾。缺省时与旧版兼容。
    #[serde(default)]
    pub before_id: Option<i64>,
}

// ───── Role grant ─────

#[derive(Debug, Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct RoleGrantReq {
    pub perm_codes: Vec<String>,
}

// ───── Position move（item11 岗位树拖拽）─────

#[derive(Debug, Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct PositionMoveReq {
    /// 新父岗位 id；null 表示移到顶级。
    pub new_parent_id: Option<i64>,
    /// 同级插入锚点：插到该兄弟之前；null = 追加到该层末尾。缺省与旧版兼容。
    #[serde(default)]
    pub before_id: Option<i64>,
}

// ───── Role 权限包复制 / 批量授权（item12）─────

/// 把 from 角色的权限点整包复制到一批 to 角色（替换式）。
#[derive(Debug, Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct RolePermCopyReq {
    pub from_role_id: i64,
    pub to_role_ids: Vec<i64>,
}

/// 给一批角色统一授予同一组权限码（替换式）。
#[derive(Debug, Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct BatchGrantReq {
    pub role_ids: Vec<i64>,
    pub perm_codes: Vec<String>,
}

// ───── User names（C2 批量姓名）─────

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UserNameDTO {
    pub id: i64,
    pub nickname: Option<String>,
    pub real_name: Option<String>,
}

// ───── 人员调动（P2-B / 需求3.2 item7）─────

/// 人员调动请求体：把用户调到目标部门。toDeptId 必填，reason 可选。
#[derive(Debug, Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct TransferReq {
    /// 目标部门 id。
    pub to_dept_id: i64,
    /// 调动原因（可空）。
    pub reason: Option<String>,
}

/// 人员调动留痕 DTO（id 类字段统一字符串化，与 CompanyDTO/DeptDTO 口径一致）。
/// 由 `TransferLogRow`（sqlx::FromRow，i64 原生类型）经 `From` 转换得来。
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TransferLogDTO {
    pub id: String,
    pub user_id: String,
    pub user_name: Option<String>,
    pub from_dept_id: Option<String>,
    pub from_dept_name: Option<String>,
    pub to_dept_id: Option<String>,
    pub to_dept_name: Option<String>,
    pub operator_id: Option<String>,
    pub operator_name: Option<String>,
    pub reason: Option<String>,
    pub created_at: String,
}

impl From<crate::entity::TransferLogRow> for TransferLogDTO {
    fn from(r: crate::entity::TransferLogRow) -> Self {
        Self {
            id: r.id.to_string(),
            user_id: r.user_id.to_string(),
            user_name: r.user_name,
            from_dept_id: r.from_dept_id.map(|x| x.to_string()),
            from_dept_name: r.from_dept_name,
            to_dept_id: r.to_dept_id.map(|x| x.to_string()),
            to_dept_name: r.to_dept_name,
            operator_id: r.operator_id.map(|x| x.to_string()),
            operator_name: r.operator_name,
            reason: r.reason,
            created_at: r.created_at,
        }
    }
}
