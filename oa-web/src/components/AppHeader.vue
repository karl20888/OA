<template>
  <header class="app-header">
    <!-- 左侧：折叠按钮 + 面包屑 -->
    <div class="header-left">
      <button
        class="icon-btn"
        @click="app.toggleSidebar"
      >
        <el-icon :size="18">
          <component :is="app.sidebarCollapsed ? 'Expand' : 'Fold'" />
        </el-icon>
      </button>

      <el-breadcrumb
        separator="/"
        class="crumb"
      >
        <el-breadcrumb-item :to="{ path: '/portal' }">
          <el-icon
            :size="14"
            style="margin-right:4px;vertical-align:-2px"
          >
            <HomeFilled />
          </el-icon>
          首页
        </el-breadcrumb-item>
        <el-breadcrumb-item
          v-for="(c, i) in crumbs"
          :key="c.path"
          :to="i === crumbs.length - 1 ? undefined : { path: c.path }"
        >
          {{ c.title }}
        </el-breadcrumb-item>
      </el-breadcrumb>
    </div>

    <!-- 右侧：天气 + 搜索 + 刷新 + 全屏 + 通知 + 用户 -->
    <div class="header-right">
      <el-popover
        v-if="weather"
        trigger="click"
        placement="bottom-start"
        :width="280"
      >
        <template #reference>
          <div
            class="weather"
            :title="'更新于 ' + weather.updatedAt"
          >
            <el-icon :size="16">
              <Sunny />
            </el-icon>
            <span class="wx-text">{{ weather.city }} {{ weather.text }} {{ Math.round(weather.temperature) }}°C</span>
          </div>
        </template>
        <div class="wx-pop">
          <div class="wx-pop-head">
            <strong>选择城市</strong>
            <a
              class="wx-locate"
              @click="locateCity"
            ><el-icon :size="13"><Aim /></el-icon> 自动定位</a>
          </div>
          <div class="wx-city-grid">
            <span
              v-for="c in PRESET_CITIES"
              :key="c.name"
              :class="['wx-city', { active: c.name === weather?.city }]"
              @click="pickCity(c)"
            >{{ c.name }}</span>
          </div>
        </div>
      </el-popover>
      <el-input
        v-model="search"
        placeholder="搜索菜单 / 文档 / 流程..."
        :prefix-icon="Search"
        size="small"
        class="search"
        clearable
      />

      <button
        class="icon-btn"
        title="刷新"
        @click="onRefresh"
      >
        <el-icon :size="18">
          <Refresh />
        </el-icon>
      </button>

      <button
        class="icon-btn"
        title="全屏"
        @click="toggleFullscreen"
      >
        <el-icon :size="18">
          <FullScreen />
        </el-icon>
      </button>

      <el-popover
        trigger="click"
        placement="bottom"
        :width="320"
        @show="onPopShow"
      >
        <template #reference>
          <button
            class="icon-btn"
            title="通知"
          >
            <el-badge
              :value="unreadCount"
              :max="99"
              :hidden="unreadCount === 0"
              class="bell-badge"
            >
              <el-icon :size="18">
                <Bell />
              </el-icon>
            </el-badge>
          </button>
        </template>
        <div class="notify-pop">
          <div class="np-header">
            <strong>通知中心</strong>
            <a
              v-if="unreadCount > 0"
              @click="onMarkAllRead"
            >全部已读</a>
          </div>
          <ul
            v-if="notifies.length"
            class="np-list"
          >
            <li
              v-for="n in notifies"
              :key="n.id"
              :class="{ unread: !n.isRead }"
              @click="onNotifyClick(n)"
            >
              <el-icon
                class="np-icon"
                :class="iconColor(n.type)"
              >
                <component :is="iconOf(n.type)" />
              </el-icon>
              <div class="np-body">
                <div class="np-title">
                  {{ n.title }}
                </div>
                <div class="np-time">
                  {{ n.createdAt }}
                </div>
              </div>
              <span
                v-if="!n.isRead"
                class="np-dot"
              />
            </li>
          </ul>
          <div
            v-else
            class="np-empty"
          >
            暂无通知
          </div>
          <div class="np-footer">
            <a @click="goNotifications">查看全部</a>
          </div>
        </div>
      </el-popover>

      <el-dropdown
        trigger="click"
        @command="onUserCommand"
      >
        <div class="user">
          <el-avatar
            :size="32"
            class="avatar"
          >
            {{ auth.user?.nickname?.[0] || 'U' }}
          </el-avatar>
          <span class="name">{{ auth.user?.nickname || '未登录' }}</span>
          <el-icon :size="12">
            <ArrowDown />
          </el-icon>
        </div>
        <template #dropdown>
          <el-dropdown-menu>
            <el-dropdown-item disabled>
              <div class="user-info">
                <div class="ui-name">
                  {{ auth.user?.nickname }}
                </div>
                <div class="ui-role">
                  {{ auth.user?.roles?.join(' / ') }}
                </div>
              </div>
            </el-dropdown-item>
            <el-dropdown-item
              divided
              command="profile"
            >
              <el-icon><User /></el-icon>个人资料
            </el-dropdown-item>
            <el-dropdown-item command="setting">
              <el-icon><Setting /></el-icon>偏好设置
            </el-dropdown-item>
            <el-dropdown-item command="docs">
              <el-icon><Document /></el-icon>使用手册
            </el-dropdown-item>
            <el-dropdown-item
              divided
              command="logout"
            >
              <el-icon><SwitchButton /></el-icon>退出登录
            </el-dropdown-item>
          </el-dropdown-menu>
        </template>
      </el-dropdown>
    </div>
  </header>
