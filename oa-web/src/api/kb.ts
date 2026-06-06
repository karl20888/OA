import http from './client'

// P3-B 知识库：分类树 + 文档（文档引用 sys_attachment 的 fileId 下载）。
// 后端路由 nest 于 /system 之下、路由名 /kb/...，故全路径前缀 /system/kb。
// 写端点经 system.config.edit 守卫；读端点要求登录。DTO 字段 camelCase。

export interface KbCategoryDTO {
  id: string
  name: string
  parentId?: string | null
  sortNo: number
  createdAt: string
}

export interface KbDocumentDTO {
  id: string
  title: string
  categoryId?: string | null
  fileId?: string | null
  summary?: string | null
  uploaderId?: string | null
  uploaderName?: string | null
  visibleScope: string
  downloadPerm: string
  createdAt: string
}

export interface CategoryReq {
  name: string
  parentId?: number | null
  sortNo?: number | null
}

export interface DocCreateReq {
  title: string
  categoryId?: number | null
  fileId?: number | null
  summary?: string | null
  visibleScope?: string | null
  downloadPerm?: string | null
}

export const kbApi = {
  // ── 分类 ──
  listCategories() {
    return http.get<any, KbCategoryDTO[]>('/system/kb/categories')
  },
  createCategory(req: CategoryReq) {
    return http.post<any, KbCategoryDTO>('/system/kb/categories', req)
  },
  updateCategory(id: string | number, req: CategoryReq) {
    return http.put<any, KbCategoryDTO>(`/system/kb/categories/${id}`, req)
  },
  removeCategory(id: string | number) {
    return http.delete<any, { ok: boolean }>(`/system/kb/categories/${id}`)
  },

  // ── 文档 ──
  listDocuments(params: { categoryId?: number; keyword?: string } = {}) {
    return http.get<any, KbDocumentDTO[]>('/system/kb/documents', { params })
  },
  getDocument(id: string | number) {
    return http.get<any, KbDocumentDTO>(`/system/kb/documents/${id}`)
  },
  createDocument(req: DocCreateReq) {
    return http.post<any, KbDocumentDTO>('/system/kb/documents', req)
  },
  removeDocument(id: string | number) {
    return http.delete<any, { ok: boolean }>(`/system/kb/documents/${id}`)
  },
  // 下载：返回文档元信息（含 fileId），前端据 fileId 拼 /files 下载链接。
  download(id: string | number) {
    return http.get<any, KbDocumentDTO>(`/system/kb/documents/${id}/download`)
  },
}

// 可见范围 / 下载权限文案
export const KB_VISIBLE_SCOPE: Record<string, string> = {
  all: '全员可见',
  login: '登录可见',
}
export const KB_DOWNLOAD_PERM: Record<string, string> = {
  all: '全员可下载',
  login: '登录可下载',
}
