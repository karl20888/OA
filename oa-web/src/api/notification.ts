import http from './client'
import type { PageResult } from './users'

export type NotificationType = 'flow' | 'announce' | 'system' | 'todo' | string

export interface Notification {
  id: string
  type: NotificationType
  title: string
  content?: string | null
  link?: string | null       // 站内路由路径，如 /flow/my-records
  isRead: boolean
  isPinned?: boolean
  readAt?: string | null
  createdAt: string
}

export interface NotificationQuery {
  unreadOnly?: boolean
  type?: string             // 按类型筛选（flow/announce/system/todo）
  pageNo?: number
  pageSize?: number
}

export const notificationApi = {
  list(q: NotificationQuery = {}) {
    return http.get<any, PageResult<Notification>>('/system/notifications', { params: q })
  },
  // silent：轮询失败不弹 ElMessage，避免后端未就绪时满屏报错
  unreadCount() {
    return http.get<any, { count: number }>('/system/notifications/unread-count', { silent: true })
  },
  // SSE 实时未读推送端点。EventSource 不能带 Authorization 头，故用 ?token= 鉴权（与大屏 stats 同）。
  // 返回完整 URL（含 /api/v1 前缀，绕过 axios），由 EventSource 直连、经 Vite/Nginx 反代到后端。
  streamUrl() {
    const token = localStorage.getItem('oa.token') || ''
    return `/api/v1/system/notifications/stream?token=${encodeURIComponent(token)}`
  },
  markRead(id: string) {
    return http.post<any, { ok: boolean }>(`/system/notifications/${id}/read`)
  },
  markAllRead() {
    return http.post<any, { ok: boolean; updated: number }>('/system/notifications/read-all')
  },
  pin(id: string) {
    return http.post<any, { ok: boolean }>(`/system/notifications/${id}/pin`)
  },
  unpin(id: string) {
    return http.post<any, { ok: boolean }>(`/system/notifications/${id}/unpin`)
  },
}
