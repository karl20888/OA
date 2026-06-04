import { defineStore } from 'pinia'
import { ref, computed } from 'vue'
import { authApi, type LoginResponse, type UserInfo } from '@/api/auth'

const TOKEN_KEY   = 'oa.token'
const USER_KEY    = 'oa.user'
const REFRESH_KEY = 'oa.refresh'

/** 容错读取 localStorage 中的 JSON：解析失败则清掉脏数据并返回 null，避免整站白屏且无法自愈。 */
function safeParse<T>(key: string): T | null {
  const raw = localStorage.getItem(key)
  if (!raw) return null
  try {
    return JSON.parse(raw) as T
  } catch {
    localStorage.removeItem(key)
    return null
  }
}

export const useAuthStore = defineStore('auth', () => {
  const token = ref<string>(localStorage.getItem(TOKEN_KEY) || '')
  const user  = ref<UserInfo | null>(safeParse<UserInfo>(USER_KEY))
  /** 已消费 mePerms() 拉到的完整权限码集合（登录响应里普通用户为空，靠路由守卫补全）。 */
  const perms = ref<string[]>(user.value?.permissions ?? [])

  const isLogged = computed(() => !!token.value)

  function setSession(payload: LoginResponse) {
    token.value = payload.accessToken
    user.value  = payload.user
    perms.value = payload.user.permissions ?? []
    localStorage.setItem(TOKEN_KEY, payload.accessToken)
    localStorage.setItem(USER_KEY, JSON.stringify(payload.user))
    if (payload.refreshToken) localStorage.setItem(REFRESH_KEY, payload.refreshToken)
  }

  /** 续期：只换 access/refresh，不动 user/perms（token 续期不改变身份）。 */
  function setTokens(accessToken: string, refreshToken?: string) {
    token.value = accessToken
    localStorage.setItem(TOKEN_KEY, accessToken)
    if (refreshToken) localStorage.setItem(REFRESH_KEY, refreshToken)
  }

  /** 缓存 mePerms() 拉到的完整权限码（登录后或路由守卫调用）。 */
  function setPerms(codes: string[]) {
    perms.value = codes
    if (user.value) {
      user.value = { ...user.value, permissions: codes }
      localStorage.setItem(USER_KEY, JSON.stringify(user.value))
    }
  }

  /** 是否拥有某权限码；admin 的 '*' 通配一切。前端门控仅为体验，后端才是真正鉴权关口。 */
  function hasPerm(code: string): boolean {
    if (!code) return true
    return perms.value.includes('*') || perms.value.includes(code)
  }

  /** 是否拥有某角色（如 super_admin）。 */
  function hasRole(role: string): boolean {
    return (user.value?.roles ?? []).includes(role)
  }

  async function login(username: string, password: string, captcha?: string, captchaToken?: string) {
    const data = await authApi.login(username, password, captcha, captchaToken)
    setSession(data)
  }

  function logout() {
    token.value = ''
    user.value  = null
    perms.value = []
    localStorage.removeItem(TOKEN_KEY)
    localStorage.removeItem(USER_KEY)
    localStorage.removeItem(REFRESH_KEY)
  }

  /// 局部更新当前用户信息（如个人资料保存后同步昵称/头像），并持久化。
  function patchUser(patch: Partial<UserInfo>) {
    if (!user.value) return
    user.value = { ...user.value, ...patch }
    localStorage.setItem(USER_KEY, JSON.stringify(user.value))
  }

  return {
    token, user, perms, isLogged,
    login, logout, setSession, setTokens, setPerms, patchUser,
    hasPerm, hasRole,
  }
})
