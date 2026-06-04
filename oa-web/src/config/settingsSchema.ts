// 【系统设置】友好配置 schema：把 sys.* 参数编排成「分组 → 控件」，全程不露参数键。
// 设置页 SystemSettings.vue 与初始化向导 InitWizard.vue 共用控件口径与转换 helper。

export type ControlType =
  | 'text' | 'number' | 'switch' | 'image' | 'timerange' | 'timezone' | 'locales'

export interface SettingField {
  key: string // sys.* 参数键（仅内部用，不展示给用户）
  label: string // 友好标签
  desc?: string // 灰色小字说明
  control: ControlType
  default: string // 缺失时的回填默认值（字符串）
  imageShape?: 'square' | 'wide' // control=image 时预览形状
  min?: number
  max?: number // control=number 时范围
}

export interface SettingGroup {
  key: string
  title: string
  icon: string // 全局注册的 Element Plus 图标名
  desc?: string
  fields: SettingField[]
}

export const SETTINGS_SCHEMA: SettingGroup[] = [
  {
    key: 'brand', title: '品牌形象', icon: 'Picture', desc: '系统名 / Logo / 背景 / 版权',
    fields: [
      { key: 'sys.app.name', label: '系统名称', desc: '门户与登录页标题', control: 'text', default: '天行 OA' },
      { key: 'sys.brand.logo', label: '企业 Logo', desc: '侧边栏与登录页展示，留空用内置图标', control: 'image', default: '', imageShape: 'square' },
      { key: 'sys.brand.loginBg', label: '登录页背景', desc: '留空用默认极光背景', control: 'image', default: '', imageShape: 'wide' },
      { key: 'sys.brand.copyright', label: '版权信息', desc: '页脚 / 登录页展示', control: 'text', default: '' },
    ],
  },
  {
    key: 'office', title: '办公规则', icon: 'Clock', desc: '办公时段 / 时区',
    fields: [
      { key: 'sys.office.time', label: '办公时间', desc: '标准上下班时段', control: 'timerange', default: '09:00-18:00' },
      { key: 'sys.office.timezone', label: '时区', desc: '影响时间显示与提醒', control: 'timezone', default: 'Asia/Shanghai' },
    ],
  },
  {
    key: 'security', title: '安全策略', icon: 'Lock', desc: '登录验证码 / 密码复杂度',
    fields: [
      { key: 'sys.login.captcha', label: '登录验证码', desc: '开启后登录需输入验证码', control: 'switch', default: '0' },
      { key: 'sys.password.minLen', label: '密码最小长度', desc: '新建 / 改密时校验', control: 'number', default: '8', min: 4, max: 64 },
      { key: 'sys.password.requireUpper', label: '密码需含大写字母', control: 'switch', default: '0' },
      { key: 'sys.password.requireLower', label: '密码需含小写字母', control: 'switch', default: '0' },
      { key: 'sys.password.requireDigit', label: '密码需含数字', control: 'switch', default: '1' },
      { key: 'sys.password.requireSpecial', label: '密码需含特殊字符', control: 'switch', default: '0' },
    ],
  },
  {
    key: 'i18n', title: '区域语言', icon: 'Place', desc: '可用语言包',
    fields: [
      { key: 'sys.i18n.locales', label: '语言包', desc: '可用界面语言（多选）', control: 'locales', default: 'zh-CN' },
    ],
  },
]

export const TIMEZONE_OPTIONS = [
  { label: 'Asia/Shanghai（北京时间 UTC+8）', value: 'Asia/Shanghai' },
  { label: 'Asia/Hong_Kong（UTC+8）', value: 'Asia/Hong_Kong' },
  { label: 'Asia/Tokyo（UTC+9）', value: 'Asia/Tokyo' },
  { label: 'Asia/Singapore（UTC+8）', value: 'Asia/Singapore' },
  { label: 'UTC（协调世界时）', value: 'UTC' },
  { label: 'America/New_York（美东）', value: 'America/New_York' },
  { label: 'Europe/London（伦敦）', value: 'Europe/London' },
]

export const LOCALE_OPTIONS = [
  { label: '简体中文', value: 'zh-CN' },
  { label: '繁體中文', value: 'zh-TW' },
  { label: 'English', value: 'en' },
  { label: '日本語', value: 'ja' },
]

/** '09:00-18:00' → ['09:00','18:00']；非法返回 null（picker 显示空）。 */
export function parseTimeRange(s: string): [string, string] | null {
  const m = (s || '').split('-')
  if (m.length === 2 && /^\d{1,2}:\d{2}$/.test(m[0]) && /^\d{1,2}:\d{2}$/.test(m[1])) {
    return [m[0], m[1]]
  }
  return null
}

/** ['09:00','18:00'] → '09:00-18:00'；空返回 ''。 */
export function joinTimeRange(v: [string, string] | null | undefined): string {
  if (!v || !v[0] || !v[1]) return ''
  return `${v[0]}-${v[1]}`
}

/** 'zh-CN,en' → ['zh-CN','en']。 */
export function splitCsv(s: string): string[] {
  return (s || '').split(',').map((x) => x.trim()).filter(Boolean)
}

/** schema 内全部参数键（扁平）。 */
export function allSettingKeys(): string[] {
  return SETTINGS_SCHEMA.flatMap((g) => g.fields.map((f) => f.key))
}
