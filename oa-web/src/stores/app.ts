import { defineStore } from 'pinia'
import { ref, watch } from 'vue'

const COLLAPSE_KEY = 'oa.sidebar.collapsed'
const THEME_KEY = 'oa.theme'
const FONT_KEY = 'oa.fontSize'

/** 把主题落到 <html data-theme>；auto 跟随系统深浅。务实版：仅切 data-theme 钩子。 */
function applyTheme(v: string) {
  const dark = v === 'dark'
    || (v === 'auto' && window.matchMedia?.('(prefers-color-scheme: dark)').matches)
  document.documentElement.setAttribute('data-theme', dark ? 'dark' : 'light')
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

  return {
    sidebarCollapsed,
    theme,
    fontSize,
    toggleSidebar,
    setSidebarCollapsed,
    setTheme,
    setFontSize,
  }
})
