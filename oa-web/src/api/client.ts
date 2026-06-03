import axios, { AxiosError } from 'axios'
import { ElMessage } from 'element-plus'

// 扩展请求配置：silent=true 时本拦截器不弹全局错误提示，
// 用于「预期内可能失败」的探测请求（如发起流程时试探是否配了动态表单）。
// 失败仍会 reject，交由调用方 try/catch 自行静默处理。
declare module 'axios' {
  interface AxiosRequestConfig {
    silent?: boolean
  }
}

const http = axios.create({
  baseURL: '/api/v1',
  timeout: 15000,
})

// ─── refresh token 续期：access(12h)过期 → 用 refreshToken 静默换新并重放原请求 ───
// 后端契约：POST /api/v1/auth/refresh，body { refreshToken } → { accessToken, refreshToken, expiresIn }。
const TOKEN_KEY   = 'oa.token'
const REFRESH_KEY = 'oa.refresh'

// 并发去重：多个请求同时 401 时只发起一次 refresh，其余共享同一 Promise。
let refreshing: Promise<string> | null = null

async function doRefresh(): Promise<string> {
  const refreshToken = localStorage.getItem(REFRESH_KEY)
  if (!refreshToken) throw new Error('no refresh token')
  // 用裸 axios（不带本实例拦截器）发起，避免递归与 Authorization 注入污染。
  const resp = await axios.post('/api/v1/auth/refresh', { refreshToken })
  const body = resp.data
  const data = body && typeof body === 'object' && 'code' in body ? body.data : body
  const access: string | undefined = data?.accessToken
  if (!access) throw new Error('refresh failed')
  localStorage.setItem(TOKEN_KEY, access)
  if (data.refreshToken) localStorage.setItem(REFRESH_KEY, data.refreshToken)
  return access
}

function redirectLogin() {
  localStorage.removeItem(TOKEN_KEY)
  localStorage.removeItem('oa.user')
  localStorage.removeItem(REFRESH_KEY)
  if (!window.location.pathname.startsWith('/login')) window.location.href = '/login'
}

// 请求拦截：注入 token
http.interceptors.request.use((cfg) => {
  const token = localStorage.getItem('oa.token')
  if (token && cfg.headers) {
    cfg.headers.Authorization = `Bearer ${token}`
  }
  return cfg
})

// 响应拦截：统一 code 检查
http.interceptors.response.use(
  (resp) => {
    const data = resp.data
    // 兼容 { code, data } 包装与原始对象
    if (data && typeof data === 'object' && 'code' in data) {
      if (data.code === 0) return data.data
      if (!resp.config?.silent) ElMessage.error(data.message || '请求失败')
      return Promise.reject(new Error(data.message || `code=${data.code}`))
    }
    return data
  },
  async (err: AxiosError) => {
    const status = err.response?.status
    const respData = err.response?.data as any
    const cfg = err.config as (typeof err.config & { _retried?: boolean }) | undefined

    if (status === 401 && cfg) {
      const isRefreshCall = (cfg.url || '').includes('/auth/refresh')
      // 仅在「非 refresh 本身」「有 refreshToken」「未重试过」时尝试续期重放。
      if (!isRefreshCall && !cfg._retried && localStorage.getItem(REFRESH_KEY)) {
        cfg._retried = true
        try {
          // 并发去重：所有同时 401 的请求排队等同一个 refresh 完成。
          refreshing = refreshing ?? doRefresh().finally(() => { refreshing = null })
          const access = await refreshing
          cfg.headers = cfg.headers ?? {}
          ;(cfg.headers as any).Authorization = `Bearer ${access}`
          return http.request(cfg)            // 重放原请求
        } catch {
          ElMessage.warning('登录已过期，请重新登录')
          redirectLogin()
          return Promise.reject(err)
        }
      }
      // 无 refreshToken / 重试仍失败 / refresh 调用自身 401 → 跳登录。
      ElMessage.warning('未登录或登录已过期')
      redirectLogin()
    } else if (!err.config?.silent) {
      ElMessage.error(respData?.message || err.message || '网络错误')
    }
    return Promise.reject(err)
  },
)

export default http
