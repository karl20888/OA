import http from './client'

export interface IntegApp {
  id: number
  appKey: string
  appSecret: string
  name: string
  status: string
  callCount: number
  remark?: string | null
  createdAt: string
}

export interface Webhook {
  id: number
  name: string
  url: string
  event: string
  enabled: number
  createdAt: string
}

export interface NotifyLog {
  id: number
  channel: string
  target: string
  title?: string | null
  content?: string | null
  status: string
  createdAt: string
}

export interface SsoBinding {
  id: number
  provider: string
  externalId: string
  userId: number
  userName?: string | null
  createdAt: string
}

export const NOTIFY_CHANNEL: Record<string, string> = {
  sms: '短信',
  email: '邮件',
  wecom: '企业微信',
  dingtalk: '钉钉',
}

export const integApi = {
  apps() {
    return http.get<any, IntegApp[]>('/integ/apps')
  },
  createApp(name: string, remark?: string) {
    return http.post<any, { id: number; appKey: string; appSecret: string }>('/integ/apps', { name, remark })
  },
  removeApp(id: number) {
    return http.delete<any, { ok: boolean }>(`/integ/apps/${id}`)
  },
  verifySign(appKey: string, timestamp: string, sign: string) {
    return http.post<any, { verified: boolean; callCount: number }>('/integ/apps/verify-sign', { appKey, timestamp, sign })
  },
  webhooks() {
    return http.get<any, Webhook[]>('/integ/webhooks')
  },
  createWebhook(req: Partial<Webhook>) {
    return http.post<any, { id: number }>('/integ/webhooks', req)
  },
  toggleWebhook(id: number) {
    return http.put<any, { ok: boolean }>(`/integ/webhooks/${id}`)
  },
  removeWebhook(id: number) {
    return http.delete<any, { ok: boolean }>(`/integ/webhooks/${id}`)
  },
  notify(req: { channel: string; target: string; title?: string; content?: string }) {
    return http.post<any, { id: number; status: string }>('/integ/notify', req)
  },
  notifyLogs() {
    return http.get<any, NotifyLog[]>('/integ/notify-logs')
  },
  bindings() {
    return http.get<any, SsoBinding[]>('/integ/sso/bindings')
  },
  createBinding(req: Partial<SsoBinding>) {
    return http.post<any, { id: number }>('/integ/sso/bindings', req)
  },
  removeBinding(id: number) {
    return http.delete<any, { ok: boolean }>(`/integ/sso/bindings/${id}`)
  },
  resolveSso(provider: string, externalId: string) {
    return http.post<any, { userId: number; userName: string }>('/integ/sso/resolve', { provider, externalId })
  },
  stats() {
    return http.get<any, any>('/integ/stats')
  },
}
