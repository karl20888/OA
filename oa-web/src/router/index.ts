import { createRouter, createWebHistory, type RouteRecordRaw } from 'vue-router'
import NProgress from 'nprogress'
import 'nprogress/nprogress.css'
import { useAuthStore } from '@/stores/auth'
import { useAppStore } from '@/stores/app'
import { orgApi } from '@/api/org'

NProgress.configure({ showSpinner: false, trickleSpeed: 100 })

const routes: RouteRecordRaw[] = [
  {
    path: '/login',
    component: () => import('@/pages/login/index.vue'),
    meta: { title: '登录', public: true },
  },
  {
    path: '/bigscreen',
    component: () => import('@/pages/portal/BigScreen.vue'),
    meta: { title: '数据大屏' },
  },
  {
    path: '/',
    component: () => import('@/layouts/MainLayout.vue'),
    redirect: '/portal',
    children: [
      { path: 'portal',              meta: { title: '工作台',     icon: 'HomeFilled' },     component: () => import('@/pages/portal/Workbench.vue') },
      { path: 'announcements',       meta: { title: '公告中心',   icon: 'Bell' },           component: () => import('@/pages/portal/Announcements.vue') },
      { path: 'notifications',       meta: { title: '通知中心',   icon: 'Message' },        component: () => import('@/pages/portal/Notifications.vue') },
      { path: 'help',                meta: { title: '使用手册',   icon: 'Document', hideInMenu: true }, component: () => import('@/pages/portal/Help.vue') },
      { path: 'user/profile',        meta: { title: '个人资料',   icon: 'User', hideInMenu: true },     component: () => import('@/pages/user/Profile.vue') },
      { path: 'user/preferences',    meta: { title: '偏好设置',   icon: 'Setting', hideInMenu: true },  component: () => import('@/pages/user/Preferences.vue') },

      { path: 'flow/todo',           meta: { title: '我的待办',   icon: 'List' },           component: () => import('@/pages/flow/Todo.vue') },
      { path: 'flow/started',        meta: { title: '我发起的',   icon: 'Promotion' },      component: () => import('@/pages/flow/Started.vue') },
      { path: 'flow/cc',             meta: { title: '抄送给我',   icon: 'CopyDocument' },   component: () => import('@/pages/flow/Cc.vue') },
      { path: 'flow/apply',          meta: { title: '流程目录',   icon: 'Compass' },        component: () => import('@/pages/flow/Apply.vue') },
      { path: 'flow/definitions',    meta: { title: '流程定义',   icon: 'Files' },          component: () => import('@/pages/flow/Definitions.vue') },
      { path: 'flow/delegates',      meta: { title: '委托管理',   icon: 'Connection' },     component: () => import('@/pages/flow/Delegates.vue') },
      { path: 'flow/designer',       meta: { title: '流程设计器', icon: 'EditPen', hideInMenu: true }, component: () => import('@/pages/flow/DesignerEntry.vue') },
      { path: 'flow/designer/:id',   meta: { title: '流程设计器', icon: 'EditPen', hideInMenu: true }, component: () => import('@/pages/flow/DesignerEntry.vue') },
      { path: 'flow/forms',          meta: { title: '表单管理',   icon: 'Edit' },           component: () => import('@/pages/flow/FlowForms.vue') },
      { path: 'flow/form-designer',  meta: { title: '表单设计器', icon: 'Edit', hideInMenu: true }, component: () => import('@/pages/flow/FormDesigner.vue') },
      { path: 'flow/my-leaves',      meta: { title: '我的请假',   icon: 'Calendar' },       component: () => import('@/pages/flow/MyLeaves.vue') },
      { path: 'flow/my-expenses',    meta: { title: '我的报销',   icon: 'Money' },          component: () => import('@/pages/flow/MyExpenses.vue') },
      { path: 'flow/my-overtime',    meta: { title: '我的加班',   icon: 'Stopwatch' },      component: () => import('@/pages/flow/MyOvertime.vue') },
      { path: 'flow/my-records',     meta: { title: '其他业务记录', icon: 'Tickets' },      component: () => import('@/pages/flow/MyRecords.vue') },
      { path: 'flow/my-approved',    meta: { title: '我的已审批', icon: 'CircleCheck' },    component: () => import('@/pages/flow/MyApproved.vue') },
      { path: 'flow/admin-dashboard',meta: { title: '数据报表',   icon: 'DataAnalysis' },   component: () => import('@/pages/flow/AdminDashboard.vue') },
      { path: 'flow/instances/:id',  meta: { title: '流程详情',   icon: 'Document', hideInMenu: true }, component: () => import('@/pages/flow/Detail.vue') },
      { path: 'flow/health',         meta: { title: '流程服务',   icon: 'Connection' },     component: () => import('@/pages/flow/Health.vue') },

      { path: 'org/companies',       meta: { title: '公司管理',   icon: 'OfficeBuilding' }, component: () => import('@/pages/org/Companies.vue') },
      { path: 'org/depts',           meta: { title: '部门管理',   icon: 'Share' },          component: () => import('@/pages/org/Depts.vue') },
      { path: 'org/roles',           meta: { title: '角色管理',   icon: 'Avatar' },         component: () => import('@/pages/org/Roles.vue') },
      { path: 'org/positions',       meta: { title: '岗位管理',   icon: 'Postcard' },       component: () => import('@/pages/org/Positions.vue') },
      { path: 'org/users',           meta: { title: '用户管理',   icon: 'UserFilled' },     component: () => import('@/pages/org/Users.vue') },
      { path: 'org/orgchart',        meta: { title: '组织架构图', icon: 'Share' },          component: () => import('@/pages/org/OrgChart.vue') },

      { path: 'asset/ledger',        meta: { title: '资产台账',   icon: 'Box' },            component: () => import('@/pages/asset/AssetLedger.vue') },

      { path: 'hr/employees',        meta: { title: '员工档案',   icon: 'User' },           component: () => import('@/pages/hr/Employees.vue') },

      { path: 'doc/documents',       meta: { title: '公文管理',   icon: 'Tickets' },        component: () => import('@/pages/doc/Documents.vue') },
      { path: 'doc/knowledge',       meta: { title: '知识库',     icon: 'Reading' },        component: () => import('@/pages/doc/Knowledge.vue') },

      { path: 'office',              meta: { title: '行政办公',   icon: 'Calendar' },       component: () => import('@/pages/office/Office.vue') },
      { path: 'report/dashboard',    meta: { title: '数据报表',   icon: 'TrendCharts' },    component: () => import('@/pages/report/Reports.vue') },

      { path: 'integ',               meta: { title: '集成对接',   icon: 'Connection' },     component: () => import('@/pages/integ/Integration.vue') },

      { path: 'system/dicts',        meta: { title: '字典管理',   icon: 'Document' },         component: () => import('@/pages/system/Dicts.vue') },
      { path: 'system/settings',     meta: { title: '系统设置',   icon: 'Setting' },          component: () => import('@/pages/system/SystemSettings.vue') },
      { path: 'system/configs',      meta: { title: '系统参数', icon: 'Tools' },        component: () => import('@/pages/system/Configs.vue') },
      { path: 'system/logs',         meta: { title: '日志中心',   icon: 'DocumentChecked' },  component: () => import('@/pages/system/Logs.vue') },
      { path: 'system/perms',        meta: { title: '权限点',     icon: 'Lock' },             component: () => import('@/pages/system/Permissions.vue') },
      { path: 'system/perm-audit',   meta: { title: '权限审计',   icon: 'Warning' },          component: () => import('@/pages/system/PermAudit.vue') },
    ],
  },
  {
    path: '/:pathMatch(.*)*',
    component: () => import('@/pages/NotFound.vue'),
    meta: { title: '页面不存在', public: true },
  },
]

