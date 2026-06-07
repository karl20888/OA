<template>
  <div class="workbench">
    <!-- ── Hero ── -->
    <section class="hero oa-card">
      <div class="hero-bg" />
      <div class="hero-text">
        <div class="greet">
          {{ greeting }}，<strong>{{ auth.user?.nickname || '管理员' }}</strong> 👋
        </div>
        <div class="sub">
          今天是 {{ today }} · <strong>{{ portalMeta.label }}</strong> {{ portalMeta.scope }}
        </div>
        <!-- ── 门户切换器（独立于布局编辑模式） ── -->
        <div class="portal-switch">
          <el-radio-group
            v-model="portal"
            size="small"
          >
            <el-radio-button
              v-for="p in PORTALS"
              :key="p.key"
              :value="p.key"
            >
              <el-icon class="ps-icon">
                <component :is="p.icon" />
              </el-icon>
              {{ p.label }}
            </el-radio-button>
          </el-radio-group>
        </div>
      </div>
      <div class="hero-meta">
        <div class="meta-item">
          <el-icon><Calendar /></el-icon> 距离周末还有 {{ daysToWeekend }} 天
        </div>
        <el-button
          v-if="!editMode"
          class="hero-edit-btn"
          size="small"
          :icon="Operation"
          @click="enterEdit"
        >
          编辑布局
        </el-button>
        <span
          v-else
          class="hero-editing-tag"
        >
          <el-icon><Operation /></el-icon> 编辑布局中…（操作见右侧素材库）
        </span>
      </div>
    </section>

    <!-- ── 编辑提示条 ── -->
    <div
      v-if="editMode"
      class="wb-edit-hint"
    >
      <el-icon><InfoFilled /></el-icon>
      拖动卡片标题栏调整位置，拖右下角缩放；从右侧素材库拖入或点击添加卡片；点卡片右上角 ✕ 移除。
    </div>

    <!-- ── 门户维度提示条（非编辑态展示当前口径） ── -->
    <div
      v-if="!editMode"
      class="wb-portal-hint"
      :class="`portal-${portal}`"
    >
      <el-icon><component :is="portalMeta.icon" /></el-icon>
      <span>当前为 <strong>{{ portalMeta.label }}</strong> · {{ portalMeta.desc }}</span>
      <span
        v-if="hiddenByPortal > 0"
        class="wb-portal-hidden"
      >
        已按当前口径聚焦 {{ shownByPortal }} 张卡片（{{ hiddenByPortal }} 张与本维度无关，切换门户可见）
      </span>
    </div>

    <!-- ── 栅格 ── -->
    <div
      ref="wrapperRef"
      class="wb-grid-wrap"
      :class="[{ editing: editMode }, `portal-${portal}`]"
    >
      <grid-layout
        ref="gridRef"
        v-model:layout="layoutModel"
        :col-num="12"
        :row-height="ROW_H"
        :margin="[16, 16]"
        :is-draggable="editMode"
        :is-resizable="editMode"
        :responsive="true"
        :breakpoints="{ lg: 1200, md: 996, sm: 768, xs: 480, xxs: 0 }"
        :cols="{ lg: 12, md: 10, sm: 6, xs: 4, xxs: 2 }"
        :vertical-compact="true"
        :use-css-transforms="true"
      >
        <grid-item
          v-for="c in layoutModel"
          :key="c.i"
          :i="c.i"
          :x="c.x"
          :y="c.y"
          :w="c.w"
          :h="c.h"
          :min-w="metaOf(c)?.minSize.w ?? 1"
          :min-h="metaOf(c)?.minSize.h ?? 1"
          :max-w="metaOf(c)?.maxSize.w ?? 12"
          :max-h="metaOf(c)?.maxSize.h ?? 12"
          drag-allow-from=".wb-card-hd"
        >
          <div
            v-if="c.i === DROP_ID"
            class="wb-drop-ph"
          >
            {{ metaOf(c)?.title || '放置卡片' }}
          </div>
          <WorkbenchCard
            v-else-if="metaOf(c)"
            :meta="metaOf(c)!"
            :editing="editMode"
            @remove="removeCard(c.type)"
          />
        </grid-item>
      </grid-layout>

      <!-- 空态 -->
      <div
        v-if="loaded && !layoutModel.length && !editMode"
        class="wb-empty"
      >
        <el-empty :description="layout.length ? '当前门户维度下暂无对应卡片，切换门户或添加卡片试试' : '工作台还是一张白纸，添加几张卡片吧'">
          <el-button
            type="primary"
            :icon="Operation"
            @click="enterEdit"
          >
            添加卡片
          </el-button>
          <el-button
            :icon="RefreshLeft"
            @click="onRestoreDefault"
          >
            恢复默认布局
          </el-button>
        </el-empty>
      </div>
    </div>

    <!-- ── 卡片素材库抽屉 ── -->
    <CardLibraryDrawer
      :open="editMode"
      :added-types="addedTypes"
      :saving="saving"
      @close="cancelEdit"
      @add="addCard"
      @save="onSave"
      @reset="resetDefault"
      @item-dragstart="onLibDragStart"
      @item-drag="onLibDrag"
      @item-dragend="onLibDragEnd"
    />
  </div>
