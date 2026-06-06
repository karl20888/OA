import http from './client'

export interface Outgoing {
  id: number
  docNo: string
  title: string
  category?: string | null
  urgency: string
  content?: string | null
  status: string
  drafterName?: string | null
  deptName?: string | null
  issuedDate?: string | null
  remark?: string | null
  createdAt: string
}

export interface Incoming {
  id: number
  docNo?: string | null
  title: string
  source?: string | null
  urgency: string
  receivedDate?: string | null
  handlerId?: number | null
  handlerName?: string | null
  status: string
  dueDate?: string | null
  supervisorName?: string | null
  progress?: number
  remark?: string | null
  createdAt: string
}

export interface PageResult<T> {
  pageNo: number
  pageSize: number
  total: number
  records: T[]
}

export const OUT_STATUS: Record<string, string> = {
  draft: '拟稿',
  reviewing: '核稿',
  issued: '已发',
  archived: '归档',
}

export const IN_STATUS: Record<string, string> = {
  registered: '已登记',
  handling: '办理中',
  done: '已办结',
  archived: '归档',
}

export const docApi = {
  searchOutgoing(req: any = {}) {
    return http.post<any, PageResult<Outgoing>>('/doc/outgoing/search', req)
  },
  createOutgoing(req: Partial<Outgoing>) {
    return http.post<any, { id: number; docNo: string }>('/doc/outgoing', req)
  },
  updateOutgoing(id: number, req: Partial<Outgoing>) {
    return http.put<any, { ok: boolean }>(`/doc/outgoing/${id}`, req)
  },
  issueOutgoing(id: number) {
    return http.post<any, { ok: boolean }>(`/doc/outgoing/${id}/issue`)
  },
  // 提交审批（高级流程节点）：台账状态置 reviewing；流程实例由前端用 flowApi.startInstance 发起
  submitOutgoing(id: number) {
    return http.post<any, { ok: boolean; status: string }>(`/doc/outgoing/${id}/submit`)
  },
  removeOutgoing(id: number) {
    return http.delete<any, { ok: boolean }>(`/doc/outgoing/${id}`)
  },
  incoming() {
    return http.get<any, Incoming[]>('/doc/incoming')
  },
  pendingIncoming() {
    return http.get<any, Incoming[]>('/doc/incoming/pending')
  },
  createIncoming(req: Partial<Incoming>) {
    return http.post<any, { id: number }>('/doc/incoming', req)
  },
  completeIncoming(id: number) {
    return http.post<any, { ok: boolean; status: string }>(`/doc/incoming/${id}/complete`)
  },
  removeIncoming(id: number) {
    return http.delete<any, { ok: boolean }>(`/doc/incoming/${id}`)
  },
  // 收文办理（item12）
  assignIncoming(id: number, req: { name?: string; opinion?: string }) {
    return http.post<any, { ok: boolean }>(`/doc/incoming/${id}/assign`, req)
  },
  reviewIncoming(id: number, req: { name?: string; opinion?: string }) {
    return http.post<any, { ok: boolean }>(`/doc/incoming/${id}/review`, req)
  },
  // ── 督办指派 / 进度 / 催办（P3-E3 / item7）──
  superviseIncoming(id: number, req: { supervisorName?: string; dueDate?: string }) {
    return http.post<any, { ok: boolean }>(`/doc/incoming/${id}/supervise`, req)
  },
  progressIncoming(id: number, progress: number) {
    return http.post<any, { ok: boolean }>(`/doc/incoming/${id}/progress`, { progress })
  },
  urgeIncoming(id: number) {
    return http.post<any, { ok: boolean }>(`/doc/incoming/${id}/urge`)
  },
  incomingFlowLog(id: number) {
    return http.get<any, DocFlowLog[]>(`/doc/incoming/${id}/flow-log`)
  },
  // 督办逾期（item14）
  overdueIncoming() {
    return http.get<any, { count: number; items: Incoming[] }>('/doc/incoming/overdue')
  },
  // 归档台账（item13）
  archiveSearch(q: { year?: string; category?: string; deptName?: string } = {}) {
    return http.get<any, Incoming[]>('/doc/archive/search', { params: q })
  },
  // 归档台账 CSV 导出（item13）：带 token 下载
  async exportArchive() {
    const token = localStorage.getItem('oa.token')
    const resp = await fetch('/api/v1/doc/archive/export', {
      headers: token ? { Authorization: `Bearer ${token}` } : {},
    })
    if (!resp.ok) throw new Error('导出失败')
    const blob = await resp.blob()
    const url = URL.createObjectURL(blob)
    const a = document.createElement('a')
    a.href = url
    a.download = 'doc-archive.csv'
    a.click()
    URL.revokeObjectURL(url)
  },
  stats() {
    return http.get<any, any>('/doc/stats')
  },
}

export interface DocFlowLog {
  id: number
  action: string
  operatorName?: string | null
  opinion?: string | null
  actedAt: string
}
export const DOC_FLOW_ACTION: Record<string, string> = {
  register: '登记',
  assign: '拟办',
  review: '批阅',
  circulate: '传阅',
  complete: '办结',
  archive: '归档',
}
