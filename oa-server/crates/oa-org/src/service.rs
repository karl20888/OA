//! 4 个业务服务
use oa_common::AppResult;
use oa_infra::DbPool;
use std::collections::HashMap;

use crate::dto::*;
use crate::repo::{
    self, NewCompany, NewDept, NewPosition, NewRole, UpdateCompany, UpdateDept, UpdateRole,
};

#[derive(Clone)]
pub struct OrgService {
    pool: DbPool,
}

impl OrgService {
    pub fn new(pool: DbPool) -> Self {
        Self { pool }
    }

    /// 暴露连接池给 handler 做 RBAC 写守卫（`oa_org::ensure_perm`）。
    pub fn pool(&self) -> &DbPool {
        &self.pool
    }

    // ───── Company ─────

    pub async fn list_companies(&self) -> AppResult<Vec<CompanyDTO>> {
        Ok(repo::list_companies(&self.pool)
            .await?
            .into_iter()
            .map(CompanyDTO::from)
            .collect())
    }

    pub async fn create_company(
        &self,
        req: CompanyCreateReq,
        creator_id: i64,
    ) -> AppResult<CompanyDTO> {
        let id = repo::insert_company(
            &self.pool,
            NewCompany {
                parent_id: req.parent_id,
                comp_code: &req.comp_code,
                comp_name: &req.comp_name,
                short_name: req.short_name.as_deref(),
                comp_type: req.comp_type,
                legal_person: req.legal_person.as_deref(),
                address: req.address.as_deref(),
                contact: req.contact.as_deref(),
                contact_tel: req.contact_tel.as_deref(),
                remark: req.remark.as_deref(),
                creator_id,
            },
        )
        .await?;
        Ok(repo::find_company(&self.pool, id).await?.unwrap().into())
    }

    pub async fn update_company(
        &self,
        id: i64,
        req: CompanyUpdateReq,
        updater_id: i64,
    ) -> AppResult<CompanyDTO> {
        repo::update_company(
            &self.pool,
            id,
            UpdateCompany {
                comp_name: req.comp_name.as_deref(),
                short_name: req.short_name.as_deref(),
                legal_person: req.legal_person.as_deref(),
                address: req.address.as_deref(),
                contact: req.contact.as_deref(),
                contact_tel: req.contact_tel.as_deref(),
                remark: req.remark.as_deref(),
                updater_id,
            },
        )
        .await?;
        Ok(repo::find_company(&self.pool, id).await?.unwrap().into())
    }

    pub async fn delete_company(&self, id: i64, operator_id: i64) -> AppResult<()> {
        repo::delete_company(&self.pool, id, operator_id).await
    }

    // ───── Dept ─────

    /// 扁平列表
    pub async fn list_depts(&self, company_id: Option<i64>) -> AppResult<Vec<DeptDTO>> {
        Ok(repo::list_depts(&self.pool, company_id)
            .await?
            .into_iter()
            .map(DeptDTO::from)
            .collect())
    }

    /// 构建树（按公司过滤）
    pub async fn dept_tree(&self, company_id: Option<i64>) -> AppResult<Vec<DeptDTO>> {
        let flat = self.list_depts(company_id).await?;
        Ok(build_tree(flat))
    }

    pub async fn create_dept(&self, req: DeptCreateReq, creator_id: i64) -> AppResult<DeptDTO> {
        let id = repo::insert_dept(
            &self.pool,
            NewDept {
                company_id: req.company_id,
                parent_id: req.parent_id,
                dept_code: &req.dept_code,
                dept_name: &req.dept_name,
                dept_level: req.dept_level,
                leader_id: req.leader_id,
                leader_name: req.leader_name.as_deref(),
                remark: req.remark.as_deref(),
                creator_id,
            },
        )
        .await?;
        Ok(repo::find_dept(&self.pool, id).await?.unwrap().into())
    }