</template>

<script setup lang="ts">
import { computed, ref, markRaw, onMounted, onBeforeUnmount } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { ElMessage, ElMessageBox } from 'element-plus'
import {
  HomeFilled, Search, Refresh, FullScreen, Bell, ArrowDown,
  User, Setting, Document, SwitchButton,
  ChatLineSquare, BellFilled, OfficeBuilding, Promotion, Sunny, Aim,
} from '@element-plus/icons-vue'
import { useAppStore } from '@/stores/app'
import { useAuthStore } from '@/stores/auth'
import { breadcrumbOf } from '@/config/menu'
import { notificationApi, type Notification } from '@/api/notification'
import { weatherApi, type Weather, type CityOpt, PRESET_CITIES } from '@/api/weather'

const app    = useAppStore()
const auth   = useAuthStore()
const route  = useRoute()
const router = useRouter()
const search = ref('')

const crumbs = computed(() => breadcrumbOf(route.path))

function onRefresh() {
  window.location.reload()
}

function toggleFullscreen() {
  if (!document.fullscreenElement) document.documentElement.requestFullscreen().catch(() => {})
  else document.exitFullscreen().catch(() => {})
}

// ───────── 通知中心（铃铛）─────────
const unreadCount = ref(0)
const notifies = ref<Notification[]>([])
let timer: number | undefined
let es: EventSource | undefined

const ICON_MAP: Record<string, any> = {
  flow: markRaw(ChatLineSquare),
  announce: markRaw(BellFilled),
  system: markRaw(OfficeBuilding),
  todo: markRaw(Promotion),
}
const COLOR_MAP: Record<string, string> = {
  flow: 'cyan', announce: 'blue', system: 'gray', todo: 'amber',
}
function iconOf(t: string) { return ICON_MAP[t] || markRaw(Bell) }
function iconColor(t: string) { return COLOR_MAP[t] || 'gray' }

async function loadUnreadCount() {
  try {
    const { count } = await notificationApi.unreadCount()
    unreadCount.value = count
  } catch { /* silent：轮询失败不打扰 */ }
}

// SSE 实时未读推送：连上即收首帧当前未读数，之后本人一有新通知后端就推。
// EventSource 自带断线重连；连不上（代理不透传 SSE 等）时由 onMounted 的慢回退轮询兜底。
function connectStream() {
  if (typeof EventSource === 'undefined') return
  try {
    es = new EventSource(notificationApi.streamUrl())
    es.addEventListener('unread', (e) => {
      try { unreadCount.value = JSON.parse((e as MessageEvent).data).count } catch { /* 忽略坏帧 */ }
    })
  } catch { /* 不支持/构造失败 → 仅靠慢回退轮询 */ }
}

async function onPopShow() {
  try {
    const res = await notificationApi.list({ pageNo: 1, pageSize: 8 })
    notifies.value = res.records
  } catch { /* 拦截器已 toast */ }
}

