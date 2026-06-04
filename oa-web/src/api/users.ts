import http from './client'

export interface UserDTO {
  id: string
  username: string
  nickname: string
  realName?: string | null
  gender?: number | null
  avatarUrl?: string | null
  mobile?: string | null
  email?: string | null
  empNo?: string | null
  companyId?: string | null
  deptId?: string | null
  deptName?: string | null
  positionName?: string | null
  status: number     // 0 禁用 1 启用 2 离职
  isAdmin: boolean
  expireDate?: string | null
  lastLoginAt?: string | null
  lastLoginIp?: string | null
  createdAt: string
  updatedAt: string
  roles: string[]
  positionIds?: string[]
}

export interface UserListQuery {
  keyword?: string
  status?: number
  deptId?: number
  pageNo?: number
  pageSize?: number
}

export interface PageResult<T> {
  pageNo: number
  pageSize: number
  total: number
  records: T[]
}

export interface UserCreateReq {
  username: string
  password: string
  nickname: string
  realName?: string
  mobile?: string
  email?: string
  empNo?: string
  deptId?: number
  deptName?: string
  positionName?: string
  positionIds?: number[]
  gender?: number
  expireDate?: string
  remark?: string
  roleCodes?: string[]
}

export interface UserUpdateReq {
  nickname?: string
  realName?: string
  mobile?: string
  email?: string
  empNo?: string
  deptId?: number
  deptName?: string
  positionName?: string
  positionIds?: number[]
  gender?: number
  expireDate?: string
  remark?: string
  roleCodes?: string[]
}

export const userApi = {
  list(q: UserListQuery = {}) {
    return http.get<any, PageResult<UserDTO>>('/users', { params: q })
  },
  get(id: string) {
    return http.get<any, UserDTO>(`/users/${id}`)
  },
  create(req: UserCreateReq) {
    return http.post<any, UserDTO>('/users', req)
  },
  update(id: string, req: UserUpdateReq) {
    return http.put<any, UserDTO>(`/users/${id}`, req)
  },
  remove(id: string) {
    return http.delete<any, { ok: boolean }>(`/users/${id}`)
  },
  enable(id: string) {
    return http.post<any, { ok: boolean }>(`/users/${id}/enable`)
  },
  disable(id: string) {
    return http.post<any, { ok: boolean }>(`/users/${id}/disable`)
  },
  resetPassword(id: string, newPassword: string) {
    return http.post<any, { ok: boolean }>(`/users/${id}/reset-password`, { newPassword })
  },
}
