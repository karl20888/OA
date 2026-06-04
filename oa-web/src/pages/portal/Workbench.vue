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
          今天是 {{ today }}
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
        <template v-else>
          <el-button
            class="hero-edit-btn"
            size="small"
            type="primary"
            :loading="savingLayout"
            :icon="Check"
            @click="saveLayout"
          >
            保存布局
          </el-button>
          <el-button
            class="hero-edit-btn"
            size="small"
            :icon="Close"
            @click="cancelEdit"
          >
            取消
          </el-button>
        </template>
      </div>
    </section>

    <!-- ── 编辑布局面板：拖拽手柄 + 显隐开关 + 上移/下移 ── -->
    <section
      v-if="editMode"
      class="oa-card layout-editor"
    >
      <div class="oa-card-header">
        <div>
          <div class="title">
            自定义工作台布局
          </div>
          <div class="subtitle">
            拖动手柄排序，或用上移/下移微调；关闭开关即隐藏该区块。Hero 问候栏固定不可调。
          </div>
        </div>
      </div>
      <ul class="le-list">
        <li
          v-for="(b, idx) in draftBlocks"
          :key="b.key"
          class="le-item"
          :class="{ 'le-dragging': dragIndex === idx, 'le-hidden': !b.visible }"
          draggable="true"
          @dragstart="onDragStart(idx)"
          @dragover.prevent="onDragOver(idx)"
          @drop.prevent="onDrop(idx)"
          @dragend="onDragEnd"
        >
          <span
            class="le-handle"
            title="拖动排序"
          >
            <el-icon><Rank /></el-icon>
          </span>
          <span class="le-name">{{ blockTitle(b.key) }}</span>
          <div class="le-ctl">
            <el-button
              size="small"
              text
              :icon="ArrowUpBold"
              :disabled="idx === 0"
              title="上移"
              @click="moveUp(idx)"
            />
            <el-button
              size="small"
              text
              :icon="ArrowDownBold"
              :disabled="idx === draftBlocks.length - 1"
              title="下移"
              @click="moveDown(idx)"
            />
            <el-switch
              v-model="b.visible"
              size="small"
              inline-prompt
              active-text="显"
              inactive-text="隐"
            />
          </div>
        </li>
      </ul>
    </section>

    <!-- ── 可配置区块按用户布局渲染 ── -->
    <template
      v-for="b in renderBlocks"
      :key="b.key"
    >
      <!-- KPI 组 -->
      <section
        v-if="b.key === 'kpis'"
        class="kpis"
      >
        <div
          v-for="k in kpis"
          :key="k.label"
          class="kpi oa-card kpi-clickable"
          :style="{ '--accent': k.color }"
          @click="goKpi(k.to)"
        >
          <div class="kpi-icon">
            <el-icon :size="22">
              <component :is="k.icon" />
            </el-icon>
          </div>
          <div class="kpi-body">
            <div class="kpi-label">
              {{ k.label }}
            </div>
            <div class="kpi-value">
              {{ k.value }}<span class="kpi-unit">{{ k.unit }}</span>
            </div>
            <div class="kpi-delta">
              查看详情
              <el-icon :size="12">
                <ArrowRight />
              </el-icon>
            </div>
          </div>
        </div>
      </section>

      <!-- 流程趋势图 -->
      <section
        v-else-if="b.key === 'trend'"
        class="oa-card chart-card"
      >
        <div class="oa-card-header">
          <div>
            <div class="title">
              流程发起趋势（最近 30 天）
            </div>
            <div class="subtitle">
              近 {{ rangeDays }} 天流程发起 / 完成趋势
            </div>
          </div>
          <div class="actions">
            <el-radio-group
              v-model="chartRange"
              size="small"
            >
              <el-radio-button value="7d">
                7 天
              </el-radio-button>
              <el-radio-button value="30d">
                30 天
              </el-radio-button>
              <el-radio-button value="90d">
                90 天
              </el-radio-button>
            </el-radio-group>
          </div>
        </div>
        <div class="oa-card-body">
          <v-chart
            :option="chartOption"
            :autoresize="{ throttle: 300 }"
            style="height:300px"
          />
        </div>
      </section>

      <!-- 通知公告 -->
      <section
        v-else-if="b.key === 'notices'"
        class="oa-card"
      >
        <div class="oa-card-header">
          <div class="title">
            通知公告
          </div>
          <a
            class="more"
            @click="goNotifications"
          >更多 →</a>
        </div>
        <ul
          v-if="notices.length"
          class="notice-list"
        >
          <li
            v-for="n in notices"
            :key="n.id"
            @click="goNotifications"
          >
            <el-tag
              size="small"
              :type="noticeTag(n.type).type"
              effect="plain"
            >
              {{ noticeTag(n.type).label }}
            </el-tag>
            <span class="nl-title">{{ n.title }}</span>
            <span class="nl-time">{{ noticeTime(n.createdAt) }}</span>
          </li>
        </ul>
        <div
          v-else
          class="notice-empty"
        >
          暂无通知公告
        </div>
      </section>

      <!-- 重要提醒 -->
      <ImportantAlerts
        v-else-if="b.key === 'alerts'"
      />

      <!-- 我的待办表 -->
      <section
        v-else-if="b.key === 'todo'"
        class="oa-card todo-card"
      >
        <div class="oa-card-header">
          <div>
            <div class="title">
              我的待办
            </div>
            <div class="subtitle">
              共 {{ todoTotal }} 条待处理
            </div>
          </div>
          <el-tabs
            v-model="todoTab"
            class="todo-tabs"
          >
            <el-tab-pane
              label="全部"
              name="all"
            />
            <el-tab-pane
              label="今日"
              name="today"
            />
            <el-tab-pane
              label="本周"
              name="week"
            />
            <el-tab-pane
              label="逾期"
              name="overdue"
            />
          </el-tabs>
        </div>
        <el-table
          v-loading="todoLoading"
          :data="filteredTodos"
          stripe
          size="default"
          empty-text="暂无待办任务（可去 流程目录 发起一笔流程）"
        >
          <el-table-column
            type="index"
            width="55"
            label="#"
          />
          <el-table-column
            label="标题"
            min-width="260"
          >
            <template #default="{ row }">
              <a
                class="td-title"
                @click="openDrawer(row)"
              >{{ row.processName || row.processKey }} · {{ row.name }}</a>
            </template>
          </el-table-column>
          <el-table-column
            label="类型"
            width="130"
          >
            <template #default="{ row }">
              <el-tag
                size="small"
                type="primary"
                effect="plain"
              >
                {{ row.processKey }}
              </el-tag>
            </template>
          </el-table-column>
          <el-table-column
            label="发起人"
            width="140"
          >
            <template #default="{ row }">
              {{ applicantOf(row) }}
            </template>
          </el-table-column>
          <el-table-column
            label="当前节点"
            width="160"
          >
            <template #default="{ row }">
              {{ row.name }}
            </template>
          </el-table-column>
          <el-table-column
            label="创建时间"
            width="170"
          >
            <template #default="{ row }">
              {{ fmtTime(row.createTime) }}
            </template>
          </el-table-column>
          <el-table-column
            label="耗时"
            width="90"
          >
            <template #default="{ row }">
              <el-tag
                size="small"
                :type="elapsedHours(row) > 24 ? 'danger' : 'success'"
                effect="plain"
              >
                {{ elapsedHours(row) }} h
              </el-tag>
            </template>
          </el-table-column>
          <el-table-column
            label="操作"
            width="160"
            align="center"
            fixed="right"
          >
            <template #default="{ row }">
              <el-button
                size="small"
                type="primary"
                plain
                @click="actions.approve(row)"
              >
                同意
              </el-button>
              <el-button
                size="small"
                type="danger"
                plain
                @click="actions.reject(row)"
              >
                拒绝
              </el-button>
            </template>
          </el-table-column>
        </el-table>
      </section>
    </template>

    <!-- 待办审批抽屉 -->
    <ApprovalDrawer
      v-model:visible="drawerVisible"
      :instance-id="drawerInstanceId"
      :task-id="drawerTaskId"
      mode="act"
      @done="onDrawerDone"
    />
  </div>
