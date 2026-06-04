import { defineStore } from 'pinia'
import { ref, watch } from 'vue'
import { profileApi } from '@/api/profile'

const COLLAPSE_KEY = 'oa.sidebar.collapsed'
const THEME_KEY = 'oa.theme'
const FONT_KEY = 'oa.fontSize'
const APP_NAME_KEY = 'oa.appName'

/** 把主题落到 <html data-theme>；auto 跟随系统深浅。务实版：仅切 data-theme 钩子。 */
function applyTheme(v: string) {
  const dark = v === 'dark'
    || (v === 'auto' && window.matchMedia?.('(prefers-color-scheme: dark)').matches)
  const el = document.documentElement
  el.classList.toggle('dark', dark) // Element Plus 暗色约定（接管 EP 组件）
  el.setAttribute('data-theme', dark ? 'dark' : 'light') // 自定义 token 暗色钩子
}

/** 字体大小落到根 font-size（item3 个性化）：small=13 / normal=14 / large=16 px。 */
function applyFontSize(v: string) {
  const px = v === 'small' ? '13px' : v === 'large' ? '16px' : '14px'
  document.documentElement.style.fontSize = px
}

export const useAppStore = defineStore('app', () => {
  const sidebarCollapsed = ref<boolean>(localStorage.getItem(COLLAPSE_KEY) === '1')
  const theme = ref<string>(localStorage.getItem(THEME_KEY) || 'light')
  const fontSize = ref<string>(localStorage.getItem(FONT_KEY) || 'normal')
  // 品牌配置（item1）：全部 sys.* 参数键值；appName 持久化到 localStorage，
  // 让刷新首屏与路由标题在 branding 异步拉取前也能立即用上次的值。
  const branding = ref<Record<string, string>>({})
  const appName = ref<string>(localStorage.getItem(APP_NAME_KEY) || '天行 OA')

  watch(sidebarCollapsed, (v) => localStorage.setItem(COLLAPSE_KEY, v ? '1' : '0'))
  watch(theme, (v) => {
    localStorage.setItem(THEME_KEY, v)
    applyTheme(v)
  }, { immediate: true })
  watch(fontSize, (v) => {
    localStorage.setItem(FONT_KEY, v)
    applyFontSize(v)
  }, { immediate: true })

  function toggleSidebar() {
    sidebarCollapsed.value = !sidebarCollapsed.value
  }

  function setSidebarCollapsed(v: boolean) {
    sidebarCollapsed.value = v
  }

  function setTheme(v: string) {
    theme.value = v
  }

  function setFontSize(v: string) {
    fontSize.value = v
  }

  /** 设置品牌配置（item1）：系统名持久化到 localStorage，供刷新首屏与路由标题即时使用。 */
  function setBranding(b: Record<string, string>) {
    branding.value = b || {}
    const name = b?.['sys.app.name']
    if (name) {
      appName.value = name
      localStorage.setItem(APP_NAME_KEY, name)
    }
  }
  /** 读单个品牌参数，带兜底默认值。 */
  function brandValue(key: string, fallback = '') {
    return branding.value[key] || fallback
  }

  /** 登录后 / 启动时从后端拉取个性化偏好并应用（item3 跨设备同步）。失败静默。 */
  async function loadFromServer() {
    try {
      const p = await profileApi.getPreferences()
      if (p?.theme) setTheme(p.theme)
      if (p?.fontSize) setFontSize(p.fontSize)
      if (typeof p?.sidebarCollapsed === 'boolean') setSidebarCollapsed(p.sidebarCollapsed)
    } catch {
      /* 后端未就绪 / 未登录：保留本地偏好 */
    }
  }

  return {
    sidebarCollapsed,
    theme,
    fontSize,
    branding,
    appName,
    toggleSidebar,
    setSidebarCollapsed,
    setTheme,
    setFontSize,
    setBranding,
    brandValue,
    loadFromServer,
  }
})
