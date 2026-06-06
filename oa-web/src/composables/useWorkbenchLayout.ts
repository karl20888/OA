import { ref } from 'vue'
import { useAuthStore } from '@/stores/auth'
import {
  profileApi,
  type Preferences,
  type WorkbenchCardLayout,
  type WorkbenchLayout,
  type WorkbenchBlockLayout,
} from '@/api/profile'
import { CARD_MAP, canUseCard, type AuthLike } from '@/components/workbench/cardRegistry'

const GRID_COLS = 12

// 默认布局顺序（错落有致）：皆为无权限门槛的通用卡，对所有用户可用；
// packCards 按各自 defaultSize 自动从左到右、满 12 列换行地无缝排布。
const DEFAULT_ORDER = [
  'flow.kpi', 'system.weather', 'shortcuts',
  'flow.todo', 'flow.trend',
  'notify.messages', 'alerts.important', 'system.calendar',
]

// 旧版 v1 区块 key → v2 卡片 type（用于向后兼容迁移）。
const V1_KEY_MAP: Record<string, string> = {
  kpis: 'flow.kpi',
  trend: 'flow.trend',
  notices: 'notify.messages',
  alerts: 'alerts.important',
  todo: 'flow.todo',
}

function clamp(v: number, lo: number, hi: number) { return Math.max(lo, Math.min(hi, v)) }

/** 把一串卡片 type 按各自 defaultSize 从左到右、满 12 列换行地打包成无缝布局。 */
function packCards(types: string[], auth: AuthLike): WorkbenchCardLayout[] {
  const out: WorkbenchCardLayout[] = []
  let x = 0, y = 0, rowH = 0
  for (const type of types) {
    const m = CARD_MAP[type]
    if (!m || (m.permission && !m.permission(auth))) continue
    const w = clamp(m.defaultSize.w, m.minSize.w, Math.min(m.maxSize.w, GRID_COLS))
    const h = clamp(m.defaultSize.h, m.minSize.h, m.maxSize.h)
    if (x + w > GRID_COLS) { x = 0; y += rowH; rowH = 0 }
    out.push({ i: type, type, x, y, w, h })
    x += w
    rowH = Math.max(rowH, h)
  }
  return out
}

export function useWorkbenchLayout() {
  const auth = useAuthStore()
  // 生效布局（既是展示态，也是编辑态工作副本；展示态栅格锁死故不会被误改）。
  const layout = ref<WorkbenchCardLayout[]>([])
  const editMode = ref(false)
  const saving = ref(false)
  // 进入编辑前的快照，用于「取消」回滚。
  let backup: WorkbenchCardLayout[] = []

  function clone(cards: WorkbenchCardLayout[]): WorkbenchCardLayout[] {
    return cards.map(c => ({ ...c, config: c.config ? { ...c.config } : undefined }))
  }

  function defaultLayout(): WorkbenchCardLayout[] {
    return packCards(DEFAULT_ORDER, auth)
  }

  /** 规整：剔除未知/无权限/重复 type，钳制尺寸与 x 越界，i 收敛为 type（v1 单实例）。 */
  function normalize(cards: WorkbenchCardLayout[]): WorkbenchCardLayout[] {
    const seen = new Set<string>()
    const out: WorkbenchCardLayout[] = []
    for (const c of cards || []) {
      const m = CARD_MAP[c?.type]
      if (!m) continue
      if (m.permission && !m.permission(auth)) continue
      if (seen.has(c.type)) continue
      seen.add(c.type)
      const w = clamp(Math.round(c.w) || m.defaultSize.w, m.minSize.w, Math.min(m.maxSize.w, GRID_COLS))
      const h = clamp(Math.round(c.h) || m.defaultSize.h, m.minSize.h, m.maxSize.h)
      const x = clamp(Math.round(c.x) || 0, 0, GRID_COLS - w)
      const y = Math.max(0, Math.round(c.y) || 0)
      out.push({ i: c.type, type: c.type, x, y, w, h, config: c.config })
    }
    return out
  }

  /** 把后端读到的布局（v1 数组 / v2 对象 / 空）统一为 v2 cards；返回 null 表示「无配置，用默认」。 */
  function migrate(raw: Preferences['workbenchLayout']): WorkbenchCardLayout[] | null {
    if (!raw) return null
    if (Array.isArray(raw)) {
      const v1 = raw as WorkbenchBlockLayout[]
      const types = v1
        .filter(b => b && b.visible !== false && V1_KEY_MAP[b.key])
        .sort((a, b) => (a.order ?? 0) - (b.order ?? 0))
        .map(b => V1_KEY_MAP[b.key])
      return types.length ? packCards(types, auth) : null
    }
    const v2 = raw as WorkbenchLayout
    if (v2 && Array.isArray(v2.cards)) {
      return v2.cards.map(c => ({ i: c.i || c.type, type: c.type, x: c.x, y: c.y, w: c.w, h: c.h, config: c.config }))
    }
    return null
  }

  async function load() {
    let cards: WorkbenchCardLayout[] | null = null
    try {
      const p = await profileApi.getPreferences()
      cards = migrate(p?.workbenchLayout)
    } catch {
      cards = null
    }
    layout.value = normalize(cards ?? defaultLayout())
  }

  async function save() {
    saving.value = true
    try {
      const cards = normalize(layout.value)
      // 后端 update_prefs 整体替换 prefs，故先取全量再并入 workbenchLayout，避免清空其它偏好。
      let base: Partial<Preferences> = {}
      try { base = await profileApi.getPreferences() } catch { /* 取不到则只发布局 */ }
      const payload: WorkbenchLayout = { v: 2, cards }
      await profileApi.updatePreferences({ ...base, workbenchLayout: payload })
      layout.value = cards
      editMode.value = false
      return true
    } finally {
      saving.value = false
    }
  }

  function enterEdit() { backup = clone(layout.value); editMode.value = true }
  function cancelEdit() { layout.value = backup; backup = []; editMode.value = false }
  function resetDefault() { layout.value = defaultLayout() }

  function hasCard(type: string) { return layout.value.some(c => c.type === type) }

  /** 点击素材库添加：放到当前布局底部（vertical-compact 会自动上提）。 */
  function addCard(type: string) {
    if (!canUseCard(type, auth) || hasCard(type)) return
    const m = CARD_MAP[type]
    const w = clamp(m.defaultSize.w, m.minSize.w, Math.min(m.maxSize.w, GRID_COLS))
    const h = clamp(m.defaultSize.h, m.minSize.h, m.maxSize.h)
    const bottom = layout.value.reduce((mx, c) => Math.max(mx, c.y + c.h), 0)
    layout.value.push({ i: type, type, x: 0, y: bottom, w, h })
  }

  function removeCard(type: string) {
    layout.value = layout.value.filter(c => c.type !== type)
  }

  return {
    layout, editMode, saving,
    load, save, enterEdit, cancelEdit, resetDefault,
    addCard, removeCard, hasCard,
  }
}