</template>

<script setup lang="ts">
import { computed, ref, markRaw, reactive, onActivated, watch } from 'vue'
import http from '@/api/client'
import { useRouter } from 'vue-router'
import { ElMessage } from 'element-plus'
import { use } from 'echarts/core'
import { CanvasRenderer } from 'echarts/renderers'
import { LineChart, BarChart } from 'echarts/charts'
import {
  GridComponent, TooltipComponent, LegendComponent, TitleComponent,
} from 'echarts/components'
import VChart from 'vue-echarts'
import dayjs from 'dayjs'
import {
  Calendar, ArrowRight,
  Tickets, Money, Stopwatch, TrendCharts,
  Operation, Check, Close, Rank, ArrowUpBold, ArrowDownBold,
} from '@element-plus/icons-vue'
import { useAuthStore } from '@/stores/auth'
import { flowApi, type FlowTask } from '@/api/flow'
import { notificationApi, type Notification } from '@/api/notification'
import { profileApi, type Preferences, type WorkbenchBlockLayout } from '@/api/profile'
import ImportantAlerts from '@/components/workbench/ImportantAlerts.vue'
import ApprovalDrawer from '@/components/flow/ApprovalDrawer.vue'
import { useTaskActions } from '@/composables/useTaskActions'
import { useUserNames } from '@/composables/useUserNames'

