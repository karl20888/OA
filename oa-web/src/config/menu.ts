// 侧边栏 + 路由元数据的单一来源
// 在这里增删 → 同步反映到 Sidebar / 路由 / Tabs / 面包屑

export interface MenuItem {
  path: string
  title: string
  icon?: string       // Element Plus icon name
  badge?: string | number
  children?: MenuItem[]
  hidden?: boolean    // 不在侧边栏显示但保留路由（如登录、404）
  perm?: string       // 需要的权限码；缺省=任意登录用户可见。admin('*') 通配全部
}

export const menus: MenuItem[] = [
  {
    path: '/portal',
    title: '工作台',
    icon: 'HomeFilled',
  },
  {
    path: '/notifications',
    title: '通知中心',
    icon: 'Message',
  },
  {
    path: '/flow',
    title: '流程审批',
    icon: 'SetUp',
    children: [
      { path: '/flow/todo',        title: '我的待办',   icon: 'List' },
      { path: '/flow/started',     title: '我发起的',   icon: 'Promotion' },
      { path: '/flow/cc',          title: '抄送给我',   icon: 'CopyDocument' },
      { path: '/flow/apply',       title: '流程目录',   icon: 'Compass' },
      { path: '/flow/definitions', title: '流程定义',   icon: 'Files' },
      { path: '/flow/forms',       title: '表单管理',   icon: 'Edit' },
      { path: '/flow/my-leaves',   title: '我的请假',   icon: 'Calendar' },
      { path: '/flow/my-expenses', title: '我的报销',   icon: 'Money' },
      { path: '/flow/my-overtime', title: '我的加班',   icon: 'Stopwatch' },
      { path: '/flow/my-records',  title: '其他业务记录', icon: 'Tickets' },
      { path: '/flow/my-approved', title: '我的已审批', icon: 'CircleCheck' },
      { path: '/flow/admin-dashboard', title: '数据报表', icon: 'DataAnalysis' },
      { path: '/bigscreen',        title: '数据大屏',   icon: 'Monitor' },
      { path: '/flow/delegates',   title: '委托管理',   icon: 'Connection' },
      { path: '/flow/health',      title: '流程服务',   icon: 'Connection' },
    ],
  },
  {
    path: '/announcements',
    title: '公告中心',
    icon: 'Bell',
    badge: 'NEW',
  },
  {
    path: '/org',
    title: '组织管理',
    icon: 'OfficeBuilding',
    children: [
      { path: '/org/companies', title: '公司管理', icon: 'OfficeBuilding', perm: 'org.company.view' },
      { path: '/org/depts',     title: '部门管理', icon: 'Share',          perm: 'org.dept.view' },
      { path: '/org/roles',     title: '角色管理', icon: 'Avatar',         perm: 'org.role.view' },
      { path: '/org/positions', title: '岗位管理', icon: 'Postcard',       perm: 'org.position.write' },
      { path: '/org/users',     title: '用户管理', icon: 'UserFilled',     perm: 'org.user.view' },
      { path: '/org/orgchart',  title: '组织架构图', icon: 'Share',        perm: 'org.user.view' },
    ],
  },
  {
    path: '/asset',
    title: '资产管理',
    icon: 'Box',
    children: [
      { path: '/asset/ledger', title: '资产台账', icon: 'Box', perm: 'asset.create' },
    ],
  },
  {
    path: '/hr',
    title: '人事协同',
    icon: 'User',
    children: [
      { path: '/hr/employees', title: '员工档案', icon: 'User', perm: 'hr.employee.update' },
    ],
  },
  {
    path: '/doc',
    title: '公文管理',
    icon: 'Tickets',
    children: [
      { path: '/doc/documents', title: '发文/收文', icon: 'Tickets', perm: 'doc.outgoing.write' },
      { path: '/doc/knowledge', title: '知识库',   icon: 'Reading' },
    ],
  },
  {
    path: '/office',
    title: '行政办公',
    icon: 'Calendar',
    perm: 'office.meeting.write',
  },
  {
    path: '/report/dashboard',
    title: '数据报表',
    icon: 'TrendCharts',
    perm: 'hr.employee.update',
  },
  {
    path: '/integ',
    title: '集成对接',
    icon: 'Connection',
    perm: 'integ.app.write',
  },
  {
    path: '/system',
    title: '系统管理',
    icon: 'Setting',
    children: [
      { path: '/system/settings', title: '系统设置',   icon: 'Setting',         perm: 'org.role.view' },
      { path: '/system/dicts',   title: '字典管理',   icon: 'Document',         perm: 'org.role.view' },
      { path: '/system/configs', title: '系统参数', icon: 'Tools',       perm: 'org.role.view' },
      { path: '/system/logs',    title: '日志中心',   icon: 'DocumentChecked',  perm: 'org.role.view' },
      { path: '/system/perms',   title: '权限点',     icon: 'Lock',             perm: 'org.role.grant' },
      { path: '/system/perm-audit', title: '权限审计', icon: 'Warning',        perm: 'org.audit.read' },
    ],
  },
]

/**
 * 按权限过滤菜单树：保留无 perm（任意登录可见）或命中 has(perm) 的项；
 * 子菜单全被过滤光的父级一并隐藏。admin('*') 由 has() 通配，故菜单全开。
 */
export function filterMenusByPerm(items: MenuItem[], has: (code: string) => boolean): MenuItem[] {
  const out: MenuItem[] = []
  for (const m of items) {
    if (m.children?.length) {
      const kids = filterMenusByPerm(m.children, has)
      if (kids.length) out.push({ ...m, children: kids })
    } else if (!m.perm || has(m.perm)) {
      out.push(m)
    }
  }
  return out
}

/** 拉平菜单获取所有可路由叶子节点 */
export function flatLeaves(items: MenuItem[] = menus): MenuItem[] {
  const out: MenuItem[] = []
  const walk = (arr: MenuItem[]) => {
    for (const m of arr) {
      if (m.children?.length) walk(m.children)
      else out.push(m)
    }
  }
  walk(items)
  return out
}

/** 通过 path 反查 title（用于面包屑） */
export function lookupTitle(path: string): string {
  for (const m of menus) {
    if (m.path === path) return m.title
    for (const c of m.children || []) {
      if (c.path === path) return c.title
    }
  }
  return ''
}

/** 路径 → 父级路径数组 (用于面包屑) */
export function breadcrumbOf(path: string): MenuItem[] {
  for (const m of menus) {
    if (m.path === path) return [m]
    for (const c of m.children || []) {
      if (c.path === path) return [m, c]
    }
  }
  return []
}
