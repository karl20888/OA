import http from './client'

// ─── Company ───
export interface CompanyDTO {
  id: string
  parentId?: string | null
  compCode: string
  compName: string
  shortName?: string | null
  compType: number
  legalPerson?: string | null
  address?: string | null
  contact?: string | null
  contactTel?: string | null
  status: number
  remark?: string | null
  createdAt: string
  updatedAt: string
}
export interface CompanyCreateReq {
  parentId?: number | null
  compName: string
  shortName?: string
  compType?: number
  legalPerson?: string
  address?: string
  contact?: string
  contactTel?: string
  status?: number
  remark?: string
}

// ─── Dept ───
export interface DeptDTO {
  id: string
  companyId: string
  parentId?: string | null
  deptCode: string
  deptName: string
  deptLevel: number
  leaderId?: string | null
  leaderName?: string | null
  path?: string | null
  status: number
  createdAt: string
  updatedAt: string
  children?: DeptDTO[]
}
export interface DeptCreateReq {
  companyId: number
  parentId?: number | null
  deptName: string
  deptLevel?: number
  leaderId?: number
  leaderName?: string
  status?: number
  remark?: string
}

// ─── Position ───
export interface PositionDTO {
  id: string
  posCode: string
  posName: string
  category?: string | null
  duty?: string | null
  levelNo?: number | null
  parentId?: string | null
  status: number
  children?: PositionDTO[]
}
export interface PositionCreateReq {
  posName: string
  duty?: string
  parentId?: number
}
export interface PositionUpdateReq {
  posName?: string
  category?: string
  duty?: string
  levelNo?: number
  parentId?: number
}
export interface PositionUser {
  id: string
  username: string
  nickname?: string | null
}

// ─── Role ───
export interface RoleDTO {
  id: string
  roleCode: string
  roleName: string
  dataScope: number      // 1本人 2本部门 3含下级 4本公司 5全部 9自定义
  isBuiltin: boolean
  status: number
  remark?: string | null
  userCount: number
}
export interface RoleCreateReq {
  roleName: string
  dataScope?: number
  remark?: string
}
export interface RoleUpdateReq {
  roleName?: string
  dataScope?: number
  remark?: string
}

/** 角色下拉选项（向导审批人=role / 抄送=role 用）：label=role_name, value=role_code。 */
export interface RoleOption {
  label: string   // 角色名称 role_name
  value: string   // 角色编码 role_code（WizardNode.approverValue / WizardCc.value 使用）
}

export interface RoleUserDTO {
  id: string
  username: string
  nickname: string
  realName?: string | null
  deptName?: string | null
  status: number          // 0禁用 1启用 2离职
}

// ─── Permission (W3b) ───
export interface PermissionDTO {
  id: string
  parentId?: string | null
  permCode: string
  permName: string
  permType: number          // 1菜单 2按钮 3接口 4数据
  path?: string | null
  api?: string | null
  icon?: string | null
  sortNo: number
  visible: boolean
  children?: PermissionDTO[]
}

export interface MeDTO {
  userId: string
  username: string
  permissions: string[]
  dataScope: number          // 1本人 2本部门 3含下级 4本公司 5全部 9自定义
}

// 用户姓名批量（契约 C2；H-2：脱敏，不再返回 username）
export interface UserName {
  id: number
  nickname?: string | null
  realName?: string | null
}

export const permTypeText: Record<number, string> = {
  1: '菜单',
  2: '按钮',
  3: '接口',
  4: '数据',
}

