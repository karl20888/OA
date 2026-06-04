//! 用户管理业务层
use oa_auth::password;
use oa_common::{AppError, AppResult, PageResult};
use oa_infra::DbPool;
use oa_org::OrgService;

use crate::dto::{ResetPasswordReq, UserCreateReq, UserDTO, UserListQuery, UserUpdateReq};
use crate::entity::UserRow;
use crate::repo::{self, NewUser, UpdateUser, UserFilter};

/// 依据登录者数据范围（org_role.data_scope）生成 sys_user 列表的附加 WHERE 片段。
///
/// data_scope 取值（见 org_module.sql 注释）：1 本人 / 2 本部门 / 3 含下级 /
/// 4 本公司 / 5 全部 / 9 自定义。`None` 表示不限制（全部数据）。
///
/// 纯函数：只内联 i64（id），不接受任何用户输入字符串，故无 SQL 注入风险。
/// `dept_descendants` 仅在 scope=3/9（含下级）时由调用方预先查好传入。
/// sys_user 列表的数据范围过滤片段。委托到 oa-common 的通用实现（列名=sys_user 的
/// id/dept_id/company_id），输出与历史逐字一致；通用 helper 同时供业务模块（资产等）复用。
fn data_scope_where(
    scope: i64,
    is_admin: bool,
    me_id: i64,
    my_dept: Option<i64>,
    my_company: Option<i64>,
    dept_descendants: &[i64],
) -> Option<String> {
    oa_common::data_scope::data_scope_where(
        scope,
        is_admin,
        me_id,
        my_dept,
        my_company,
        dept_descendants,
        &oa_common::data_scope::ScopeCols {
            id_col: "id",
            dept_col: Some("dept_id"),
            company_col: Some("company_id"),
        },
    )
}

#[derive(Clone)]
pub struct UserService {
    pool: DbPool,
    org: OrgService,
}

impl UserService {
    pub fn new(pool: DbPool) -> Self {
        let org = OrgService::new(pool.clone());
        Self { pool, org }
    }

    /// 暴露连接池给 handler 做 RBAC 写守卫（`oa_org::ensure_perm`）。
    pub fn pool(&self) -> &DbPool {
        &self.pool
    }

    /// 列表查询。`requester_id` 为当前登录用户，用于按其数据范围注入 WHERE 过滤。
    pub async fn search(
        &self,
        q: UserListQuery,
        requester_id: i64,
    ) -> AppResult<PageResult<UserDTO>> {
        // ── 数据范围注入 ──
        let requester = repo::find_by_id(&self.pool, requester_id).await?;
        let (is_admin, my_dept, my_company) = match &requester {
            Some(r) => (r.is_admin == 1, r.dept_id, r.company_id),
            // 找不到登录者（异常）时按最严格处理：仅本人
            None => (false, None, None),
        };
        let scope = self.org.data_scope_of_user(requester_id).await?;
        let dept_descendants = if matches!(scope, 3 | 9) {
            match my_dept {
                Some(d) => self.org.dept_ids_under(d).await?,
                None => vec![],
            }
        } else {
            vec![]
        };
        let extra_where = data_scope_where(
            scope,
            is_admin,
            requester_id,
            my_dept,
            my_company,
            &dept_descendants,
        );

        let f = UserFilter {
            keyword: q.keyword.filter(|s| !s.is_empty()),
            status: q.status,
            dept_id: q.dept_id,
            extra_where,
        };
        let page_no = q.page_no.unwrap_or(1).max(1);
        let page_size = q.page_size.unwrap_or(20).clamp(1, 200);
        let offset = (page_no - 1) * page_size;

        let total = repo::count_users(&self.pool, &f).await?;
        let rows = repo::list_users(&self.pool, &f, offset, page_size).await?;

        // 批量取本页用户角色，消除 N+1（原先每个用户单独 roles_of 一次 SQL）
        let ids: Vec<i64> = rows.iter().map(|r| r.id).collect();
        let mut role_map: std::collections::HashMap<i64, Vec<String>> =
            std::collections::HashMap::new();
        for (uid, code) in repo::roles_of_users(&self.pool, &ids).await? {
            role_map.entry(uid).or_default().push(code);
        }
        // 批量取本页用户岗位（item10），同样以一次 IN 查询消除 N+1。
        let mut pos_map: std::collections::HashMap<i64, Vec<String>> =
            std::collections::HashMap::new();
        for (uid, pid) in self.org.positions_of_users(&ids).await? {
            pos_map.entry(uid).or_default().push(pid.to_string());
        }
        let dtos = rows
            .into_iter()
            .map(|r| {
                let roles = role_map.remove(&r.id).unwrap_or_default();
                let position_ids = pos_map.remove(&r.id).unwrap_or_default();
                let mut dto = UserDTO::from_row(r, roles, true);
                dto.position_ids = position_ids;
                dto
            })
            .collect();

        Ok(PageResult::new(page_no, page_size, total as u64, dtos))
    }