</template>

<script setup lang="ts">
import { ref, computed, watch, onMounted, onActivated, onBeforeUnmount } from 'vue'
import dayjs from 'dayjs'
import { ElMessage } from 'element-plus'
import { GridLayout, GridItem } from 'grid-layout-plus'
import {
  Calendar, Operation, RefreshLeft, InfoFilled,
  User, OfficeBuilding, House, Histogram,
} from '@element-plus/icons-vue'
import { useAuthStore } from '@/stores/auth'
import { useWorkbenchLayout } from '@/composables/useWorkbenchLayout'
import { CARD_MAP, type CardCategory } from '@/components/workbench/cardRegistry'
import type { WorkbenchCardLayout } from '@/api/profile'
import WorkbenchCard from '@/components/workbench/WorkbenchCard.vue'
import CardLibraryDrawer from '@/components/workbench/CardLibraryDrawer.vue'

const ROW_H = 80
const DROP_ID = '__drop__'

// ───────────────────────────────────────────────────────────────
// 多门户配置（需求 3.2 ①）：个人 / 部门 / 子公司 / 集团 四维度切换。
// 纯前端：门户决定「展示哪组卡片的数据口径」，与「可配置布局」正交——
// 布局编辑只管卡片显隐与排列，门户只改非编辑态的展示口径，互不破坏。
// 复用现有端点：个人维度走 flow 个人卡 / 通知卡；子公司·集团走 admin 统计卡。
// 卡片按 registry 的 category 归口：flow/alert/info = 个人/部门视角，stat = 全量统计。
// ───────────────────────────────────────────────────────────────
type PortalKey = 'personal' | 'dept' | 'subsidiary' | 'group'

interface PortalDef {
  key: PortalKey
  label: string
  scope: string
  desc: string
  icon: typeof User
  /** 该门户聚焦的卡片分类；落入则展示，其余在该门户下淡出隐藏。 */
  cats: CardCategory[]
}

const PORTALS: PortalDef[] = [
  { key: 'personal',   label: '个人门户', scope: '· 个人视图',   desc: '聚焦本人待办 / 我发起 / 抄送我 / 我的通知等个人维度数据', icon: User,           cats: ['flow', 'alert', 'info'] },
  { key: 'dept',       label: '部门门户', scope: '· 本部门视图', desc: '本部门视角的流程动态与统计（数据口径标注「本部门」）',     icon: OfficeBuilding, cats: ['flow', 'alert', 'info', 'stat'] },
  { key: 'subsidiary', label: '子公司门户', scope: '· 子公司视图', desc: '子公司全量统计——流程 KPI / 发起趋势 / 数据总览',          icon: House,          cats: ['stat', 'flow'] },
  { key: 'group',      label: '集团门户', scope: '· 全局视图',   desc: '集团全量统计——全局 KPI / 趋势 / 各流程量总览',           icon: Histogram,      cats: ['stat', 'flow'] },
]
const PORTAL_MAP = Object.fromEntries(PORTALS.map(p => [p.key, p])) as Record<PortalKey, PortalDef>
const PORTAL_LS_KEY = 'oa.portal'