async function onNotifyClick(n: Notification) {
  if (!n.isRead) {
    try { await notificationApi.markRead(n.id); n.isRead = true; loadUnreadCount() } catch {}
  }
  if (n.link) router.push(n.link)
}

async function onMarkAllRead() {
  await notificationApi.markAllRead()
  notifies.value.forEach((n) => (n.isRead = true))
  unreadCount.value = 0
  ElMessage.success('已全部标为已读')
}

function goNotifications() { router.push('/notifications') }

// ───────── 顶栏天气（open-meteo 代理，可选城市 / 定位，失败降级隐藏）─────────
const weather = ref<Weather | null>(null)
const WX_KEY = 'oa.weather.city'
let wxTimer: number | undefined

function savedCity(): { lat?: number; lon?: number; city?: string } {
  try {
    const raw = localStorage.getItem(WX_KEY)
    if (raw) return JSON.parse(raw)
  } catch { /* ignore */ }
  return {}
}
async function loadWeather() {
  try { weather.value = await weatherApi.current(savedCity()) } catch { weather.value = null }
}
function pickCity(c: CityOpt) {
  localStorage.setItem(WX_KEY, JSON.stringify({ lat: c.lat, lon: c.lon, city: c.name }))
  loadWeather()
}
// 浏览器定位：仅安全上下文（HTTPS / localhost）可用，否则提示手选
function locateCity() {
  if (!window.isSecureContext || !navigator.geolocation) {
    ElMessage.warning('当前为非 HTTPS 环境，浏览器不支持定位，请手动选择城市')
    return
  }
  ElMessage.info('正在定位…')
  navigator.geolocation.getCurrentPosition(
    async (pos) => {
      const lat = pos.coords.latitude
      const lon = pos.coords.longitude
      let cityName = '当前位置'
      try {
        const r = await fetch(`https://api.bigdatacloud.net/data/reverse-geocode-client?latitude=${lat}&longitude=${lon}&localityLanguage=zh`)
        const j = await r.json()
        cityName = j.city || j.locality || j.principalSubdivision || '当前位置'
      } catch { /* 反向地理编码失败，退回"当前位置" */ }
      localStorage.setItem(WX_KEY, JSON.stringify({ lat, lon, city: cityName }))
      loadWeather()
    },
    () => ElMessage.warning('定位失败或被拒绝，请手动选择城市'),
    { timeout: 8000, enableHighAccuracy: false },
  )
}

onMounted(() => {
  loadUnreadCount()        // 立即拉一次，保证瞬时有值（SSE 首帧也会推）
  connectStream()          // SSE 实时推送（取代原 60s 轮询）
  timer = window.setInterval(loadUnreadCount, 5 * 60_000)  // 5min 慢回退兜底（SSE 异常/代理不透传时）
  loadWeather()
  wxTimer = window.setInterval(loadWeather, 30 * 60_000)  // 30min 刷新天气
})
onBeforeUnmount(() => {
  if (timer) clearInterval(timer)
  if (wxTimer) clearInterval(wxTimer)
  es?.close()
})

async function onUserCommand(cmd: string) {
  if (cmd === 'logout') {
    try {
      await ElMessageBox.confirm('确认退出登录？', '提示', { type: 'warning' })
      auth.logout()
      router.replace('/login')
    } catch {}
  } else if (cmd === 'profile') {
    router.push('/user/profile')
  } else if (cmd === 'setting') {
    router.push('/user/preferences')
  } else if (cmd === 'docs') {
    router.push('/help')
  }
}
</script>

<style scoped lang="scss">
@use '@/styles/variables.scss' as *;

.app-header {
  height: $header-height;
  background: $header-bg;
  border-bottom: 1px solid $border-light;
  display: flex; align-items: center; justify-content: space-between;
  padding: 0 $sp-5;
}

.header-left, .header-right {
  display: flex; align-items: center; gap: $sp-3;
}

.icon-btn {
  width: 36px; height: 36px;
  border: none; background: transparent;
  border-radius: $radius-md;
  display: grid; place-items: center;
  cursor: pointer;
  color: $text-secondary;
  transition: background $dur-fast $ease;
  &:hover { background: $bg-hover; color: $text-primary; }
}