    pub async fn get(&self, id: i64) -> AppResult<UserDTO> {
        let row = repo::find_by_id(&self.pool, id)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("用户 {id} 不存在")))?;
        let roles = repo::roles_of(&self.pool, id).await?;
        let mut dto = UserDTO::from_row(row, roles, true);
        // 一人多岗（item10）：回填 positionIds（字符串化）。
        dto.position_ids = self
            .org
            .positions_of_user(id)
            .await?
            .into_iter()
            .map(|p| p.to_string())
            .collect();
        Ok(dto)
    }

    /// item9/item10 部门名回填：dept_id 为 Some 则按其取 dept_name；否则回退手填值。
    async fn resolve_dept_name(
        &self,
        dept_id: Option<i64>,
        fallback: Option<String>,
    ) -> AppResult<Option<String>> {
        if let Some(did) = dept_id {
            if let Some(name) = self.org.dept_name_of(did).await? {
                return Ok(Some(name));
            }
        }
        Ok(fallback)
    }

    /// item10 主岗名回填：取首个 position_id 的 pos_name；空集或查不到则回退手填值。
    async fn resolve_position_name(
        &self,
        position_ids: &[i64],
        fallback: Option<String>,
    ) -> AppResult<Option<String>> {
        if let Some(&first) = position_ids.first() {
            if let Some(name) = self.org.position_name_of(first).await? {
                return Ok(Some(name));
            }
        }
        Ok(fallback)
    }

    pub async fn find_for_login(&self, username: &str) -> AppResult<Option<UserRow>> {
        repo::find_by_username(&self.pool, username).await
    }

    pub async fn create(&self, req: UserCreateReq, creator_id: i64) -> AppResult<UserDTO> {
        if repo::find_by_username(&self.pool, &req.username)
            .await?
            .is_some()
        {
            return Err(AppError::Business(format!(
                "用户名 {} 已存在",
                req.username
            )));
        }
        // 密码复杂度校验（系统参数 sys.password.*，可后台配置）
        oa_auth::load_password_policy(&self.pool)
            .await?
            .validate(&req.password)
            .map_err(AppError::Business)?;
        let hash = password::hash(&req.password)
            .map_err(|e| AppError::Internal(format!("password hash: {e}")))?;
        // item10/item9 冗余展示字段回填：主岗名取首个 position_id 的 pos_name（无则回退手填
        // position_name）；dept_name 按 dept_id 取（无则回退手填）。
        let dept_name = self
            .resolve_dept_name(req.dept_id, req.dept_name.clone())
            .await?;
        let position_name = self
            .resolve_position_name(&req.position_ids, req.position_name.clone())
            .await?;
        let id = repo::insert_user(
            &self.pool,
            NewUser {
                username: &req.username,
                password_hash: &hash,
                nickname: &req.nickname,
                real_name: req.real_name.as_deref(),
                mobile: req.mobile.as_deref(),
                email: req.email.as_deref(),
                emp_no: req.emp_no.as_deref(),
                dept_id: req.dept_id,
                dept_name: dept_name.as_deref(),
                position_name: position_name.as_deref(),
                gender: req.gender,
                expire_date: req.expire_date.as_deref(),
                remark: req.remark.as_deref(),
                creator_id,
                is_admin: 0,
            },
        )
        .await?;
        // 一人多岗（item10）：写 user_position 关联（空集 = 不挂岗位）。
        self.org
            .replace_user_positions(id, &req.position_ids)
            .await?;
        if !req.role_codes.is_empty() {
            repo::replace_roles(&self.pool, id, &req.role_codes).await?;
            // 权限审计（item6）：用户角色分配留痕 + 异常预警（普通账号被授 super_admin）
            let _ = oa_org::audit::log_perm_change(
                &self.pool,
                creator_id,
                "",
                "user_role_assign",
                "user",
                &id.to_string(),
                None,
                &req.role_codes,
            )
            .await;
        }
        self.get(id).await
    }

    pub async fn update(&self, id: i64, req: UserUpdateReq, updater_id: i64) -> AppResult<UserDTO> {
        // 防「读-改-存」污染:列表/详情返回的 mobile 是脱敏值(含 '*'),前端编辑表单
        // 若把回填的掩码串原样提交,COALESCE 会用掩码覆盖真实号码致 PII 永久丢失。
        // 故含 '*' 的 mobile 一律视为「未修改」丢弃(置 None,让 COALESCE 保留原值)。
        let mobile = req.mobile.as_deref().filter(|m| !m.contains('*'));
        // 一人多岗（item10）：position_ids 为 Some 时替换该用户岗位，并按首个岗位回填主岗名；
        // None 时不动岗位、position_name 跟随手填值（COALESCE 保留原值）。
        if let Some(pids) = req.position_ids.as_ref() {
            self.org.replace_user_positions(id, pids).await?;
        }
        // dept_name：dept_id 为 Some 则按其回填；否则跟随手填值。
        let dept_name = self
            .resolve_dept_name(req.dept_id, req.dept_name.clone())
            .await?;
        // position_name：position_ids 为 Some 则按首个岗位回填（空集回退手填）；
        // None 则跟随手填值（None → COALESCE 保留原值）。
        let position_name = match req.position_ids.as_ref() {
            Some(pids) => {
                self.resolve_position_name(pids, req.position_name.clone())
                    .await?
            }
            None => req.position_name.clone(),
        };
        repo::update_user(
            &self.pool,
            id,
            UpdateUser {
                nickname: req.nickname.as_deref(),
                real_name: req.real_name.as_deref(),
                mobile,
                email: req.email.as_deref(),
                emp_no: req.emp_no.as_deref(),
                dept_id: req.dept_id,
                dept_name: dept_name.as_deref(),
                position_name: position_name.as_deref(),
                gender: req.gender,
                expire_date: req.expire_date.as_deref(),
                remark: req.remark.as_deref(),
                updater_id,
            },
        )
        .await?;
        if let Some(roles) = req.role_codes.as_ref() {
            // 权限审计（item6）：捕获分配前角色快照，再 replace，最后留痕（异常预警）
            let before = repo::roles_of(&self.pool, id).await?;
            repo::replace_roles(&self.pool, id, roles).await?;
            let _ = oa_org::audit::log_perm_change(
                &self.pool,
                updater_id,
                "",
                "user_role_assign",
                "user",
                &id.to_string(),
                Some(&before),
                roles,
            )
            .await;
        }
        self.get(id).await
    }

    pub async fn enable(&self, id: i64, operator_id: i64) -> AppResult<()> {
        repo::set_status(&self.pool, id, 1, operator_id).await
    }

    pub async fn disable(&self, id: i64, operator_id: i64) -> AppResult<()> {
        repo::set_status(&self.pool, id, 0, operator_id).await
    }

    pub async fn delete(&self, id: i64, operator_id: i64) -> AppResult<()> {
        if id == operator_id {
            return Err(AppError::Business("不能注销自己".into()));
        }
        repo::soft_delete(&self.pool, id, operator_id).await
    }

    pub async fn reset_password(
        &self,
        id: i64,
        req: ResetPasswordReq,
        operator_id: i64,
    ) -> AppResult<()> {
        // 密码复杂度校验（系统参数 sys.password.*）
        oa_auth::load_password_policy(&self.pool)
            .await?
            .validate(&req.new_password)
            .map_err(AppError::Business)?;
        let hash = password::hash(&req.new_password)
            .map_err(|e| AppError::Internal(format!("password hash: {e}")))?;
        repo::set_password(&self.pool, id, &hash, operator_id).await
    }

    pub async fn touch_login(&self, id: i64, ip: Option<&str>) -> AppResult<()> {
        repo::touch_last_login(&self.pool, id, ip).await
    }
}

