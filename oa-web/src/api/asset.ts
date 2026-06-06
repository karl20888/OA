import http from './client'

export interface AssetCategory {
  id: number
  parentId: number
  name: string
  code: string
  isLowvalue: number
  sortNo: number
}

export interface Asset {
  id: number
  assetNo: string
  name: string
  categoryId?: number | null
  categoryName?: string | null
  spec?: string | null
  brand?: string | null
  model?: string | null
  sn?: string | null
  vendor?: string | null
  purchaseDate?: string | null
  price?: number | null
  companyId?: number | null
  deptId?: number | null
  deptName?: string | null
  userId?: number | null
  userName?: string | null
  location?: string | null
  status: string
  warrantyUntil?: string | null
  nextMaintainAt?: string | null
  usefulLifeYears?: number | null
  remark?: string | null
  createdAt: string
  updatedAt: string
}

export interface AssetSearchReq {
  keyword?: string
  status?: string
  categoryId?: number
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

export interface AssetTransfer {
  id: number
  assetId: number
  action: string
  fromDeptId?: number | null
  toDeptId?: number | null
  fromUserId?: number | null
  toUserId?: number | null
  remark?: string | null
  operatorId?: number | null
  actedAt: string
}

export interface TransferReq {
  action: string
  toDeptId?: number
  toDeptName?: string
  toUserId?: number
  toUserName?: string
  remark?: string
}

/** 资产状态中文 */
export const ASSET_STATUS: Record<string, string> = {
  idle: '闲置/入库',
  in_use: '在用',
  repair: '维修',
  borrowed: '借出',
  scrapped: '报废',
  lost: '丢失',
}

/** 流转行为中文 */
export const ASSET_ACTION: Record<string, string> = {
  claim: '领用',
  return: '归还',
  transfer: '调拨',
  borrow: '借用',
  repair: '送修',
  scrap: '报废',
}

export const assetApi = {
  categories() {
    return http.get<any, AssetCategory[]>('/asset/categories')
  },
  createCategory(req: Partial<AssetCategory>) {
    return http.post<any, { id: number }>('/asset/categories', req)
  },
  search(req: AssetSearchReq = {}) {
    return http.post<any, PageResult<Asset>>('/asset/assets/search', req)
  },
  get(id: number) {
    return http.get<any, Asset>(`/asset/assets/${id}`)
  },
  create(req: Partial<Asset>) {
    return http.post<any, { id: number }>('/asset/assets', req)
  },
  update(id: number, req: Partial<Asset>) {
    return http.put<any, { ok: boolean }>(`/asset/assets/${id}`, req)
  },
  remove(id: number) {
    return http.delete<any, { ok: boolean }>(`/asset/assets/${id}`)
  },
  transfer(id: number, req: TransferReq) {
    return http.post<any, { ok: boolean; status: string }>(`/asset/assets/${id}/transfer`, req)
  },
  timeline(id: number) {
    return http.get<any, AssetTransfer[]>(`/asset/assets/${id}/timeline`)
  },
  stats() {
    return http.get<any, any>('/asset/stats')
  },
  alerts() {
    return http.get<any, any>('/asset/alerts')
  },
}
