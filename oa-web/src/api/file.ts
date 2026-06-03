import http from './client'

// 通用附件（item28 文件存储对接）。后端 /api/v1/files：上传(multipart)/列表/下载/删除。
export interface Attachment {
  id: number
  bizType: string
  bizId?: string | null
  fileName: string
  mime?: string | null
  size: number
  storageKind: string
  uploadedBy: number
  createdAt: string
}

export interface UploadResult {
  id: number
  fileName: string
  size: number
  mime?: string | null
  downloadUrl: string
}

export const fileApi = {
  // 上传：FormData(file) + query bizType/bizId。bizId 可后补（先传文件拿 id，再回填业务行）。
  upload(file: File, bizType: string, bizId?: string) {
    const fd = new FormData()
    fd.append('file', file)
    return http.post<any, UploadResult>('/files', fd, {
      params: { bizType, bizId },
      headers: { 'Content-Type': 'multipart/form-data' },
    })
  },
  list(bizType: string, bizId?: string) {
    return http.get<any, Attachment[]>('/files', { params: { bizType, bizId } })
  },
  remove(id: number) {
    return http.delete<any, { deleted: boolean }>(`/files/${id}`)
  },
  // 下载需带 Bearer，普通 <a href> 不会携带头，故用 fetch+blob 触发保存。
  async download(id: number, fileName?: string) {
    const token = localStorage.getItem('oa.token')
    const resp = await fetch(`/api/v1/files/${id}/download`, {
      headers: token ? { Authorization: `Bearer ${token}` } : {},
    })
    if (!resp.ok) throw new Error('下载失败')
    const blob = await resp.blob()
    const url = URL.createObjectURL(blob)
    const a = document.createElement('a')
    a.href = url
    a.download = fileName || `attachment-${id}`
    a.click()
    URL.revokeObjectURL(url)
  },
}