#[cfg(test)]
mod tests {
    use super::data_scope_where;

    #[test]
    fn admin_sees_all_regardless_of_scope() {
        assert_eq!(data_scope_where(1, true, 9, Some(3), Some(1), &[]), None);
    }

    #[test]
    fn scope_all_no_filter() {
        assert_eq!(data_scope_where(5, false, 9, Some(3), Some(1), &[]), None);
    }

    #[test]
    fn scope_self_only() {
        assert_eq!(
            data_scope_where(1, false, 42, Some(3), Some(1), &[]),
            Some(" AND id = 42".to_string())
        );
    }

    #[test]
    fn scope_own_dept() {
        assert_eq!(
            data_scope_where(2, false, 42, Some(3), Some(1), &[]),
            Some(" AND dept_id = 3".to_string())
        );
    }

    #[test]
    fn scope_dept_and_below_uses_descendants() {
        assert_eq!(
            data_scope_where(3, false, 42, Some(3), Some(1), &[3, 7, 9]),
            Some(" AND dept_id IN (3,7,9)".to_string())
        );
    }

    #[test]
    fn scope_dept_and_below_without_descendants_falls_back_to_own_dept() {
        assert_eq!(
            data_scope_where(3, false, 42, Some(3), Some(1), &[]),
            Some(" AND dept_id = 3".to_string())
        );
    }

    #[test]
    fn scope_company() {
        assert_eq!(
            data_scope_where(4, false, 42, Some(3), Some(8), &[]),
            Some(" AND company_id = 8".to_string())
        );
    }

    #[test]
    fn scope_custom_9_is_restricted_not_all() {
        // 9 自定义不得被当成"全部"放行；无范围表时回退含下级语义
        assert_eq!(
            data_scope_where(9, false, 42, Some(3), Some(1), &[3, 7]),
            Some(" AND dept_id IN (3,7)".to_string())
        );
    }

    #[test]
    fn no_dept_non_admin_restricts_to_self() {
        assert_eq!(
            data_scope_where(2, false, 42, None, None, &[]),
            Some(" AND id = 42".to_string())
        );
    }
}
