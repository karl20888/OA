import { reactive } from 'vue'
import { orgApi, type UserName } from '@/api/org'

// 模块级单例：进程内共享的姓名缓存（reactive 以便模板自动更新）。
const cache = reactive(new Map<string, UserName>())
// 正在请求中的 id 集合，避免并发重复请求同一批。
const inflight = new Set<string>()
// 姓名缓存上限：超出则整表清空重建（简化 LRU，避免长会话无限增长）
const CACHE_MAX = 2000

function normId(id: string | number): string {
  return String(id)
}

/** 用户姓名 composable：nameOf 同步取名（缺失先回退占位再异步补齐），preload 批量预取。 */
export function useUserNames() {
  /** 优先级 nickname || realName || ('#' + id)（H-2：username 已脱敏不返回）。 */
  function nameOf(id: string | number | null | undefined): string {
    if (id == null || id === '') return '—'
    const key = normId(id)
    const u = cache.get(key)
    if (u) return u.nickname || u.realName || `#${key}`
    // 缓存未命中：触发一次补齐（不阻塞，先返回占位）。
    preload([id])
    return `#${key}`
  }

  /** 批量补齐缺失 id；只对未缓存且未在途的 id 发一次请求。 */
  function preload(ids: (string | number | null | undefined)[]): void {
    const missing = Array.from(
      new Set(
        ids
          .filter((i): i is string | number => i != null && i !== '')
          .map(normId)
          .filter((k) => !cache.has(k) && !inflight.has(k)),
      ),
    )
    if (!missing.length) return
    missing.forEach((k) => inflight.add(k))
    orgApi
      .userNames(missing)
      .then((rows) => {
        // 简化 LRU：超过上限直接清空重建，防模块级单例无限增长
        if (cache.size + rows.length > CACHE_MAX) cache.clear()
        for (const r of rows) cache.set(normId(r.id), r)
      })
      .catch(() => {
        /* 拦截器已 toast；失败的 id 解除在途即可，下次 nameOf 会重试 */
      })
      .finally(() => {
        missing.forEach((k) => inflight.delete(k))
      })
  }

  return { nameOf, preload }
}
