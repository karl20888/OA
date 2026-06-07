import http from './client'

// ─── 类型 ───

export interface FlowDefinition {
  id: string
  key: string
  name: string
  category?: string
  description?: string
  version: number
  deploymentId: string
  suspended?: boolean
}

export interface FlowDefinitionDetail extends FlowDefinition {
  bpmnXml?: string
}

export interface FlowTask {
  id: string
  name: string
  nodeKey: string
  processInstanceId: string
  processKey: string
  processName: string
  processCategory?: string
  businessKey?: string
  assignee?: string
  owner?: string
  createTime: string
  dueDate?: string
  formKey?: string
  priority?: number
  variables?: Record<string, any>
  finished: boolean
}

export interface FlowInstance {
  id: string
  processKey: string
  processName: string
  businessKey?: string
  startTime: string
  endTime?: string
  status: 'running' | 'completed' | 'terminated'
  currentNode?: string | null   // 进行中实例的当前步骤节点名（已结束为 null）
}

export interface FlowInstanceDetail extends FlowInstance {
  processDefinitionId: string
  processVersion: number
  startUserId?: string
  durationInMillis?: number
  variables: Record<string, any>
  currentTasks: FlowTask[]
  currentNodeKeys: string[]
  deleteReason?: string
}

export interface HistoryEntry {
  activityId: string
  activityName?: string
  activityType: string
  assignee?: string
  startTime: string
  endTime?: string
  durationInMillis?: number
  taskId?: string
}

// 审批意见（契约 C1，Java 透传）
export interface FlowComment {
  taskId?: string
  type: string
  userId?: string
  time: string
  message: string
}

// 抄送（契约 C3，Rust 本地业务）
export interface FlowCc {
  id: number
  instanceId: string
  processKey: string
  title: string
  fromUserId?: number | null
  readAt?: string | null
  createdAt: string
}

export interface PageResp<T> {
  total: number
  page: number
  pageSize: number
  items: T[]
}

export interface TaskQuery {
  assignee?: string
  candidateUser?: string
  processKey?: string
  businessKey?: string
  processInstanceId?: string
  keyword?: string
  applicantId?: number
  includeFinished?: boolean
  page?: number
  pageSize?: number
}

export interface InstanceQuery {
  applicantId?: number
  processKey?: string
  businessKey?: string
  status?: 'running' | 'completed' | 'terminated' | 'all'
  keyword?: string
  page?: number
  pageSize?: number
}

export interface StartInstanceRequest {
  processKey: string
  businessKey?: string
  variables?: Record<string, any>
  formData?: Record<string, any>
  /** @deprecated 方案A 移除发起时抄送，节点办结时由 Java 写 flow_cc；保留类型仅向后兼容。 */
  ccUserIds?: number[]
  /** @deprecated 方案A 移除发起时抄送，节点办结时由 Java 写 flow_cc；保留类型仅向后兼容。 */
  ccRoleCodes?: string[]
}

export interface CompleteTaskRequest {
  outcome?: string
  comment?: string
  variables?: Record<string, any>
}

// ─── API ───

export const flowApi = {
  // 定义
  listDefinitions(category?: string, keyword?: string) {
    return http.get<any, FlowDefinition[]>('/flow/definitions', {
      params: { category, keyword },
    })
  },
  getDefinition(key: string, opts?: { silent?: boolean }) {
    return http.get<any, FlowDefinitionDetail>(`/flow/definitions/${encodeURIComponent(key)}`, opts)
  },
  deploy(name: string, category: string, bpmnXml: string) {
    return http.post<any, any>('/flow/definitions/deploy', { name, category, bpmnXml })
  },

  // 实例
  startInstance(req: StartInstanceRequest) {
    return http.post<any, FlowInstanceDetail>('/flow/instances', req)
  },
  getInstance(id: string) {
    return http.get<any, FlowInstanceDetail>(`/flow/instances/${encodeURIComponent(id)}`)
  },
  instanceHistory(id: string) {
    return http.get<any, HistoryEntry[]>(`/flow/instances/${encodeURIComponent(id)}/history`)
  },
  /** 审批意见（契约 C1，Rust 透传 Java）。 */
  instanceComments(id: string) {
    return http.get<any, FlowComment[]>(`/flow/instances/${encodeURIComponent(id)}/comments`)
  },
  searchInstances(q: InstanceQuery) {
    return http.post<any, PageResp<FlowInstance>>('/flow/instances/search', q)
  },
  withdraw(id: string, reason?: string) {
    return http.post<any, any>(`/flow/instances/${encodeURIComponent(id)}/withdraw`, { reason })
  },
  terminate(id: string, reason?: string) {
    return http.post<any, any>(`/flow/instances/${encodeURIComponent(id)}/terminate`, { reason })
  },

  // 任务
  searchTasks(q: TaskQuery) {
    return http.post<any, PageResp<FlowTask>>('/flow/tasks/search', q)
  },
  /** 我的待办（后端自动注入 candidateUser=me）。 */
  todo(q: Omit<TaskQuery, 'assignee' | 'candidateUser'> = {}) {
    return http.post<any, PageResp<FlowTask>>('/flow/tasks/todo', q)
  },
  approve(id: string, comment?: string, variables?: Record<string, any>) {
    return http.post<any, any>(`/flow/tasks/${encodeURIComponent(id)}/approve`,
      { outcome: 'approve', comment, variables } as CompleteTaskRequest)
  },
  reject(id: string, comment?: string) {
    return http.post<any, any>(`/flow/tasks/${encodeURIComponent(id)}/reject`, { comment })
  },
  transfer(id: string, toUserId: string, comment?: string) {
    return http.post<any, any>(`/flow/tasks/${encodeURIComponent(id)}/transfer`, { toUserId, comment })
  },
  claim(id: string, userId?: string) {
    return http.post<any, any>(`/flow/tasks/${encodeURIComponent(id)}/claim`, { userId })
  },
  countersign(id: string, userIds: string[], comment?: string) {
    return http.post<any, any>(`/flow/tasks/${encodeURIComponent(id)}/countersign`, { userIds, comment })
  },
  returnTo(id: string, targetActivityId: string, comment?: string) {
    return http.post<any, any>(`/flow/tasks/${encodeURIComponent(id)}/return`,
      { targetActivityId, comment })
  },
}

