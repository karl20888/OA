/**
 * 流程相关的「技术 key → 中文名」集中映射。
 *
 * 面向普通用户的产品里，列表/详情不应暴露 processKey（如 leave）、
 * 表单字段英文键（如 days/reason）这类技术黑话。此处统一把它们翻成中文，
 * 供 MyRecords / Detail / ApprovalDrawer 等页面复用。未命中时回退原 key。
 */

// 流程标识 → 中文流程名（取自预置 BPMN 的 process name）
const PROCESS_NAMES: Record<string, string> = {
  budget: '预算申请',
  'business-trip': '出差申请',
  'cert-borrow': '证照借用',
  'contract-approve': '合同审批',
  'cross-dept-coop': '跨部门协作',
  'customer-contact': '客户对接',
  'doc-filing': '资料报备',
  entry: '入职申请',
  expense: '费用报销',
  'expense-writeoff': '费用核销',
  invoice: '发票开具',
  leave: '请假申请',
  loan: '借款申请',
  'matter-filing': '事项报备',
  'meal-apply': '加班餐申请',
  'outgoing-doc': '对外发文',
  outing: '外出登记',
  overtime: '加班申请',
  payment: '付款申请',
  'project-launch': '项目立项',
  reception: '接待申请',
  'repair-apply': '维修申请',
  request: '通用请示',
  resignation: '离职申请',
  'seal-apply': '用印申请',
  'supply-apply': '用品申领',
  'task-assign': '任务分派',
  'vehicle-apply': '用车申请',
  'venue-apply': '场地申请',
  'weekly-report': '工作汇报',
}

// 表单字段英文键 → 中文标签（取自 flow_form 种子 schema）
const FIELD_LABELS: Record<string, string> = {
  // 通用
  reason: '事由',
  remark: '备注',
  title: '标题',
  amount: '金额(元)',
  startDate: '开始日期',
  endDate: '结束日期',
  destination: '目的地',
  // 请假
  leaveType: '请假类型',
  days: '请假天数',
  // 报销
  category: '费用类别',
  // 加班
  otDate: '加班日期',
  hours: '加班时长(小时)',
  // 出差
  abroad: '是否境外',
  // 用印
  sealType: '印章类型',
  fileName: '用印文件',
  copies: '用印份数',
  // 用车
  useDate: '用车日期',
  passengers: '乘车人数',
  // 入职
  candidateName: '入职人姓名',
  dept: '部门',
  position: '拟任岗位',
  entryDate: '入职日期',
  // 离职
  lastDate: '离职日期',
  handover: '工作交接说明',
  // 合同
  contractName: '合同名称',
  party: '对方主体',
  // 发文
  docType: '文种',
  content: '正文内容',
  // 用品
  itemName: '用品名称',
  qty: '申领数量',
}

// 流程分类 code → 中文名（与向导/设计器分类下拉同源）
const CATEGORY_NAMES: Record<string, string> = {
  hr: '人事', fin: '财务', adm: '行政', biz: '业务', common: '通用',
}

/** 分类下拉选项（向导/设计器/列表共用，避免各处硬编码漂移）。 */
export const CATEGORY_OPTIONS: { label: string; value: string }[] =
  Object.entries(CATEGORY_NAMES).map(([value, label]) => ({ label, value }))

/** 流程标识 → 中文流程名；未知则原样返回。 */
export function processName(key?: string | null): string {
  if (!key) return '—'
  return PROCESS_NAMES[key] || key
}

/** 表单字段键 → 中文标签；未知则原样返回。 */
export function fieldLabel(key?: string | null): string {
  if (!key) return ''
  return FIELD_LABELS[key] || key
}

/**
 * 流程分类 code → 中文名；空或脏数据兜底「未分类」。
 * Flowable 未显式设 category 时会回落 targetNamespace（形如 http://.../processes），
 * 含 ':' 或 '/' 即判定为脏数据，不直接示人。
 */
export function categoryLabel(code?: string | null): string {
  if (!code) return '未分类'
  const c = String(code).trim()
  if (!c || /[/:]/.test(c)) return '未分类'
  return CATEGORY_NAMES[c] || c
}
