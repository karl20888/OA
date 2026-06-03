import { defineStore } from 'pinia'
import { ref } from 'vue'
import type { RouteLocationNormalized } from 'vue-router'

export interface TabItem {
  path: string
  fullPath: string
  title: string
  icon?: string
  closable: boolean   // 工作台首页不可关闭
  affix?: boolean
}

const HOME: TabItem = {
  path: '/portal',
  fullPath: '/portal',
  title: '工作台',
  icon: 'HomeFilled',
  closable: false,
  affix: true,
}

export const useTabsStore = defineStore('tabs', () => {
  const tabs = ref<TabItem[]>([HOME])
  const activePath = ref<string>(HOME.path)

  const titleOf = (route: RouteLocationNormalized): string =>
    (route.meta?.title as string) || route.name?.toString() || route.path

  function open(route: RouteLocationNormalized) {
    activePath.value = route.path
    if (tabs.value.find(t => t.path === route.path)) return
    tabs.value.push({
      path: route.path,
      fullPath: route.fullPath,
      title: titleOf(route),
      icon: route.meta?.icon as string | undefined,
      closable: route.path !== HOME.path,
    })
  }

  function close(path: string): string | undefined {
    const i = tabs.value.findIndex(t => t.path === path)
    if (i < 0) return
    tabs.value.splice(i, 1)
    if (activePath.value === path) {
      const next = tabs.value[i] || tabs.value[i - 1] || HOME
      activePath.value = next.path
      return next.fullPath || next.path
    }
  }

  function closeOthers(path: string) {
    tabs.value = tabs.value.filter(t => !t.closable || t.path === path)
    activePath.value = path
  }

  function closeAll(): string {
    tabs.value = tabs.value.filter(t => !t.closable)
    activePath.value = HOME.path
    return HOME.path
  }

  function setActive(path: string) {
    activePath.value = path
  }

  return { tabs, activePath, open, close, closeOthers, closeAll, setActive }
})
