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

export interface Preferences {
  theme: 'light' | 'dark' | 'auto'
  language: string
  sidebarCollapsed: boolean
  pageSize: number
  notifyEnabled: boolean
  fontSize?: 'small' | 'normal' | 'large'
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
