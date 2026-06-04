import http from './client'

// ─── 字典类型 ───
export interface DictRow {
  id: number
  dictCode: string
  dictName: string
  status: number // 1 启用 / 0 停用
  remark?: string | null
  createdAt: string
  updatedAt: string
}
export interface DictCreateReq {
  dictCode: string
  dictName: string
  status?: number
  remark?: string
}
export interface DictUpdateReq {
  dictName?: string
  status?: number
  remark?: string
}

// ─── 字典明细项 ───
export interface DictItemRow {
  id: number
  dictCode: string
  itemLabel: string
  itemValue: string
  sortNo: number
  status: number // 1 启用 / 0 停用
  remark?: string | null
  createdAt: string
  updatedAt: string
}
export interface DictItemCreateReq {
  itemLabel: string
  itemValue: string
  sortNo?: number
  status?: number
  remark?: string
}
export interface DictItemUpdateReq {
  itemLabel?: string
  itemValue?: string
  sortNo?: number
  status?: number
  remark?: string
}

// ─── 系统参数 ───
export interface ConfigRow {
  id: number
  configKey: string
  configValue: string
  configName: string
  remark?: string | null
  createdAt: string
  updatedAt: string
}
export interface ConfigCreateReq {
  configKey: string
  configName: string
  configValue?: string
  remark?: string
}
export interface ConfigUpdateReq {
  configName?: string
  configValue?: string
  remark?: string
}

// ─── 操作日志 ───
export interface LogOpRow {
  id: number
  traceId?: string | null
  userId?: number | null
  username?: string | null
  module?: string | null
  action?: string | null
  bizType?: string | null
  bizId?: string | null
  method?: string | null
  url?: string | null
  ip?: string | null
  ua?: string | null
  param?: string | null
  result: number // 0 失败 / 1 成功
  statusCode?: number | null
  errMsg?: string | null
  costMs?: number | null
  opAt: string
}
export interface LogSearchReq {
  operator?: string
  module?: string
  keyword?: string
  startAt?: string
  endAt?: string
  pageNo?: number
  pageSize?: number
}
export interface LogPageResult {
  pageNo: number
  pageSize: number
  total: number
  records: LogOpRow[]
}

export const systemApi = {
  // 字典类型
  listDicts(params: { keyword?: string; status?: number } = {}) {
    return http.get<any, DictRow[]>('/system/dicts', { params })
  },
  createDict(req: DictCreateReq) {
    return http.post<any, DictRow>('/system/dicts', req)
  },
  updateDict(id: number, req: DictUpdateReq) {
    return http.put<any, DictRow>(`/system/dicts/${id}`, req)
  },
  removeDict(id: number) {
    return http.delete<any, { ok: boolean }>(`/system/dicts/${id}`)
  },

  // 字典明细项
  listDictItems(code: string) {
    return http.get<any, DictItemRow[]>(`/system/dicts/${code}/items`)
  },
  createDictItem(code: string, req: DictItemCreateReq) {
    return http.post<any, DictItemRow>(`/system/dicts/${code}/items`, req)
  },
  updateDictItem(id: number, req: DictItemUpdateReq) {
    return http.put<any, DictItemRow>(`/system/dict-items/${id}`, req)
  },
  removeDictItem(id: number) {
    return http.delete<any, { ok: boolean }>(`/system/dict-items/${id}`)
  },

  // 系统参数
  listConfigs(params: { keyword?: string } = {}) {
    return http.get<any, ConfigRow[]>('/system/configs', { params })
  },
  createConfig(req: ConfigCreateReq) {
    return http.post<any, ConfigRow>('/system/configs', req)
  },
  updateConfig(id: number, req: ConfigUpdateReq) {
    return http.put<any, ConfigRow>(`/system/configs/${id}`, req)
  },
  removeConfig(id: number) {
    return http.delete<any, { ok: boolean }>(`/system/configs/${id}`)
  },

  // 操作日志
  searchLogs(req: LogSearchReq) {
    return http.post<any, LogPageResult>('/system/logs/search', req)
  },

  // ── 基础参数配置（item1）──
  // 品牌配置（公开，登录页可不带 token 调）
  getBranding() {
    return http.get<any, Record<string, string>>('/system/branding', { silent: true })
  },
  // 密码复杂度策略（P1-B，登录可读）：供改密/新建表单 placeholder 与校验
  getPasswordPolicy() {
    return http.get<any, PasswordPolicy>('/system/password-policy')
  },
  batchConfigs(items: { configKey: string; configValue: string }[]) {
    return http.put<any, { updated: number }>('/system/configs/batch', { items })
  },
  initBrand() {
    return http.post<any, { reset: number }>('/system/configs/init-brand')
  },
  listHolidays() {
    return http.get<any, Holiday[]>('/system/holidays')
  },
  createHoliday(req: { holidayDate: string; name: string; kind?: string }) {
    return http.post<any, { id: number }>('/system/holidays', req)
  },
  removeHoliday(id: number) {
    return http.delete<any, { ok: boolean }>(`/system/holidays/${id}`)
  },
}

export interface Holiday {
  id: number
  holidayDate: string
  name: string
  kind: string
  createdAt: string
}

// 密码复杂度策略（P1-B）：与后端 GET /system/password-policy 对齐
export interface PasswordPolicy {
  minLen: number
  requireUpper: boolean
  requireLower: boolean
  requireDigit: boolean
  requireSpecial: boolean
  describe: string
}