const router = createRouter({
  history: createWebHistory(),
  routes,
})

// 记录已为哪个 token 拉过完整权限码（避免每次导航重复打 mePerms；换 token 重新登录会再拉）。
let permsLoadedFor = ''

router.beforeEach(async (to) => {
  NProgress.start()
  const auth = useAuthStore()
  if (to.meta.public) return true
  if (!auth.token) return { path: '/login', query: { redirect: to.fullPath } }

  // 登录响应里普通用户的 permissions 为空（admin 为 ['*']）。首次进入受保护路由时，
  // 拉取 mePerms() 补全完整权限码并缓存进 store，供菜单/按钮门控消费。
  // 失败不阻断（前端门控仅为体验，后端才是真正鉴权关口），仅退化为「最小可见菜单」。
  if (permsLoadedFor !== auth.token && !auth.hasPerm('*')) {
    permsLoadedFor = auth.token
    try {
      const me = await orgApi.mePerms()
      auth.setPerms(me.permissions ?? [])
    } catch {
      /* 静默：保持现有 perms，菜单按已知权限渲染 */
    }
  }
  return true
})

router.afterEach((to) => {
  NProgress.done()
  // 标题品牌名读 app store（item1）：随系统参数 sys.app.name 动态变化
  if (to.meta?.title) document.title = `${to.meta.title} · ${useAppStore().appName}`
})

export default router