function loadPortal(): PortalKey {
  try {
    const v = localStorage.getItem(PORTAL_LS_KEY) as PortalKey | null
    if (v && PORTAL_MAP[v]) return v
  } catch { /* ignore */ }
  return 'personal'
}
const portal = ref<PortalKey>(loadPortal())
const portalMeta = computed(() => PORTAL_MAP[portal.value])
watch(portal, v => { try { localStorage.setItem(PORTAL_LS_KEY, v) } catch { /* ignore */ } })

const auth = useAuthStore()
const {
  layout, editMode, saving,
  load, save, enterEdit, cancelEdit, resetDefault, addCard, removeCard,
} = useWorkbenchLayout()

// ── Hero 问候 ──
const now = new Date()
const hh = now.getHours()
const greeting = hh < 6 ? '凌晨好' : hh < 12 ? '早上好' : hh < 14 ? '中午好' : hh < 18 ? '下午好' : '晚上好'
const today = dayjs(now).format('YYYY 年 MM 月 DD 日 dddd')
const daysToWeekend = (() => { const w = now.getDay(); return w === 0 ? 0 : 6 - w })()

function metaOf(c: WorkbenchCardLayout) { return CARD_MAP[c.type] }
const addedTypes = computed(() => layout.value.filter(c => c.i !== DROP_ID).map(c => c.type))

// 门户口径过滤：仅保留分类落在当前门户聚焦集内的卡片（拖入占位 DROP_ID 恒保留）。
function inPortal(c: WorkbenchCardLayout): boolean {
  if (c.i === DROP_ID) return true
  const cat = CARD_MAP[c.type]?.category
  return !!cat && portalMeta.value.cats.includes(cat)
}
const displayLayout = computed(() => layout.value.filter(inPortal))

// 栅格绑定：编辑态用全量 layout（保证拖拽/缩放/拖入双向同步），
// 非编辑态用门户过滤后的子集（只改展示口径，不污染已保存布局）。
const layoutModel = computed<WorkbenchCardLayout[]>({
  get: () => (editMode.value ? layout.value : displayLayout.value),
  set: (val) => { if (editMode.value) layout.value = val },
})

const shownByPortal = computed(() => displayLayout.value.filter(c => c.i !== DROP_ID).length)
const hiddenByPortal = computed(() =>
  layout.value.filter(c => c.i !== DROP_ID).length - shownByPortal.value,
)

const loaded = ref(false)
async function reload() {
  await load()
  loaded.value = true
}
onMounted(reload)
onActivated(reload)

async function onSave() {
  try {
    await save()
    ElMessage.success('工作台布局已保存')
  } catch { /* 拦截器已 toast */ }
}
async function onRestoreDefault() {
  resetDefault()
  try {
    await save()
    ElMessage.success('已恢复默认布局')
  } catch { /* 拦截器已 toast */ }
}

// ───────────────────────────────────────────────────────────────
// 从素材库拖入栅格（grid-layout-plus 官方 "drag from outside" 方案，
// throttle 用自写 rAF 版以免引入 lodash-es）。
// ───────────────────────────────────────────────────────────────
const wrapperRef = ref<HTMLElement>()
const gridRef = ref<any>()
const mouseAt = { x: -1, y: -1 }
let dropType = ''
let dropW = 2
let dropH = 2
const dragItem = { x: -1, y: -1, w: 2, h: 2, i: '' }

function clamp(v: number, lo: number, hi: number) { return Math.max(lo, Math.min(hi, v)) }
function syncMouse(e: MouseEvent) { mouseAt.x = e.clientX; mouseAt.y = e.clientY }

let rafId = 0
function rafThrottle(fn: () => void) {
  return () => { if (rafId) return; rafId = requestAnimationFrame(() => { rafId = 0; fn() }) }
}
function inGrid(rect: DOMRect) {
  return mouseAt.x > rect.left && mouseAt.x < rect.right && mouseAt.y > rect.top && mouseAt.y < rect.bottom
}