    pub async fn update_dept(
        &self,
        id: i64,
        req: DeptUpdateReq,
        updater_id: i64,
    ) -> AppResult<DeptDTO> {
        repo::update_dept(
            &self.pool,
            id,
            UpdateDept {
                dept_name: req.dept_name.as_deref(),
                leader_id: req.leader_id,
                leader_name: req.leader_name.as_deref(),
                remark: req.remark.as_deref(),
                updater_id,
            },
        )
        .await?;
        Ok(repo::find_dept(&self.pool, id).await?.unwrap().into())
    }

    pub async fn delete_dept(&self, id: i64, operator_id: i64) -> AppResult<()> {
        repo::delete_dept(&self.pool, id, operator_id).await
    }

    pub async fn find_dept_by_name_in_company(
        &self,
        company_id: i64,
        name: &str,
    ) -> AppResult<Option<DeptDTO>> {
        Ok(
            repo::find_dept_by_name_in_company(&self.pool, company_id, name)
                .await?
                .map(DeptDTO::from),
        )
    }

    // ───── Position ─────

    pub async fn list_positions(&self) -> AppResult<Vec<PositionDTO>> {
        Ok(repo::list_positions(&self.pool)
            .await?
            .into_iter()
            .map(PositionDTO::from)
            .collect())
    }

    pub async fn create_position(
        &self,
        req: PositionCreateReq,
        creator_id: i64,
    ) -> AppResult<PositionDTO> {
        let id = repo::insert_position(
            &self.pool,
            NewPosition {
                pos_code: &req.pos_code,
                pos_name: &req.pos_name,
                category: req.category.as_deref(),
                duty: req.duty.as_deref(),
                level_no: req.level_no,
                parent_id: req.parent_id,
                creator_id,
            },
        )
        .await?;
        Ok(repo::find_position(&self.pool, id).await?.unwrap().into())
    }

    pub async fn update_position(
        &self,
        id: i64,
        req: PositionUpdateReq,
        updater_id: i64,
    ) -> AppResult<PositionDTO> {
        repo::update_position(
            &self.pool,
            id,
            repo::UpdatePosition {
                pos_name: req.pos_name.as_deref(),
                category: req.category.as_deref(),
                duty: req.duty.as_deref(),
                level_no: req.level_no,
                parent_id: req.parent_id,
                updater_id,
            },
        )
        .await?;
        Ok(repo::find_position(&self.pool, id).await?.unwrap().into())
    }

    pub async fn delete_position(&self, id: i64, operator_id: i64) -> AppResult<()> {
        repo::delete_position(&self.pool, id, operator_id).await
    }

    // ───── 岗位-用户 / 岗位-权限 ─────

    pub async fn add_user_position(&self, position_id: i64, user_id: i64) -> AppResult<()> {
        repo::add_user_position(&self.pool, user_id, position_id).await
    }

    pub async fn remove_user_position(&self, position_id: i64, user_id: i64) -> AppResult<()> {
        repo::remove_user_position(&self.pool, user_id, position_id).await
    }

    pub async fn users_of_position(
        &self,
        position_id: i64,
    ) -> AppResult<Vec<(i64, String, Option<String>)>> {
        repo::users_of_position(&self.pool, position_id).await
    }

    pub async fn perms_of_position(&self, position_id: i64) -> AppResult<Vec<String>> {
        repo::perms_of_position(&self.pool, position_id).await
    }

    pub async fn bind_position_perms(
        &self,
        position_id: i64,
        perm_codes: Vec<String>,
    ) -> AppResult<()> {
        repo::replace_position_perms(&self.pool, position_id, &perm_codes).await
    }

    // ───── Role ─────

    pub async fn list_roles(&self) -> AppResult<Vec<RoleDTO>> {
        let roles = repo::list_roles(&self.pool).await?;
        let counts: HashMap<String, i64> = repo::count_users_per_role(&self.pool)
            .await?
            .into_iter()
            .collect();
        Ok(roles
            .into_iter()
            .map(|r| {
                let user_count = counts.get(&r.role_code).copied().unwrap_or(0);
                RoleDTO {
                    id: r.id.to_string(),
                    role_code: r.role_code,
                    role_name: r.role_name,
                    data_scope: r.data_scope,
                    is_builtin: r.is_builtin == 1,
                    status: r.status,
                    remark: r.remark,
                    user_count,
                }
            })
            .collect())
    }

