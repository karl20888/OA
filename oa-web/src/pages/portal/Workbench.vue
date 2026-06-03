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
      </div>
    </section>

    <!-- ── 4 KPI ── -->
    <section class="kpis">
      <div
        v-for="k in kpis"
        :key="k.label"
        class="kpi oa-card"
        :style="{ '--accent': k.color }"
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
          <div class="kpi-delta up">
            <el-icon :size="12">
              <CaretTop />
            </el-icon>
            实时
            <span class="kpi-period">/ {{ today }}</span>
          </div>
        </div>
      </div>
    </section>

    <!-- ── 主网格：左趋势图 / 右公告 + 快捷 ── -->
    <section class="main-grid">
      <div class="oa-card chart-card">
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
      </div>

      <div class="side-stack">
        <!-- 公告 -->
        <div class="oa-card">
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
        </div>

        <!-- 快捷应用 -->
        <div class="oa-card">
          <div class="oa-card-header">
            <div class="title">
              快捷应用
            </div>
            <a
              class="more"
              @click="customDialog = true"
            >自定义</a>
          </div>
          <div class="quick-apps">
            <div
              v-for="a in visibleApps"
              :key="a.label"
              class="qa"
              :style="{ '--c1': a.c1, '--c2': a.c2 }"
              @click="goApply()"
            >
              <el-icon
                :size="20"
                class="qa-icon"
              >
                <component :is="a.icon" />
              </el-icon>
              <div class="qa-label">
                {{ a.label }}
              </div>
            </div>
            <div
              v-if="!visibleApps.length"
              class="qa-empty"
            >
              点击右上角"自定义"添加快捷入口
            </div>
          </div>
        </div>
      </div>
    </section>

    <!-- ── 待办表 ── -->
    <section class="oa-card todo-card">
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
              @click="goDetail()"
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
              @click="onApprove(row)"
            >
              同意
            </el-button>
            <el-button
              size="small"
              type="danger"
              plain
              @click="onReject(row)"
            >
              拒绝
            </el-button>
          </template>
        </el-table-column>
      </el-table>
    </section>

    <!-- 快捷应用自定义弹窗 -->
    <el-dialog
      v-model="customDialog"
      title="自定义快捷应用"
      width="420px"
    >
      <p class="custom-tip">
        勾选要在工作台显示的快捷入口：
      </p>
      <el-checkbox-group v-model="selectedApps">
        <el-checkbox
          v-for="a in quickApps"
          :key="a.flowKey"
          :value="a.flowKey"
        >
          {{ a.label }}
        </el-checkbox>
      </el-checkbox-group>
      <template #footer>
        <el-button @click="customDialog = false">
          取消
        </el-button>
        <el-button
          type="primary"
          @click="saveCustom"
        >
          保存
        </el-button>
      </template>
    </el-dialog>
  </div>
</template>

<script setup lang="ts">
import { computed, ref, markRaw, reactive, onActivated, watch } from 'vue'
import http from '@/api/client'
import { useRouter } from 'vue-router'
import { use } from 'echarts/core'
import { CanvasRenderer } from 'echarts/renderers'
import { LineChart, BarChart } from 'echarts/charts'
import {
  GridComponent, TooltipComponent, LegendComponent, TitleComponent,
} from 'echarts/components'
import VChart from 'vue-echarts'
import dayjs from 'dayjs'
import {
  Calendar, CaretTop, CaretBottom,
  Tickets, Money, Stopwatch, TrendCharts,
  Clock, Wallet, Stamp, Van, Suitcase, OfficeBuilding,
} from '@element-plus/icons-vue'
import { ElMessage, ElMessageBox } from 'element-plus'
import { useAuthStore } from '@/stores/auth'
import { flowApi, type FlowTask } from '@/api/flow'
import { notificationApi, type Notification } from '@/api/notification'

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

const kpiValues = reactive({
  todo:        0,
  started:     0,
  approved:    0,
  definitions: 0,
})