function onLibDragStart(type: string) {
  const m = CARD_MAP[type]
  if (!m) return
  dropType = type
  dropW = clamp(m.defaultSize.w, m.minSize.w, Math.min(m.maxSize.w, 12))
  dropH = clamp(m.defaultSize.h, m.minSize.h, m.maxSize.h)
  Object.assign(dragItem, { x: -1, y: -1, w: dropW, h: dropH, i: '' })
}

const onLibDrag = rafThrottle(() => {
  if (!dropType) return
  const rect = wrapperRef.value?.getBoundingClientRect()
  const grid = gridRef.value
  if (!rect || !grid) return
  const over = inGrid(rect)

  if (over && !layout.value.find(it => it.i === DROP_ID)) {
    layout.value.push({ i: DROP_ID, type: dropType, x: (layout.value.length * 2) % 12, y: layout.value.length + 12, w: dropW, h: dropH })
  }
  const idx = layout.value.findIndex(it => it.i === DROP_ID)
  if (idx === -1) return

  const item = grid.getItem?.(DROP_ID)
  if (!item) return
  try { item.wrapper.style.display = 'none' } catch { /* ignore */ }
  Object.assign(item.state, { top: mouseAt.y - rect.top, left: mouseAt.x - rect.left })
  const pos = item.calcXY(mouseAt.y - rect.top, mouseAt.x - rect.left)

  if (over) {
    grid.dragEvent('dragstart', DROP_ID, pos.x, pos.y, dropH, dropW)
    dragItem.i = String(idx)
    dragItem.x = layout.value[idx].x
    dragItem.y = layout.value[idx].y
  } else {
    grid.dragEvent('dragend', DROP_ID, pos.x, pos.y, dropH, dropW)
    layout.value = layout.value.filter(it => it.i !== DROP_ID)
  }
})

function onLibDragEnd() {
  if (!dropType) return
  const rect = wrapperRef.value?.getBoundingClientRect()
  const grid = gridRef.value
  const idx = layout.value.findIndex(it => it.i === DROP_ID)
  if (rect && grid && idx !== -1 && inGrid(rect)) {
    grid.dragEvent('dragend', DROP_ID, dragItem.x, dragItem.y, dropH, dropW)
    const dropped = layout.value[idx]
    const x = dropped.x, y = dropped.y, w = dropped.w, h = dropped.h
    const type = dropType
    layout.value = layout.value.filter(it => it.i !== DROP_ID)
    if (!layout.value.some(it => it.type === type)) {
      layout.value.push({ i: type, type, x, y, w, h })
    }
  } else if (idx !== -1) {
    layout.value = layout.value.filter(it => it.i !== DROP_ID)
  }
  dropType = ''
  if (rafId) { cancelAnimationFrame(rafId); rafId = 0 }
}

onMounted(() => document.addEventListener('dragover', syncMouse))
onBeforeUnmount(() => document.removeEventListener('dragover', syncMouse))
</script>

<style scoped lang="scss">
@use '@/styles/variables.scss' as *;

.workbench { display: flex; flex-direction: column; gap: $sp-5; }