    pub async fn users_of_role(&self, role_id: i64) -> AppResult<Vec<RoleUserDTO>> {
        let role = repo::find_role(&self.pool, role_id)
            .await?
            .ok_or_else(|| oa_common::AppError::NotFound(format!("角色 {role_id} 不存在")))?;
        Ok(repo::users_of_role(&self.pool, &role.role_code)
            .await?
            .into_iter()
            .map(
                |(id, username, nickname, real_name, dept_name, status)| RoleUserDTO {
                    id: id.to_string(),
                    username,
                    nickname,
                    real_name,
                    dept_name,
                    status,
                },
            )
            .collect())
    }

    pub async fn create_role(&self, req: RoleCreateReq, creator_id: i64) -> AppResult<i64> {
        repo::insert_role(
            &self.pool,
            NewRole {
                role_code: &req.role_code,
                role_name: &req.role_name,
                data_scope: req.data_scope,
                remark: req.remark.as_deref(),
                creator_id,
            },
        )
        .await
    }

    pub async fn update_role(
        &self,
        id: i64,
        req: RoleUpdateReq,
        updater_id: i64,
        operator_name: &str,
    ) -> AppResult<()> {
        // 审计：取变更前角色快照
        let before = repo::find_role(&self.pool, id)
            .await?
            .ok_or_else(|| oa_common::AppError::NotFound(format!("角色 {id} 不存在")))?;
        repo::update_role(
            &self.pool,
            id,
            UpdateRole {
                role_name: req.role_name.as_deref(),
                data_scope: req.data_scope,
                remark: req.remark.as_deref(),
                updater_id,
            },
        )
        .await?;
        let new_scope = req.data_scope.unwrap_or(before.data_scope);
        let new_name = req
            .role_name
            .clone()
            .unwrap_or_else(|| before.role_name.clone());
        let before_v = vec![
            format!("dataScope={}", before.data_scope),
            format!("name={}", before.role_name),
        ];
        let after_v = vec![format!("dataScope={new_scope}"), format!("name={new_name}")];
        crate::audit::log_perm_change(
            &self.pool,
            updater_id,
            operator_name,
            "role_update",
            "role",
            &before.role_code,
            Some(&before_v),
            &after_v,
        )
        .await
    }

    pub async fn delete_role(&self, id: i64, operator_id: i64) -> AppResult<()> {
        repo::delete_role(&self.pool, id, operator_id).await
    }

    // ───── Dept move（W3b）─────

    pub async fn move_dept(
        &self,
        id: i64,
        new_parent_id: Option<i64>,
        operator_id: i64,
    ) -> AppResult<()> {
        repo::move_dept(&self.pool, id, new_parent_id, operator_id).await
    }

    // ───── Permission（W3b）─────

    pub async fn list_permissions(&self) -> AppResult<Vec<PermissionDTO>> {
        Ok(repo::list_permissions(&self.pool)
            .await?
            .into_iter()
            .map(PermissionDTO::from)
            .collect())
    }

    pub async fn permission_tree(&self) -> AppResult<Vec<PermissionDTO>> {
        let flat = self.list_permissions().await?;
        Ok(build_perm_tree(flat))
    }

    pub async fn perms_of_role(&self, role_code: &str) -> AppResult<Vec<String>> {
        repo::perms_of_role(&self.pool, role_code).await
    }

