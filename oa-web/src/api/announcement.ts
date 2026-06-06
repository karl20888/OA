import http from './client'

// 公告分类后端值：与前端分类 radio 一一映射（group/hr/fin/adm/biz）。
export type AnnCategory = 'group' | 'hr' | 'fin' | 'adm' | 'biz' | string
// 可见范围：all=全体、dept=本部门。
export type AnnVisibleScope = 'all' | 'dept' | string

export interface AnnouncementDTO {
  id: string
  title: string
  content?: string | null
  category?: AnnCategory | null
  authorId?: string | null
  authorName?: string | null
  deptId?: string | null
  pinned: boolean
  publishAt?: string | null
  visibleScope: AnnVisibleScope
  status: number
  viewCount: number
  likeCount: number
  commentCount: number
  createdAt: string
  /** 仅详情接口（GET /:id）返回真实值；列表接口恒 false。 */
  myLiked: boolean
}

export interface AnnounceCommentDTO {
  id: string
  annId: string
  userId?: string | null
  userName?: string | null
  content: string
  createdAt: string
}

export interface AnnListQuery {
  category?: string
  keyword?: string
}

export interface AnnCreateReq {
  title: string
  content?: string | null
  category?: string | null
  pinned?: boolean
  publishAt?: string | null
  visibleScope?: string | null
}

export interface AnnUpdateReq {
  title?: string
  content?: string | null
  category?: string | null
  pinned?: boolean
  publishAt?: string | null
  visibleScope?: string | null
}

// 后端公告路由挂在 /system 前缀下（见 oa-system announce.rs）；client baseURL=/api/v1。
export const announceApi = {
  // 列表 + 分类/标题筛选；后端已按「置顶优先、id 降序」排序。
  list(q: AnnListQuery = {}) {
    return http.get<any, AnnouncementDTO[]>('/system/announcements', { params: q })
  },
  // 发布公告（需 system.config.edit 权限）。
  create(req: AnnCreateReq) {
    return http.post<any, AnnouncementDTO>('/system/announcements', req)
  },
  // 详情：后端自动记阅读 +1，并返回 myLiked。
  detail(id: string) {
    return http.get<any, AnnouncementDTO>(`/system/announcements/${id}`)
  },
  update(id: string, req: AnnUpdateReq) {
    return http.put<any, AnnouncementDTO>(`/system/announcements/${id}`, req)
  },
  remove(id: string) {
    return http.delete<any, { ok: boolean }>(`/system/announcements/${id}`)
  },
  // 评论列表（按 id 升序）。
  comments(id: string) {
    return http.get<any, AnnounceCommentDTO[]>(`/system/announcements/${id}/comments`)
  },
  // 发表评论。
  addComment(id: string, content: string) {
    return http.post<any, AnnounceCommentDTO>(`/system/announcements/${id}/comments`, { content })
  },
  // 点赞切换：返回最新 liked 与 likeCount。
  like(id: string) {
    return http.post<any, { liked: boolean; likeCount: number }>(`/system/announcements/${id}/like`)
  },
}