const kpis = computed(() => [
  { label: '我的待办',   value: kpiValues.todo,        unit: ' 条', icon: markRaw(Tickets),    color: '#3b82f6' },
  { label: '我发起的',   value: kpiValues.started,     unit: ' 笔', icon: markRaw(TrendCharts), color: '#10b981' },
  { label: '我已审批',   value: kpiValues.approved,    unit: ' 笔', icon: markRaw(Money),      color: '#06b6d4' },
  { label: '已部署流程', value: kpiValues.definitions, unit: ' 个', icon: markRaw(Stopwatch),  color: '#a855f7' },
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
const todos = ref<FlowTask[]>([])
const todoTotal = ref(0)
const todoLoading = ref(false)
async function loadTodos() {
  todoLoading.value = true
  try {
    const resp = await flowApi.todo({ pageSize: 20 })
    todos.value = resp.items || []
    todoTotal.value = resp.total || 0
  } catch {
    todos.value = []
    todoTotal.value = 0
  } finally {
    todoLoading.value = false
  }
}

async function onApprove(row: FlowTask) {
  try {
    const { value: comment } = await ElMessageBox.prompt('请输入审批意见（可选）', '同意', {
      confirmButtonText: '同意',
      cancelButtonText:  '取消',
      inputType: 'textarea',
      inputValue: '同意',
    })
    await flowApi.approve(row.id, comment || '同意')
    ElMessage.success('已同意')
    await Promise.all([loadTodos(), loadDashboard()])
  } catch (e: any) {
    if (e !== 'cancel' && e?.message !== 'cancel') { /* 接口错误已被拦截器提示 */ }
  }
}

async function onReject(row: FlowTask) {
  try {
    const { value: comment } = await ElMessageBox.prompt('请输入拒绝原因', '拒绝', {
      confirmButtonText: '拒绝',
      cancelButtonText:  '取消',
      inputType: 'textarea',
      inputValidator: (v) => (!!v && v.trim().length > 0) || '拒绝必须填写原因',
    })
    await flowApi.reject(row.id, comment)
    ElMessage.success('已拒绝')
    await Promise.all([loadTodos(), loadDashboard()])
  } catch (e: any) {
    if (e !== 'cancel' && e?.message !== 'cancel') { /* 错误已提示 */ }
  }
}

// ── helpers（与 flow/Todo.vue 对齐）──
function applicantOf(row: FlowTask): string {
  const v = row.variables || {}
  return v.applicantUsername || (v.applicantId != null ? `user-${v.applicantId}` : '—')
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

const quickApps = [
  { label: '请假',     icon: markRaw(Clock),    flowKey: 'leave',           c1: '#6366f1', c2: '#3b82f6' },
  { label: '报销',     icon: markRaw(Wallet),   flowKey: 'expense',         c1: '#10b981', c2: '#059669' },
  { label: '用印',     icon: markRaw(Stamp),    flowKey: 'seal-apply',      c1: '#f59e0b', c2: '#d97706' },
  { label: '用车',     icon: markRaw(Van),      flowKey: 'vehicle-apply',   c1: '#ef4444', c2: '#dc2626' },
  { label: '出差',     icon: markRaw(Suitcase), flowKey: 'business-trip',   c1: '#8b5cf6', c2: '#7c3aed' },
  { label: '合同审批', icon: markRaw(OfficeBuilding), flowKey: 'contract-approve', c1: '#06b6d4', c2: '#0891b2' },
]

// ── 快捷应用自定义（localStorage 持久化，默认全选）──
const customDialog = ref(false)
const QUICK_KEY = 'oa.workbench.quickapps'
function loadSelectedApps(): string[] {
  try {
    const raw = localStorage.getItem(QUICK_KEY)
    if (raw) {
      const arr = JSON.parse(raw)
      if (Array.isArray(arr)) return arr
    }
  } catch { /* ignore */ }
  return quickApps.map(a => a.flowKey)
}
const selectedApps = ref<string[]>(loadSelectedApps())
const visibleApps = computed(() => quickApps.filter(a => selectedApps.value.includes(a.flowKey)))
function saveCustom() {
  localStorage.setItem(QUICK_KEY, JSON.stringify(selectedApps.value))
  customDialog.value = false
  ElMessage.success('已保存')
}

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

function goApply() {
  router.push('/flow/apply')
}
function goDetail() {
  router.push('/flow/todo')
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
.hero-meta { position: relative; z-index: 1; display: flex; gap: $sp-5; font-size: $fs-sm; opacity: 0.9; }
.meta-item { display: flex; align-items: center; gap: $sp-2; }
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
  &.up   { color: $color-success; }
  &.down { color: $color-danger; }
}
.kpi-period { color: $text-tertiary; margin-left: $sp-2; }

// 主网格
.main-grid {
  display: grid;
  grid-template-columns: 1.6fr 1fr;
  gap: $sp-4;
}
.chart-card { display: flex; flex-direction: column; }
.side-stack { display: flex; flex-direction: column; gap: $sp-4; }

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

// 快捷应用
.quick-apps {
  display: grid;
  grid-template-columns: repeat(3, 1fr);
  gap: $sp-3;
  padding: $sp-5;
}
.qa {
  display: flex; flex-direction: column; align-items: center; gap: $sp-2;
  padding: $sp-4 $sp-2;
  border-radius: $radius-md;
  cursor: pointer;
  transition: all $dur-base $ease;
  &:hover {
    background: $bg-hover;
    transform: translateY(-2px);
    box-shadow: $shadow-md;
  }
}
.qa-icon {
  width: 44px; height: 44px;
  border-radius: $radius-md;
  display: grid; place-items: center;
  background: linear-gradient(135deg, var(--c1), var(--c2));
  color: #fff;
  box-shadow: 0 4px 10px color-mix(in srgb, var(--c1) 35%, transparent);
}
.qa-label { font-size: $fs-xs; color: $text-secondary; }
.qa-empty {
  grid-column: 1 / -1;
  text-align: center;
  color: $text-tertiary;
  font-size: $fs-xs;
  padding: $sp-4 0;
}
.notice-empty {
  padding: $sp-6 $sp-5;
  text-align: center;
  color: $text-tertiary;
  font-size: $fs-sm;
}
.custom-tip {
  margin: 0 0 $sp-3;
  color: $text-secondary;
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
  .main-grid { grid-template-columns: 1fr; }
}
</style>