// ─── APIs ───
export const orgApi = {
  // Company
  listCompanies()                                    { return http.get<any, CompanyDTO[]>('/org/companies') },
  createCompany(req: CompanyCreateReq)               { return http.post<any, CompanyDTO>('/org/companies', req) },
  updateCompany(id: string, req: Partial<CompanyCreateReq>) {
    return http.put<any, CompanyDTO>(`/org/companies/${id}`, req)
  },
  deleteCompany(id: string)                          { return http.delete<any, { ok: boolean }>(`/org/companies/${id}`) },

  // Dept
  listDepts(companyId?: number)                      { return http.get<any, DeptDTO[]>('/org/depts', { params: { companyId } }) },
  deptTree(companyId?: number)                       { return http.get<any, DeptDTO[]>('/org/depts/tree', { params: { companyId } }) },
  createDept(req: DeptCreateReq)                     { return http.post<any, DeptDTO>('/org/depts', req) },
  updateDept(id: string, req: Partial<DeptCreateReq>) { return http.put<any, DeptDTO>(`/org/depts/${id}`, req) },
  deleteDept(id: string)                             { return http.delete<any, { ok: boolean }>(`/org/depts/${id}`) },

  // Position
  listPositions()                                    { return http.get<any, PositionDTO[]>('/org/positions') },
  createPosition(req: PositionCreateReq)             { return http.post<any, PositionDTO>('/org/positions', req) },
  updatePosition(id: string, req: PositionUpdateReq) { return http.put<any, PositionDTO>(`/org/positions/${id}`, req) },
  deletePosition(id: string)                         { return http.delete<any, { ok: boolean }>(`/org/positions/${id}`) },
  positionUsers(id: string)                          { return http.get<any, PositionUser[]>(`/org/positions/${id}/users`) },
  addPositionUser(id: string, userId: number)        { return http.post<any, { ok: boolean }>(`/org/positions/${id}/users`, { userId }) },
  removePositionUser(id: string, userId: number)     { return http.delete<any, { ok: boolean }>(`/org/positions/${id}/users/${userId}`) },
  positionPerms(id: string)                          { return http.get<any, string[]>(`/org/positions/${id}/perms`) },
  bindPositionPerms(id: string, permCodes: string[]) { return http.put<any, { ok: boolean }>(`/org/positions/${id}/perms`, { permCodes }) },
  positionTree()                                     { return http.get<any, PositionDTO[]>('/org/positions/tree') },
  movePosition(id: string, payload: { newParentId: number | null; beforeId?: number | null }) { return http.post<any, { ok: boolean }>(`/org/positions/${id}/move`, payload) },

  // Role
  listRoles()                                        { return http.get<any, RoleDTO[]>('/org/roles') },
  createRole(req: RoleCreateReq)                     { return http.post<any, { id: string }>('/org/roles', req) },
  updateRole(id: string, req: RoleUpdateReq)         { return http.put<any, { ok: boolean }>(`/org/roles/${id}`, req) },
  deleteRole(id: string)                             { return http.delete<any, { ok: boolean }>(`/org/roles/${id}`) },
  /** 角色下拉选项（label=role_name, value=role_code）；复用 GET /org/roles，向导审批人/抄送下拉用。 */
  async roleOptions(): Promise<RoleOption[]> {
    const roles = await http.get<any, RoleDTO[]>('/org/roles')
    return roles.map(r => ({ label: r.roleName, value: r.roleCode }))
  },

  // ── W3b ──
  moveDept(id: string, payload: { newParentId: number | null; beforeId?: number | null }) {
    return http.post<any, { ok: boolean }>(`/org/depts/${id}/move`, payload)
  },
  listPermissions()                                  { return http.get<any, PermissionDTO[]>('/org/permissions') },
  permissionTree()                                   { return http.get<any, PermissionDTO[]>('/org/permissions/tree') },
  rolePerms(id: string)                              { return http.get<any, string[]>(`/org/roles/${id}/perms`) },
  roleUsers(id: string)                              { return http.get<any, RoleUserDTO[]>(`/org/roles/${id}/users`) },
  grantRole(id: string, permCodes: string[])         { return http.put<any, { ok: boolean }>(`/org/roles/${id}/perms`, { permCodes }) },
  copyRolePerms(fromRoleId: number, toRoleIds: number[]) { return http.post<any, { ok: boolean }>('/org/roles/copy-perms', { fromRoleId, toRoleIds }) },
  batchGrant(roleIds: number[], permCodes: string[]) { return http.post<any, { ok: boolean }>('/org/roles/batch-grant', { roleIds, permCodes }) },
  mePerms()                                          { return http.get<any, MeDTO>('/org/me/perms') },
  /** 账号权限校验（item14）：查指定用户的权限点 + 数据范围。 */
  userPerms(id: number) {
    return http.get<any, { userId: string; permissions: string[]; dataScope: number }>(`/org/users/${id}/perms`)
  },

  // 用户姓名批量（契约 C2，给流程/抄送显示人名用）
  userNames(ids: (number | string)[]) {
    return http.get<any, UserName[]>('/org/users/names', { params: { ids: ids.join(',') } })
  },

  // ── 权限审计（item6）──
  permLogs(q: { targetType?: string; targetId?: string; onlyAlert?: boolean } = {}) {
    return http.get<any, PermLogRow[]>('/org/perm-logs', { params: q })
  },
  permLogAlerts()                                    { return http.get<any, PermLogRow[]>('/org/perm-logs/alerts') },

  // ── 人员调动（P2-B / item7）──
  /** 人员调动：不走审批、直接生效并留痕。toDeptId=目标部门 id，reason 可选。 */
  transferUser(id: number | string, toDeptId: number, reason?: string | null) {
    return http.post<any, { ok: boolean }>(`/org/users/${id}/transfer`, { toDeptId, reason: reason || null })
  },
  /** 调动留痕查询：userId 精确匹配、deptId 命中调出/调入任一侧，均可选；created_at DESC，limit 200。 */
  transferLogs(params: { userId?: number | string; deptId?: number | string } = {}) {
    return http.get<any, TransferLogDTO[]>('/org/transfer-logs', { params })
  },
}

// 人员调动留痕（P2-B / item7）——id 类字段全部字符串化，与 CompanyDTO/DeptDTO 口径一致
export interface TransferLogDTO {
  id: string
  userId: string
  userName?: string | null
  fromDeptId?: string | null
  fromDeptName?: string | null
  toDeptId?: string | null
  toDeptName?: string | null
  operatorId?: string | null
  operatorName?: string | null
  reason?: string | null
  createdAt: string
}

// 权限变更日志行（item6）
export interface PermLogRow {
  id: number
  operatorId: number
  operatorName?: string | null
  changeType: string
  targetType: string
  targetId: string
  beforeVal?: string | null
  afterVal?: string | null
  isAlert: number
  createdAt: string
}

export const permChangeTypeText: Record<string, string> = {
  role_grant: '角色授权',
  role_update: '角色属性变更',
  user_role_assign: '用户角色分配',
}

// 数据范围中文
export const dataScopeText: Record<number, string> = {
  1: '本人',
  2: '本部门',
  3: '本部门及下级',
  4: '本公司',
  5: '全部',
  9: '自定义',
}