use([CanvasRenderer, LineChart, BarChart, GridComponent, TooltipComponent, LegendComponent, TitleComponent])

const auth = useAuthStore()
const router = useRouter()
const now = new Date()

const hh = now.getHours()
const greeting = hh < 6 ? '凌晨好' : hh < 12 ? '早上好' : hh < 14 ? '中午好' : hh < 18 ? '下午好' : '晚上好'
const today = dayjs(now).format('YYYY 年 MM 月 DD 日 dddd')
const daysToWeekend = (() => {
  const w = now.getDay()
  return w === 0 ? 0 : 6 - w
})()

// ─────────────────────────────────────────────────────────────
// 工作台拖拽自定义布局（需求 3.3）
// Hero 问候栏固定不可配；下列区块可排序 / 显隐，持久化到用户偏好。
// ─────────────────────────────────────────────────────────────
interface BlockMeta { key: string; title: string; order: number }
const BLOCKS: BlockMeta[] = [
  { key: 'kpis',    title: '关键指标卡 (KPI)', order: 0 },
  { key: 'trend',   title: '流程发起趋势图',   order: 1 },
  { key: 'notices', title: '通知公告',         order: 2 },
  { key: 'alerts',  title: '重要提醒',         order: 3 },
  { key: 'todo',    title: '我的待办',         order: 4 },
]
const BLOCK_TITLE: Record<string, string> = Object.fromEntries(BLOCKS.map(b => [b.key, b.title]))
function blockTitle(key: string): string { return BLOCK_TITLE[key] || key }

/** 默认布局：全部显示、按 BLOCKS 原序。 */
function defaultLayout(): WorkbenchBlockLayout[] {
  return BLOCKS.map(b => ({ key: b.key, visible: true, order: b.order }))
}

/** 把后端持久化的布局规整到当前 BLOCKS 全集：补齐新增区块、剔除失效 key。 */
function normalizeLayout(saved?: WorkbenchBlockLayout[] | null): WorkbenchBlockLayout[] {
  if (!Array.isArray(saved) || !saved.length) return defaultLayout()
  const byKey = new Map(saved.map(s => [s.key, s]))
  const known = BLOCKS.map((b) => {
    const s = byKey.get(b.key)
    return {
      key: b.key,
      visible: s ? s.visible !== false : true,
      order: s && typeof s.order === 'number' ? s.order : b.order,
    }
  })
  return [...known].sort((a, b) => a.order - b.order)
}

