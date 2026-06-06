import http from './client'

export interface ProfileDTO {
  id: string
  username: string
  nickname: string
  realName?: string | null
  mobile?: string | null
  email?: string | null
  gender?: number | null      // 0 未知 1 男 2 女
  avatarUrl?: string | null
  deptName?: string | null
  positionName?: string | null
  roles: string[]
  lastLoginAt?: string | null
  lastLoginIp?: string | null
  createdAt?: string
}

export interface ProfileUpdateReq {
  nickname?: string
  realName?: string
  mobile?: string
  email?: string
  gender?: number
  avatarUrl?: string
}

export interface ChangePasswordReq {
  oldPassword: string
  newPassword: string
}

/** 【旧版 v1】工作台单个可配置区块的布局项（顺序 + 显隐）。仅保留用于向后兼容迁移。 */
export interface WorkbenchBlockLayout {
  key: string
  visible: boolean
  order: number
}

/** 【v2】栅格上的一张卡片：i=唯一实例标识（v1 期 = type），type=卡片类型，x/y/w/h=12 列栅格坐标与跨度。 */
export interface WorkbenchCardLayout {
  i: string
  type: string
  x: number
  y: number
  w: number
  h: number
  /** 预留：卡片级配置（如趋势天数、列表行数）；v1 不消费。 */
  config?: Record<string, any>
}

/** 【v2】工作台栅格布局。version 用于将来演进；cards 即栅格条目集合。 */
export interface WorkbenchLayout {
  v: 2
  cards: WorkbenchCardLayout[]
}

export interface Preferences {
  theme: 'light' | 'dark' | 'auto'
  language: string
  sidebarCollapsed: boolean
  pageSize: number
  notifyEnabled: boolean
  /**
   * @deprecated 字体大小开关已从偏好设置下线：全站字号用绝对 px、且 body/#app 写死 font-size，
   * 改 <html> 根字号对画面无效（机制错配）。保留此字段仅为读取历史偏好不报错 / 日后正经重做时复用。
   */
  fontSize?: 'small' | 'normal' | 'large'
  /**
   * 工作台自定义布局。读取时可能是旧版一维数组（v1）或新版栅格对象（v2），
   * 由前端 useWorkbenchLayout.migrate() 统一规整为 v2；写入时一律 v2。
   */
  workbenchLayout?: WorkbenchBlockLayout[] | WorkbenchLayout
}

export const profileApi = {
  getProfile() {
    return http.get<any, ProfileDTO>('/auth/profile')
  },
  updateProfile(req: ProfileUpdateReq) {
    return http.put<any, ProfileDTO>('/auth/profile', req)
  },
  changePassword(req: ChangePasswordReq) {
    return http.post<any, { ok: boolean }>('/auth/change-password', req)
  },
  getPreferences() {
    return http.get<any, Preferences>('/auth/preferences')
  },
  updatePreferences(req: Partial<Preferences>) {
    return http.put<any, Preferences>('/auth/preferences', req)
  },
}