// Hero
.hero {
  position: relative;
  padding: $sp-6 $sp-8;
  display: flex; align-items: center; justify-content: space-between;
  color: #fff;
  overflow: hidden;
  border: none;
}
.hero-bg {
  position: absolute; inset: 0;
  background: $gradient-ocean;
  z-index: 0;
  &::after {
    content: '';
    position: absolute; inset: 0;
    background:
      radial-gradient(circle at 90% 0%, rgba(34,211,238,0.35), transparent 40%),
      radial-gradient(circle at 0% 100%, rgba(99,102,241,0.5), transparent 50%);
    filter: blur(20px);
  }
}
.hero-text { position: relative; z-index: 1; }
.hero-meta { position: relative; z-index: 1; display: flex; align-items: center; gap: $sp-4; font-size: $fs-sm; opacity: 0.92; flex-wrap: wrap; justify-content: flex-end; }
.meta-item { display: flex; align-items: center; gap: $sp-2; }
.greet { font-size: $fs-2xl; font-weight: 600; }
.sub   { margin-top: $sp-2; opacity: 0.85; font-size: $fs-sm; }
.hero-edit-btn {
  background: rgba(255, 255, 255, 0.16);
  border-color: rgba(255, 255, 255, 0.4);
  color: #fff;
  &:hover, &:focus { background: rgba(255, 255, 255, 0.28); border-color: #fff; color: #fff; }
  &.el-button--primary { background: rgba(255, 255, 255, 0.92); color: var(--brand-primary); border-color: transparent; }
  &.el-button--primary:hover { background: #fff; color: var(--brand-primary); }
}
.hero-editing-tag {
  display: inline-flex; align-items: center; gap: $sp-2;
  padding: 5px $sp-3;
  font-size: $fs-sm;
  background: rgba(255, 255, 255, 0.18);
  border-radius: $radius-full;
}

// 门户切换器（Hero 内，半透明玻璃风以贴合渐变底）
.portal-switch {
  margin-top: $sp-4;
  .ps-icon { margin-right: 4px; vertical-align: -2px; }
  :deep(.el-radio-button__inner) {
    background: rgba(255, 255, 255, 0.14);
    border-color: rgba(255, 255, 255, 0.3);
    color: #fff;
    box-shadow: none;
    transition: background $dur-base $ease;
    &:hover { background: rgba(255, 255, 255, 0.26); color: #fff; }
  }
  :deep(.el-radio-button:first-child .el-radio-button__inner) { border-left-color: rgba(255, 255, 255, 0.3); }
  :deep(.el-radio-button__original-radio:checked + .el-radio-button__inner) {
    background: rgba(255, 255, 255, 0.92);
    border-color: transparent;
    color: var(--brand-primary);
    box-shadow: none;
  }
}

// 门户维度提示条
.wb-portal-hint {
  display: flex; align-items: center; gap: $sp-2; flex-wrap: wrap;
  padding: $sp-2 $sp-4;
  border-radius: $radius-md;
  font-size: $fs-sm;
  color: var(--text-secondary);
  background: var(--bg-page);
  border: 1px solid var(--border-light);
  border-left: 3px solid var(--brand-primary);
  strong { color: var(--text-primary); }
  .wb-portal-hidden {
    margin-left: auto;
    color: var(--text-tertiary);
    font-size: $fs-xs;
  }
}

// 编辑提示
.wb-edit-hint {
  display: flex; align-items: center; gap: $sp-2;
  padding: $sp-3 $sp-4;
  background: color-mix(in srgb, var(--brand-primary) 8%, transparent);
  border: 1px dashed color-mix(in srgb, var(--brand-primary) 40%, transparent);
  border-radius: $radius-md;
  color: var(--brand-primary);
  font-size: $fs-sm;
}

// 栅格容器
.wb-grid-wrap { position: relative; min-height: 120px; }
.wb-grid-wrap.editing {
  min-height: 60vh;
  border-radius: $radius-lg;
  background:
    linear-gradient(var(--bg-page) 0 0) padding-box,
    repeating-linear-gradient(45deg, transparent, transparent 10px, color-mix(in srgb, var(--brand-primary) 6%, transparent) 10px, color-mix(in srgb, var(--brand-primary) 6%, transparent) 20px);
}

// 拖入占位
.wb-drop-ph {
  height: 100%;
  display: grid; place-items: center;
  border: 2px dashed var(--brand-primary);
  border-radius: $radius-lg;
  background: color-mix(in srgb, var(--brand-primary) 10%, transparent);
  color: var(--brand-primary);
  font-size: $fs-sm; font-weight: 600;
}

// 空态
.wb-empty {
  position: absolute; inset: 0;
  display: grid; place-items: center;
}

// grid-layout-plus 视觉打磨
:deep(.vgl-item:not(.vgl-item--placeholder)) {
  transition: transform $dur-base $ease, width $dur-base $ease, height $dur-base $ease;
}
:deep(.vgl-item--placeholder) {
  background: var(--brand-primary);
  opacity: 0.16;
  border-radius: $radius-lg;
}
:deep(.vgl-item--resizing) { opacity: 0.85; }
:deep(.vgl-item__resizer) { z-index: 2; }
</style>