// 生效布局（展示态）
const layout = ref<WorkbenchBlockLayout[]>(defaultLayout())
// 渲染列表：仅 visible，按 order 升序
const renderBlocks = computed(() =>
  [...layout.value].filter(b => b.visible).sort((a, b) => a.order - b.order),
)

// ── 编辑态 ──
const editMode = ref(false)
const savingLayout = ref(false)
// 编辑草稿（按当前显示顺序排列，含隐藏项）；保存才回写 layout
const draftBlocks = ref<WorkbenchBlockLayout[]>([])

function enterEdit() {
  // 按 order 排好的草稿副本（含隐藏区块，便于重新打开）
  draftBlocks.value = [...layout.value].sort((a, b) => a.order - b.order).map(b => ({ ...b }))
  editMode.value = true
}
function cancelEdit() {
  editMode.value = false
  dragIndex.value = -1
}

/** 把草稿按当前数组先后顺序重排 order（0..n），并写回展示布局。 */
function syncDraftOrder() {
  draftBlocks.value.forEach((b, i) => { b.order = i })
}
function moveUp(idx: number) {
  if (idx <= 0) return
  const arr = draftBlocks.value
  ;[arr[idx - 1], arr[idx]] = [arr[idx], arr[idx - 1]]
  syncDraftOrder()
}
function moveDown(idx: number) {
  const arr = draftBlocks.value
  if (idx >= arr.length - 1) return
  ;[arr[idx + 1], arr[idx]] = [arr[idx], arr[idx + 1]]
  syncDraftOrder()
}

// 原生 HTML5 拖拽
const dragIndex = ref(-1)
function onDragStart(idx: number) { dragIndex.value = idx }
function onDragOver(idx: number) {
  const from = dragIndex.value
  if (from === -1 || from === idx) return
  const arr = draftBlocks.value
  const [moved] = arr.splice(from, 1)
  arr.splice(idx, 0, moved)
  dragIndex.value = idx
}
function onDrop(_idx: number) { syncDraftOrder() }
function onDragEnd() { dragIndex.value = -1; syncDraftOrder() }

async function saveLayout() {
  syncDraftOrder()
  const next = draftBlocks.value.map(b => ({ key: b.key, visible: b.visible, order: b.order }))
  savingLayout.value = true
  try {
    // 后端 update_prefs 整体替换 prefs，故先取全量再并入 workbenchLayout，避免清空其它偏好。
    let base: Partial<Preferences> = {}
    try { base = await profileApi.getPreferences() } catch { /* 取不到则只发布局 */ }
    await profileApi.updatePreferences({ ...base, workbenchLayout: next })
    layout.value = normalizeLayout(next)
    editMode.value = false
    dragIndex.value = -1
    ElMessage.success('工作台布局已保存')
  } catch {
    /* 拦截器已 toast */
  } finally {
    savingLayout.value = false
  }
}

async function loadLayout() {
  try {
    const p = await profileApi.getPreferences()
    layout.value = normalizeLayout(p?.workbenchLayout)
  } catch {
    layout.value = defaultLayout()
  }
}

const kpiValues = reactive({
  todo:        0,
  started:     0,
  approved:    0,
  definitions: 0,
})

const kpis = computed(() => [
  { label: '我的待办',   value: kpiValues.todo,        unit: ' 条', icon: markRaw(Tickets),    color: '#3b82f6', to: '/flow/todo' },
  { label: '我发起的',   value: kpiValues.started,     unit: ' 笔', icon: markRaw(TrendCharts), color: '#10b981', to: '/flow/started' },
  { label: '我已审批',   value: kpiValues.approved,    unit: ' 笔', icon: markRaw(Money),      color: '#06b6d4', to: '/flow/my-approved' },
  { label: '已部署流程', value: kpiValues.definitions, unit: ' 个', icon: markRaw(Stopwatch),  color: '#a855f7', to: '/flow/definitions' },
])

