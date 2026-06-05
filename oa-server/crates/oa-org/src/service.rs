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
        let comp_code = crate::codegen::gen_company_code();
        let id = repo::insert_company(
            &self.pool,
            NewCompany {
                parent_id: req.parent_id,
                comp_code: &comp_code,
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
                status: req.status,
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
        let dept_code = crate::codegen::gen_dept_code();
        // item9 部门负责人姓名回填：传了 leader_id 则查 sys_user 的 nickname/real_name 覆盖，
        // 否则用请求里手填的 leader_name（兼容）。
        let leader_name = self
            .resolve_leader_name(req.leader_id, req.leader_name.clone())
            .await?;
        let id = repo::insert_dept(
            &self.pool,
            NewDept {
                company_id: req.company_id,
                parent_id: req.parent_id,
                dept_code: &dept_code,
                dept_name: &req.dept_name,
                dept_level: req.dept_level,
                leader_id: req.leader_id,
                leader_name: leader_name.as_deref(),
                remark: req.remark.as_deref(),
                creator_id,
            },
        )
        .await?;
        Ok(repo::find_dept(&self.pool, id).await?.unwrap().into())
    }

    /// item9 负责人姓名解析：有 leader_id 则查库取 nickname/real_name；否则回退手填值。
    async fn resolve_leader_name(
        &self,
        leader_id: Option<i64>,
        fallback: Option<String>,
    ) -> AppResult<Option<String>> {
        if let Some(lid) = leader_id {
            if let Some(name) = repo::user_display_name(&self.pool, lid).await? {
                return Ok(Some(name));
            }
        }
        Ok(fallback)
    }

    pub async fn update_dept(
        &self,
        id: i64,
        req: DeptUpdateReq,
        updater_id: i64,
    ) -> AppResult<DeptDTO> {
        // item9：传了 leader_id 则按其 nickname/real_name 回填 leader_name；
        // 没传 leader_id 时回退手填值（None → COALESCE 保留原负责人名，不被清空）。
        let leader_name = self
            .resolve_leader_name(req.leader_id, req.leader_name.clone())
            .await?;
        repo::update_dept(
            &self.pool,
            id,
            UpdateDept {
                dept_name: req.dept_name.as_deref(),
                leader_id: req.leader_id,
                leader_name: leader_name.as_deref(),
                remark: req.remark.as_deref(),
                status: req.status,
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
        let pos_code = crate::codegen::gen_position_code();
        let id = repo::insert_position(
            &self.pool,
            NewPosition {
                pos_code: &pos_code,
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

    /// 岗位树（item11）：取全部岗位按 parent_id 建树。
    pub async fn position_tree(&self) -> AppResult<Vec<PositionDTO>> {
        let flat = self.list_positions().await?;
        Ok(build_position_tree(flat))
    }

    /// 岗位移动（item11）：自环/子孙检测后仅改 parent_id。
    /// 子孙检测向上遍历 new_parent 的祖先链：若链上遇到 id 自己，则说明会成环，拒绝。
    pub async fn move_position(
        &self,
        id: i64,
        new_parent_id: Option<i64>,
        before_id: Option<i64>,
        operator_id: i64,
    ) -> AppResult<()> {
        if let Some(pid) = new_parent_id {
            if pid == id {
                return Err(oa_common::AppError::Business(
                    "不能把岗位挂到自己下面".into(),
                ));
            }
            // 向上遍历 new_parent 的祖先：若任一祖先 == id，则 new_parent 是 id 的子孙，会成环。
            let mut cur = Some(pid);
            let mut guard = 0;
            while let Some(c) = cur {
                if c == id {
                    return Err(oa_common::AppError::Business("不能挂到自己的子孙下".into()));
                }
                guard += 1;
                if guard > 1000 {
                    break; // 防御已存在的脏环数据，避免死循环
                }
                cur = repo::position_parent_id(&self.pool, c).await?;
            }
        }
        repo::move_position(&self.pool, id, new_parent_id, before_id, operator_id).await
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

    /// 替换式设置用户岗位（item10 一人多岗）。供 oa-system 用户创建/更新时调用。
    pub async fn replace_user_positions(
        &self,
        user_id: i64,
        position_ids: &[i64],
    ) -> AppResult<()> {
        repo::replace_user_positions(&self.pool, user_id, position_ids).await
    }

    /// 用户的岗位 id 列表（一人多岗）。供 oa-system 详情/列表回填 positionIds。
    pub async fn positions_of_user(&self, user_id: i64) -> AppResult<Vec<i64>> {
        repo::positions_of_user(&self.pool, user_id).await
    }

    /// 批量取多个用户的岗位 id（消除列表 N+1）。供 oa-system 列表回填 positionIds。
    pub async fn positions_of_users(&self, ids: &[i64]) -> AppResult<Vec<(i64, i64)>> {
        repo::positions_of_users(&self.pool, ids).await
    }

    /// 取岗位展示名（pos_name）。供 oa-system 回填用户主岗名。
    pub async fn position_name_of(&self, position_id: i64) -> AppResult<Option<String>> {
        repo::position_name_of(&self.pool, position_id).await
    }

    /// 取部门展示名（dept_name）。供 oa-system 回填用户部门名。
    pub async fn dept_name_of(&self, dept_id: i64) -> AppResult<Option<String>> {
        repo::dept_name_of(&self.pool, dept_id).await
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
        let role_code = crate::codegen::gen_role_code();
        repo::insert_role(
            &self.pool,
            NewRole {
                role_code: &role_code,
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
        before_id: Option<i64>,
        operator_id: i64,
    ) -> AppResult<()> {
        repo::move_dept(&self.pool, id, new_parent_id, before_id, operator_id).await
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

    /// 角色权限包复制（item12）：把 from 角色的权限点整包复制到一批 to 角色（替换式）。
    /// 任一 to 为 super_admin 立即拒绝（与 grant_role 一致）；逐个 replace + 审计。
    pub async fn copy_role_perms(
        &self,
        from_role_id: i64,
        to_role_ids: &[i64],
        operator_id: i64,
        operator_name: &str,
    ) -> AppResult<()> {
        let from = repo::find_role(&self.pool, from_role_id)
            .await?
            .ok_or_else(|| {
                oa_common::AppError::NotFound(format!("源角色 {from_role_id} 不存在"))
            })?;
        let perms = repo::perms_of_role(&self.pool, &from.role_code).await?;
        for &to_id in to_role_ids {
            let to = repo::find_role(&self.pool, to_id)
                .await?
                .ok_or_else(|| oa_common::AppError::NotFound(format!("目标角色 {to_id} 不存在")))?;
            if to.role_code == "super_admin" {
                return Err(oa_common::AppError::Business(
                    "超级管理员权限点不可调整（永远全权限）".into(),
                ));
            }
            let before = repo::perms_of_role(&self.pool, &to.role_code).await?;
            repo::replace_role_perms(&self.pool, &to.role_code, &perms).await?;
            crate::audit::log_perm_change(
                &self.pool,
                operator_id,
                operator_name,
                "role_grant",
                "role",
                &to.role_code,
                Some(&before),
                &perms,
            )
            .await?;
        }
        Ok(())
    }

    /// 批量授权（item12）：对一批角色统一替换为同一组权限码。
    /// 任一目标为 super_admin 立即拒绝；逐个 replace（含权限码白名单校验）+ 审计。
    pub async fn batch_grant(
        &self,
        role_ids: &[i64],
        perm_codes: &[String],
        operator_id: i64,
        operator_name: &str,
    ) -> AppResult<()> {
        // 先全部解析并校验目标合法（含 super_admin 拒绝），再统一写，避免部分提交后才报错。
        let mut targets = Vec::with_capacity(role_ids.len());
        for &rid in role_ids {
            let r = repo::find_role(&self.pool, rid)
                .await?
                .ok_or_else(|| oa_common::AppError::NotFound(format!("角色 {rid} 不存在")))?;
            if r.role_code == "super_admin" {
                return Err(oa_common::AppError::Business(
                    "超级管理员权限点不可调整（永远全权限）".into(),
                ));
            }
            targets.push(r.role_code);
        }
        for code in &targets {
            let before = repo::perms_of_role(&self.pool, code).await?;
            repo::replace_role_perms(&self.pool, code, perm_codes).await?;
            crate::audit::log_perm_change(
                &self.pool,
                operator_id,
                operator_name,
                "role_grant",
                "role",
                code,
                Some(&before),
                perm_codes,
            )
            .await?;
        }
        Ok(())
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

    /// 批量取用户姓名（C2）：按 id 列表返回 (id, nickname, realName)。
    /// H-2：脱敏，不再返回 username（登录名）。
    pub async fn users_names(&self, ids: &[i64]) -> AppResult<Vec<UserNameDTO>> {
        Ok(repo::users_names_by_ids(&self.pool, ids)
            .await?
            .into_iter()
            .map(|(id, nickname, real_name)| UserNameDTO {
                id,
                nickname,
                real_name,
            })
            .collect())
    }

    // ───── 人员调动（P2-B / 需求3.2 item7）─────

    /// 人员调动：把用户调到目标部门，不走审批、直接生效并留痕。
    /// 查当前部门（from）→ 查目标部门名（to）→ 改 sys_user + 写 org_transfer_log（单事务）。
    pub async fn transfer_user(
        &self,
        user_id: i64,
        to_dept_id: i64,
        reason: Option<&str>,
        operator_id: i64,
        operator_name: &str,
    ) -> AppResult<()> {
        // 1. 当前用户的部门与展示名（from 侧）
        let (from_dept_id, from_dept_name, user_name) =
            repo::user_transfer_base(&self.pool, user_id)
                .await?
                .ok_or_else(|| oa_common::AppError::NotFound(format!("用户 {user_id} 不存在")))?;
        // 2. 目标部门名（to 侧）；部门不存在则拒绝
        let to_dept_name = repo::dept_name_of(&self.pool, to_dept_id)
            .await?
            .ok_or_else(|| {
                oa_common::AppError::Business(format!("目标部门 {to_dept_id} 不存在"))
            })?;
        // 3. 同部门无需调动
        if from_dept_id == Some(to_dept_id) {
            return Err(oa_common::AppError::Business(
                "该用户已在目标部门，无需调动".into(),
            ));
        }
        // 4. 改部门 + 留痕（单事务）
        repo::do_transfer(
            &self.pool,
            user_id,
            user_name.as_deref(),
            from_dept_id,
            from_dept_name.as_deref(),
            to_dept_id,
            Some(&to_dept_name),
            operator_id,
            operator_name,
            reason,
        )
        .await
    }

    /// 查询调动留痕（按 created_at DESC，limit 200）。userId/deptId 可选过滤。
    pub async fn list_transfer_logs(
        &self,
        user_id: Option<i64>,
        dept_id: Option<i64>,
    ) -> AppResult<Vec<TransferLogDTO>> {
        Ok(repo::list_transfer_logs(&self.pool, user_id, dept_id, 200)
            .await?
            .into_iter()
            .map(TransferLogDTO::from)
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

/// 把扁平岗位列表构建为树（按 parent_id 递归挂载，与部门/权限建树同构）。item11。
fn build_position_tree(flat: Vec<PositionDTO>) -> Vec<PositionDTO> {
    let mut children_of: HashMap<Option<String>, Vec<String>> = HashMap::new();
    for d in &flat {
        children_of
            .entry(d.parent_id.clone())
            .or_default()
            .push(d.id.clone());
    }
    let mut by_id: HashMap<String, PositionDTO> =
        flat.into_iter().map(|d| (d.id.clone(), d)).collect();
    fn attach(
        id: &str,
        by_id: &mut HashMap<String, PositionDTO>,
        children_of: &HashMap<Option<String>, Vec<String>>,
    ) -> Option<PositionDTO> {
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