.crumb {
  font-size: $fs-sm;
  :deep(.el-breadcrumb__inner) { color: $text-secondary; font-weight: 400; }
  :deep(.el-breadcrumb__item:last-child .el-breadcrumb__inner) {
    color: $text-primary; font-weight: 500;
  }
}

.search { width: 240px; }

.weather {
  display: flex; align-items: center; gap: 4px;
  color: $text-secondary; font-size: $fs-sm;
  white-space: nowrap;
  cursor: pointer;
  padding: 4px 8px; border-radius: $radius-md;
  transition: background $dur-fast $ease;
  &:hover { background: $bg-hover; }
  .wx-text { line-height: 1; }
}
.wx-pop {
  .wx-pop-head {
    display: flex; justify-content: space-between; align-items: center;
    margin-bottom: $sp-3;
    strong { font-size: $fs-md; }
    .wx-locate {
      color: var(--brand-primary); font-size: $fs-xs; cursor: pointer;
      display: inline-flex; align-items: center; gap: 2px;
    }
  }
  .wx-city-grid {
    display: grid; grid-template-columns: repeat(4, 1fr); gap: $sp-2;
  }
  .wx-city {
    text-align: center; padding: 5px 0; border-radius: $radius-sm;
    font-size: $fs-sm; color: $text-secondary; cursor: pointer;
    transition: all $dur-fast $ease;
    &:hover { background: $bg-hover; color: $text-primary; }
    &.active { background: var(--brand-primary); color: #fff; }
  }
}

.bell-badge :deep(.el-badge__content) { top: 0; right: 0; }

.user {
  display: flex; align-items: center; gap: $sp-2;
  padding: 4px 10px 4px 4px;
  border-radius: $radius-full;
  cursor: pointer;
  transition: background $dur-fast $ease;
  &:hover { background: $bg-hover; }
  .avatar {
    background: $gradient-primary;
    color: #fff; font-weight: 600;
  }
  .name {
    font-size: $fs-sm; color: $text-primary;
  }
}

.user-info {
  padding: $sp-1 0;
  .ui-name { font-weight: 600; color: $text-primary; }
  .ui-role { font-size: $fs-xs; color: $text-tertiary; }
}

// notify popover
.notify-pop {
  margin: -12px;
  .np-header {
    padding: $sp-3 $sp-4;
    display: flex; justify-content: space-between; align-items: center;
    border-bottom: 1px solid $border-light;
    strong { font-size: $fs-md; }
    a { color: var(--brand-primary); font-size: $fs-xs; cursor: pointer; }
  }
  .np-list {
    list-style: none; padding: 0; margin: 0;
    max-height: 340px; overflow-y: auto;
    li {
      display: flex; gap: $sp-3; align-items: center;
      padding: $sp-3 $sp-4;
      cursor: pointer;
      transition: background $dur-fast $ease;
      border-bottom: 1px solid $border-light;
      &:hover { background: $bg-hover; }
      &:last-child { border-bottom: none; }
      &.unread .np-title { font-weight: 600; }
    }
  }
  .np-dot {
    flex-shrink: 0;
    width: 8px; height: 8px; border-radius: $radius-full;
    background: var(--brand-primary);
  }
  .np-empty {
    padding: $sp-6 $sp-4;
    text-align: center;
    color: $text-tertiary;
    font-size: $fs-sm;
  }
  .np-icon {
    flex-shrink: 0;
    width: 32px; height: 32px;
    border-radius: $radius-md;
    display: grid; place-items: center;
    &.cyan  { background: #cffafe; color: #0e7490; }
    &.blue  { background: #dbeafe; color: #1d4ed8; }
    &.amber { background: #fef3c7; color: #b45309; }
    &.gray  { background: #f3f4f6; color: #4b5563; }
  }
  .np-body { flex: 1; min-width: 0; }
  .np-title {
    font-size: $fs-sm; color: $text-primary;
    overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
  }
  .np-time { font-size: $fs-xs; color: $text-tertiary; margin-top: 2px; }
  .np-footer {
    text-align: center;
    padding: $sp-3;
    border-top: 1px solid $border-light;
    a { color: var(--brand-primary); cursor: pointer; }
  }
}
</style>