async function loadDashboard() {
  try {
    const r = await http.get<any, any>('/flow/dashboard')
    kpiValues.todo        = Number(r.todoCount        || 0)
    kpiValues.started     = Number(r.startedCount     || 0)
    kpiValues.approved    = Number(r.approvedCount    || 0)
    kpiValues.definitions = Number(r.definitionsCount || 0)
  } catch { /* 拦截器已 toast */ }
}

// ── 我的待办（真实 Flowable 数据，复用 flow/Todo.vue 逻辑）──
const { nameOf, preload } = useUserNames()
const todos = ref<FlowTask[]>([])
const todoTotal = ref(0)
const todoLoading = ref(false)
async function loadTodos() {
  todoLoading.value = true
  try {
    const resp = await flowApi.todo({ pageSize: 20 })
    todos.value = resp.items || []
    todoTotal.value = resp.total || 0
    // 预取发起人姓名（变量里只有 applicantId 时用 nameOf 惰性补齐）
    preload(todos.value.map((t) => t.variables?.applicantId).filter((x) => x != null))
  } catch {
    todos.value = []
    todoTotal.value = 0
  } finally {
    todoLoading.value = false
  }
}

// 待办审批抽屉
const drawerVisible    = ref(false)
const drawerInstanceId = ref<string>('')
const drawerTaskId     = ref<string>('')
function openDrawer(row: FlowTask) {
  drawerInstanceId.value = row.processInstanceId
  drawerTaskId.value     = row.id
  drawerVisible.value    = true
}
async function onDrawerDone() {
  await Promise.all([loadTodos(), loadDashboard()])
}

// 行内同意/拒绝收敛到公共 composable（不预填、与 flow/Todo.vue 统一）。
// 行内仅同意/拒绝（无转办/退回），故无需挂 UserPicker / 退回 dialog。
const actions = useTaskActions(onDrawerDone)

// ── helpers（与 flow/Todo.vue 对齐）──
function applicantOf(row: FlowTask): string {
  const v = row.variables || {}
  return v.applicantUsername || (v.applicantId != null ? nameOf(v.applicantId) : '—')
}
function fmtTime(t?: string): string {
  if (!t) return '—'
  const d = dayjs(t)
  return d.isValid() ? d.format('YYYY-MM-DD HH:mm') : t
}
function elapsedHours(row: FlowTask): number {
  if (!row.createTime) return 0
  const t = new Date(row.createTime).getTime()
  if (isNaN(t)) return 0
  return Math.max(0, Math.round((Date.now() - t) / 3600_000))
}

// ── 通知公告（真实 sys_notification）──
const notices = ref<Notification[]>([])
const NOTICE_TAG: Record<string, { label: string; type: string }> = {
  flow:     { label: '流程', type: 'primary' },
  announce: { label: '公告', type: 'danger' },
  system:   { label: '系统', type: 'info' },
  todo:     { label: '待办', type: 'warning' },
}
function noticeTag(t: string) { return NOTICE_TAG[t] || { label: '通知', type: 'info' } }
function noticeTime(t: string): string {
  const d = dayjs(t)
  if (!d.isValid()) return t
  if (d.isSame(dayjs(), 'day')) return `今天 ${d.format('HH:mm')}`
  if (d.isSame(dayjs().subtract(1, 'day'), 'day')) return `昨天 ${d.format('HH:mm')}`
  return d.format('MM-DD')
}
async function loadNotices() {
  try {
    const res = await notificationApi.list({ pageNo: 1, pageSize: 5 })
    notices.value = res.records || []
  } catch { /* 拦截器已 toast */ }
}

onActivated(() => {
  loadLayout()
  loadDashboard()
  loadTodos()
  loadNotices()
  loadTrend()
})

const chartRange = ref<'7d' | '30d' | '90d'>('30d')
const rangeDays = computed(() => chartRange.value === '7d' ? 7 : chartRange.value === '30d' ? 30 : 90)