// ─── 委托 ───

export interface Delegate {
  id: number
  fromUserId: number
  toUserId:   number
  processKey?: string
  startAt:    string
  endAt:      string
  reason?:    string
  status:     number
  createdAt:  string
  updatedAt:  string
}

export interface CreateDelegate {
  toUserId:    number
  processKey?: string
  startAt:     string
  endAt:       string
  reason?:     string
}

export const delegateApi = {
  list(scope: 'mine' | 'to-me' | 'all' = 'mine') {
    return http.get<any, Delegate[]>('/flow/delegates', { params: { scope } })
  },
  create(req: CreateDelegate) {
    return http.post<any, number>('/flow/delegates', req)
  },
  update(id: number, patch: Partial<CreateDelegate> & { status?: number }) {
    return http.put<any, boolean>(`/flow/delegates/${id}`, patch)
  },
  remove(id: number) {
    return http.delete<any, boolean>(`/flow/delegates/${id}`)
  },
}

// ─── Outbox 查看 ───

export interface OutboxEvent {
  id: number
  routingKey: string
  payload: string
  status: number
  retries: number
  lastError?: string
  createdAt: string
  consumedAt?: string
}

export const flowEventsApi = {
  recent(routingKey?: string, status?: number, limit = 50) {
    return http.get<any, OutboxEvent[]>('/internal/flow-events/recent', {
      params: { routingKey, status, limit },
    })
  },
}

// ─── 流程定义草稿（flow_definition_draft）───

export interface FlowDraftSummary {
  id: number
  processKey: string
  name: string
  category: string
  status: number   // 0 草稿 / 1 已发布
  versionHint: number
  remark?: string
  createdBy?: number
  createdAt: string
  updatedAt: string
}

export interface FlowDraft extends FlowDraftSummary {
  bpmnXml: string
  formSchemaJson?: string
  /** 向导模型 JSON 字符串（FlowWizardModel 序列化）；高级模式存空。与后端 flow_definition_draft.wizard_model 对齐。 */
  wizardModel?: string
}

export interface CreateDraft {
  processKey: string
  name: string
  category?: string
  bpmnXml: string
  formSchemaJson?: string
  remark?: string
  /** 向导模型 JSON 字符串（JSON.stringify(FlowWizardModel)）；向导模式必传，高级模式可省。 */
  wizardModel?: string
}

export interface UpdateDraft {
  name?: string
  category?: string
  bpmnXml?: string
  formSchemaJson?: string
  remark?: string
  /** 向导模型 JSON 字符串；置空字符串表示清除（转为高级模式）。 */
  wizardModel?: string
}

export const draftApi = {
  list(processKey?: string, status?: number) {
    return http.get<any, FlowDraftSummary[]>('/flow/drafts', { params: { processKey, status } })
  },
  get(id: number)            { return http.get<any, FlowDraft>(`/flow/drafts/${id}`) },
  create(req: CreateDraft)   { return http.post<any, number>('/flow/drafts', req) },
  update(id: number, p: UpdateDraft) { return http.put<any, boolean>(`/flow/drafts/${id}`, p) },
  remove(id: number)         { return http.delete<any, boolean>(`/flow/drafts/${id}`) },
  publish(id: number, saveFormSchema = false, formKey?: string) {
    return http.post<any, any>(`/flow/drafts/${id}/publish`, { saveFormSchema, formKey })
  },
}

// ─── 表单 Schema（flow_form_schema）───

export interface FormSchema {
  id: number
  formKey: string
  verNo: number
  schemaJson: string
  isActive: number
  remark?: string
  createdAt: string
  updatedAt: string
}

export const formSchemaApi = {
  list(formKey?: string)     { return http.get<any, FormSchema[]>('/flow/forms', { params: { formKey } }) },
  get(id: number)            { return http.get<any, FormSchema>(`/flow/forms/${id}`) },
  active(formKey: string, opts?: { silent?: boolean }) { return http.get<any, FormSchema>(`/flow/forms/active/${encodeURIComponent(formKey)}`, opts) },
  create(formKey: string, schemaJson: string, remark?: string) {
    return http.post<any, number>('/flow/forms', { formKey, schemaJson, remark })
  },
  update(id: number, patch: { schemaJson?: string; remark?: string; isActive?: number }) {
    return http.put<any, boolean>(`/flow/forms/${id}`, patch)
  },
  remove(id: number) {
    return http.delete<any, boolean>(`/flow/forms/${id}`)
  },
}

// ─── 抄送 flow_cc（契约 C3，Rust 本地业务，不进 Flowable）───

export const ccApi = {
  /** 抄送列表；status=unread 仅未读，all 全部。 */
  ccList(status: 'unread' | 'all' = 'unread') {
    return http.get<any, FlowCc[]>('/flow/cc', { params: { status } })
  },
  /** 标记某条抄送为已读（仅能标记自己的）。 */
  ccRead(id: number) {
    return http.post<any, { ok: boolean }>(`/flow/cc/${id}/read`)
  },
  /** 未读抄送数（用于角标）。 */
  ccUnreadCount(opts?: { silent?: boolean }) {
    return http.get<any, { count: number }>('/flow/cc/unread-count', opts)
  },
}
