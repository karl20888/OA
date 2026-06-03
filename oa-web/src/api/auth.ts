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

export const authApi = {
  login(username: string, password: string) {
    return http.post<any, LoginResponse>('/auth/login', { username, password })
  },
  me() {
    return http.get<any, { userId: string; username: string }>('/auth/me')
  },
}

// flowApi 移到 @/api/flow.ts