// 流程发起/完成趋势（真实 flow_event_log 按天聚合，后端已补零成连续序列）
interface TrendPoint { date: string; started: number; completed: number }
const trendData = ref<TrendPoint[]>([])
async function loadTrend() {
  try {
    const r = await http.get<any, TrendPoint[]>('/admin/stats/trend', { params: { days: rangeDays.value } })
    trendData.value = r || []
  } catch { trendData.value = [] }
}
watch(chartRange, loadTrend)

const dates = computed(() => trendData.value.map(d => dayjs(d.date).format('MM-DD')))
const series1 = computed(() => trendData.value.map(d => d.started))
const series2 = computed(() => trendData.value.map(d => d.completed))

const chartOption = computed(() => ({
  tooltip: { trigger: 'axis', backgroundColor: 'rgba(15,23,42,0.95)', textStyle: { color: '#fff' } },
  legend: { data: ['发起量', '完成量'], right: 10, top: 0, textStyle: { color: '#6b7280' } },
  grid: { left: 30, right: 20, top: 40, bottom: 30 },
  xAxis: {
    type: 'category', data: dates.value,
    axisLine: { lineStyle: { color: '#e5e7eb' } },
    axisLabel: { color: '#9ca3af', fontSize: 11 },
  },
  yAxis: {
    type: 'value',
    axisLine: { show: false },
    axisTick: { show: false },
    axisLabel: { color: '#9ca3af', fontSize: 11 },
    splitLine: { lineStyle: { color: '#f3f4f6' } },
  },
  series: [
    {
      name: '发起量', type: 'line', smooth: true, data: series1.value,
      symbol: 'none',
      lineStyle: { color: '#2563eb', width: 2.5 },
      areaStyle: {
        color: { type: 'linear', x: 0, y: 0, x2: 0, y2: 1,
          colorStops: [{ offset: 0, color: 'rgba(37,99,235,0.25)' }, { offset: 1, color: 'rgba(37,99,235,0)' }] },
      },
    },
    {
      name: '完成量', type: 'line', smooth: true, data: series2.value,
      symbol: 'none',
      lineStyle: { color: '#06b6d4', width: 2.5 },
      areaStyle: {
        color: { type: 'linear', x: 0, y: 0, x2: 0, y2: 1,
          colorStops: [{ offset: 0, color: 'rgba(6,182,212,0.20)' }, { offset: 1, color: 'rgba(6,182,212,0)' }] },
      },
    },
  ],
}))

const todoTab = ref<'all' | 'today' | 'week' | 'overdue'>('all')
const filteredTodos = computed(() => {
  const list = todos.value
  if (todoTab.value === 'today')
    return list.filter(t => dayjs(t.createTime).isSame(dayjs(), 'day'))
  if (todoTab.value === 'week')
    return list.filter(t => dayjs(t.createTime).isAfter(dayjs().subtract(7, 'day')))
  if (todoTab.value === 'overdue')
    return list.filter(t => elapsedHours(t) > 24)
  return list
})