    pub async fn grant_role(
        &self,
        role_id: i64,
        perm_codes: Vec<String>,
        operator_id: i64,
        operator_name: &str,
    ) -> AppResult<()> {
        let role = repo::find_role(&self.pool, role_id)
            .await?
            .ok_or_else(|| oa_common::AppError::NotFound(format!("角色 {role_id} 不存在")))?;
        if role.role_code == "super_admin" {
            return Err(oa_common::AppError::Business(
                "超级管理员权限点不可调整（永远全权限）".into(),
            ));
        }
        // 审计：取变更前权限快照
        let before = repo::perms_of_role(&self.pool, &role.role_code).await?;
        repo::replace_role_perms(&self.pool, &role.role_code, &perm_codes).await?;
        crate::audit::log_perm_change(
            &self.pool,
            operator_id,
            operator_name,
            "role_grant",
            "role",
            &role.role_code,
            Some(&before),
            &perm_codes,
        )
        .await
    }

    pub async fn perms_of_user(&self, user_id: i64) -> AppResult<Vec<String>> {
        repo::perms_of_user(&self.pool, user_id).await
    }

    pub async fn data_scope_of_user(&self, user_id: i64) -> AppResult<i64> {
        repo::data_scope_of_user(&self.pool, user_id).await
    }

    pub async fn dept_ids_under(&self, dept_id: i64) -> AppResult<Vec<i64>> {
        repo::dept_ids_under(&self.pool, dept_id).await
    }

    /// 批量取用户姓名（C2）：按 id 列表返回 (id, username, nickname, realName)。
    pub async fn users_names(&self, ids: &[i64]) -> AppResult<Vec<UserNameDTO>> {
        Ok(repo::users_names_by_ids(&self.pool, ids)
            .await?
            .into_iter()
            .map(|(id, username, nickname, real_name)| UserNameDTO {
                id,
                username,
                nickname,
                real_name,
            })
            .collect())
    }
}

fn build_perm_tree(flat: Vec<PermissionDTO>) -> Vec<PermissionDTO> {
    let mut children_of: HashMap<Option<String>, Vec<String>> = HashMap::new();
    for d in &flat {
        children_of
            .entry(d.parent_id.clone())
            .or_default()
            .push(d.id.clone());
    }
    let mut by_id: HashMap<String, PermissionDTO> =
        flat.into_iter().map(|d| (d.id.clone(), d)).collect();
    fn attach(
        id: &str,
        by_id: &mut HashMap<String, PermissionDTO>,
        children_of: &HashMap<Option<String>, Vec<String>>,
    ) -> Option<PermissionDTO> {
        let mut node = by_id.remove(id)?;
        let key = Some(node.id.clone());
        if let Some(kids) = children_of.get(&key) {
            for kid in kids {
                if let Some(c) = attach(kid, by_id, children_of) {
                    node.children.push(c);
                }
            }
        }
        Some(node)
    }
    let roots = children_of.get(&None).cloned().unwrap_or_default();
    roots
        .iter()
        .filter_map(|r| attach(r, &mut by_id, &children_of))
        .collect()
}

/// 把扁平部门列表构建为树（按 sort_no 顺序、递归挂载）
fn build_tree(flat: Vec<DeptDTO>) -> Vec<DeptDTO> {
    // 父 → 子 id 列表（保持原顺序）
    let mut children_of: HashMap<Option<String>, Vec<String>> = HashMap::new();
    for d in &flat {
        children_of
            .entry(d.parent_id.clone())
            .or_default()
            .push(d.id.clone());
    }
    let mut by_id: HashMap<String, DeptDTO> = flat.into_iter().map(|d| (d.id.clone(), d)).collect();

    fn attach(
        id: &str,
        by_id: &mut HashMap<String, DeptDTO>,
        children_of: &HashMap<Option<String>, Vec<String>>,
    ) -> Option<DeptDTO> {
        let mut node = by_id.remove(id)?;
        let key = Some(node.id.clone());
        if let Some(kids) = children_of.get(&key) {
            for kid_id in kids {
                if let Some(child) = attach(kid_id, by_id, children_of) {
                    node.children.push(child);
                }
            }
        }
        Some(node)
    }

    let root_ids = children_of.get(&None).cloned().unwrap_or_default();
    root_ids
        .iter()
        .filter_map(|rid| attach(rid, &mut by_id, &children_of))
        .collect()
}
