import http from './client'

export interface UserInfo {
  id: string
  username: string
  nickname: string
  avatarUrl: string | null
  roles: string[]
  permissions: string[]
}

export interface LoginResponse {
  accessToken: string
  refreshToken: string
  expiresIn: number
  user: UserInfo
}

export interface CaptchaResponse {
  enabled: boolean
  token?: string
  svg?: string
}

export const authApi = {
  login(username: string, password: string, captcha?: string, captchaToken?: string) {
    return http.post<any, LoginResponse>('/auth/login', { username, password, captcha, captchaToken })
  },
  /** 获取登录验证码（公开）：enabled=false 表示系统未开启验证码。 */
  getCaptcha() {
    return http.get<any, CaptchaResponse>('/auth/captcha')
  },
  me() {
    return http.get<any, { userId: string; username: string }>('/auth/me')
  },
}

// flowApi 移到 @/api/flow.ts