function goKpi(to?: string) {
  if (to) router.push(to)
}
function goNotifications() {
  router.push('/notifications')
}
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
.hero-meta { position: relative; z-index: 1; display: flex; align-items: center; gap: $sp-5; font-size: $fs-sm; opacity: 0.9; }
.meta-item { display: flex; align-items: center; gap: $sp-2; }
// 编辑布局按钮：半透明白底，落在 hero 渐变上仍清晰
.hero-edit-btn {
  background: rgba(255, 255, 255, 0.16);
  border-color: rgba(255, 255, 255, 0.4);
  color: #fff;
  &:hover, &:focus { background: rgba(255, 255, 255, 0.28); border-color: #fff; color: #fff; }
  &.el-button--primary { background: rgba(255, 255, 255, 0.92); color: var(--brand-primary); border-color: transparent; }
  &.el-button--primary:hover { background: #fff; color: var(--brand-primary); }
}

// 布局编辑器
.layout-editor .oa-card-header { padding-bottom: $sp-3; }
.le-list { list-style: none; padding: 0 $sp-3 $sp-3; margin: 0; }
.le-item {
  display: flex; align-items: center; gap: $sp-3;
  padding: $sp-3 $sp-4;
  border: 1px solid var(--border-light);
  border-radius: $radius-md;
  margin-bottom: $sp-2;
  background: var(--bg-page);
  transition: box-shadow $dur-fast $ease, opacity $dur-fast $ease;
  &:last-child { margin-bottom: 0; }
  &.le-dragging { opacity: 0.5; box-shadow: $shadow-md; }
  &.le-hidden { opacity: 0.55; }
}
.le-handle {
  display: grid; place-items: center;
  cursor: grab;
  color: var(--text-tertiary);
  &:active { cursor: grabbing; }
}
.le-name { flex: 1; min-width: 0; font-size: $fs-sm; color: var(--text-primary); }
.le-ctl { display: flex; align-items: center; gap: $sp-2; }
.greet { font-size: $fs-2xl; font-weight: 600; }
.sub   { margin-top: $sp-2; opacity: 0.85; font-size: $fs-sm; }

// KPI
.kpis { display: grid; grid-template-columns: repeat(4, 1fr); gap: $sp-4; }
.kpi {
  display: flex; gap: $sp-3; padding: $sp-5;
  position: relative;
  &::before {
    content: ''; position: absolute; left: 0; top: 0; bottom: 0; width: 3px;
    background: var(--accent);
    border-radius: $radius-md 0 0 $radius-md;
  }
}
.kpi-clickable {
  cursor: pointer;
  transition: transform $dur-base $ease, box-shadow $dur-base $ease;
  &:hover { transform: translateY(-2px); box-shadow: $shadow-md; }
}
.kpi-icon {
  width: 44px; height: 44px;
  border-radius: $radius-md;
  display: grid; place-items: center;
  background: color-mix(in srgb, var(--accent) 12%, transparent);
  color: var(--accent);
  flex-shrink: 0;
}
.kpi-body { flex: 1; min-width: 0; }
.kpi-label { font-size: $fs-sm; color: $text-tertiary; }
.kpi-value {
  font-size: $fs-3xl; font-weight: 700; color: $text-primary;
  margin-top: 2px; line-height: 1.1;
}
.kpi-unit { font-size: $fs-md; font-weight: 500; color: $text-secondary; margin-left: 2px; }
.kpi-delta {
  margin-top: $sp-2;
  display: inline-flex; align-items: center; gap: 2px;
  font-size: $fs-xs;
  color: $text-tertiary;
}

// 趋势图卡（区块化后独立成行，不再与公告并排）
.chart-card { display: flex; flex-direction: column; }

// 公告
.notice-list {
  list-style: none; padding: 0; margin: 0;
  li {
    display: flex; align-items: center; gap: $sp-3;
    padding: $sp-3 $sp-5;
    border-bottom: 1px solid $border-light;
    cursor: pointer;
    transition: background $dur-fast $ease;
    &:hover { background: $bg-hover; }
    &:last-child { border-bottom: none; }
  }
  .nl-title {
    flex: 1; min-width: 0;
    overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
    color: $text-primary; font-size: $fs-sm;
  }
  .nl-time { color: $text-tertiary; font-size: $fs-xs; }
}
.more { color: var(--brand-primary); font-size: $fs-xs; cursor: pointer; }

.notice-empty {
  padding: $sp-6 $sp-5;
  text-align: center;
  color: $text-tertiary;
  font-size: $fs-sm;
}

// 待办
.todo-card .oa-card-header { padding-bottom: 0; }
.todo-tabs {
  :deep(.el-tabs__header) { margin: 0; }
  :deep(.el-tabs__nav-wrap)::after { display: none; }
}
.td-title {
  color: $text-primary;
  cursor: pointer;
  &:hover { color: var(--brand-primary); text-decoration: underline; }
}

// 响应式
@media (max-width: 1280px) {
  .kpis { grid-template-columns: repeat(2, 1fr); }
}
</style>
