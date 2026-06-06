<template>
  <div class="big-screen">
    <!-- 标题栏 -->
    <header class="bs-header">
      <div class="logo">
        {{ app.appName }} · 流程数据大屏
      </div>
      <div class="meta">
        <span class="clock">{{ clock }}</span>
        <span
          class="status"
          :class="{ live: sseConnected }"
        >●&nbsp;{{ sseConnected ? 'SSE 实时' : '断开' }}</span>
        <el-button
          size="small"
          plain
          @click="$router.push('/portal')"
        >
          退出大屏
        </el-button>
      </div>
    </header>

    <!-- 核心 KPI -->
    <section class="kpi-row">
      <div
        v-for="k in kpis"
        :key="k.label"
        class="kpi"
        :style="{ '--c': k.color }"
      >
        <div class="kn">
          <span class="num">{{ k.value }}</span><span class="unit">{{ k.unit }}</span>
        </div>
        <div class="kl">
          {{ k.label }}
        </div>
      </div>
    </section>

    <!-- 主网格 -->
    <section class="grid-row">
      <div class="card">
        <div class="card-title">
          各流程发起量
        </div>
        <v-chart
          :option="byProcessOpt"
          :autoresize="{ throttle: 300 }"
          style="height:100%"
        />
      </div>
      <div class="card">
        <div class="card-title">
          各流程通过分布
        </div>
        <v-chart
          :option="pieOpt"
          :autoresize="{ throttle: 300 }"
          style="height:100%"
        />
      </div>
      <div class="card">
        <div class="card-title">
          月度发起趋势
        </div>
        <v-chart
          :option="monthlyOpt"
          :autoresize="{ throttle: 300 }"
          style="height:100%"
        />
      </div>
    </section>

    <section class="grid-row">
      <div class="card">
        <div class="card-title">
          Top 5 申请人
        </div>
        <v-chart
          :option="topOpt"
          :autoresize="{ throttle: 300 }"
          style="height:100%"
        />
      </div>
      <div class="card card-wide">
        <div class="card-title">
          最近事件流（实时滚动 · 每 5 秒刷新）
        </div>
        <div class="evt-list">
          <transition-group name="evt">
            <div
              v-for="e in stats.recentEvents"
              :key="`${e.routingKey}-${e.consumedAt}`"
              class="evt"
              :class="evtClass(e.routingKey)"
            >
              <span class="evt-time">{{ shortTime(e.consumedAt) }}</span>
              <el-tag
                size="small"
                :type="evtTagType(e.routingKey)"
                effect="dark"
              >
                {{ e.routingKey }}
              </el-tag>
              <span class="evt-proc">{{ e.processKey || '—' }}</span>
              <span class="evt-biz">{{ e.businessKey || '—' }}</span>
            </div>
          </transition-group>
        </div>
      </div>
    </section>
  </div>
</template>

<script setup lang="ts">
import { computed, onMounted, onBeforeUnmount, reactive, ref } from 'vue'
import { use } from 'echarts/core'
import { CanvasRenderer } from 'echarts/renderers'
import { BarChart, PieChart, LineChart } from 'echarts/charts'
import { TitleComponent, TooltipComponent, GridComponent, LegendComponent } from 'echarts/components'
import VChart from 'vue-echarts'
import http from '@/api/client'
import { useAppStore } from '@/stores/app'

const app = useAppStore()

use([CanvasRenderer, BarChart, PieChart, LineChart, TitleComponent, TooltipComponent, GridComponent, LegendComponent])

interface StatCount { label: string; count: number }
interface RecentEvent { routingKey: string; processKey?: string; businessKey?: string; consumedAt: string }
interface Stats {
  totalStarted: number; totalApproved: number; totalRejected: number; approvalRate: number
  byProcess: StatCount[]; approvedByProcess: StatCount[]; monthlyStarted: StatCount[]
  topApplicants: StatCount[]; recentEvents: RecentEvent[]
}

const stats = reactive<Stats>({
  totalStarted: 0, totalApproved: 0, totalRejected: 0, approvalRate: 0,
  byProcess: [], approvedByProcess: [], monthlyStarted: [], topApplicants: [], recentEvents: [],
})

const clock = ref('')
const sseConnected = ref(false)
let timer: any = null
let es: EventSource | null = null

async function loadOnce() {
  try {
    const r = await http.get<any, Stats>('/admin/stats')
    Object.assign(stats, r)
  } catch { /* */ }
}

function connectSse() {
  // SSE 不带 Authorization 头（EventSource API 限制），用 query 透传 token
  const token = localStorage.getItem('oa.token') || ''
  const url = `/api/v1/admin/stats/stream?token=${encodeURIComponent(token)}`
  try { es?.close() } catch { /* */ }
  es = new EventSource(url, { withCredentials: false })
  es.addEventListener('open', () => { sseConnected.value = true })
  es.addEventListener('error', () => { sseConnected.value = false })
  es.addEventListener('stats', (ev: MessageEvent) => {
    try { Object.assign(stats, JSON.parse(ev.data)) } catch { /* */ }
  })
}

function updateClock() {
  const d = new Date()
  const pad = (n: number) => n.toString().padStart(2, '0')
  clock.value = `${d.getFullYear()}-${pad(d.getMonth()+1)}-${pad(d.getDate())} ${pad(d.getHours())}:${pad(d.getMinutes())}:${pad(d.getSeconds())}`
}

onMounted(() => {
  loadOnce()
  connectSse()
  updateClock()
  timer = setInterval(updateClock, 1000)
})
onBeforeUnmount(() => {
  clearInterval(timer)
  try { es?.close() } catch { /* */ }
})

const kpis = computed(() => [
  { label: '累计发起', value: stats.totalStarted,  unit: ' 笔', color: '#3b82f6' },
  { label: '审批通过', value: stats.totalApproved, unit: ' 笔', color: '#10b981' },
  { label: '驳回',     value: stats.totalRejected, unit: ' 笔', color: '#ef4444' },
  { label: '通过率',   value: stats.approvalRate,  unit: ' %', color: '#f59e0b' },
])

const darkText = '#cbd5e1'

const byProcessOpt = computed(() => ({
  tooltip: { trigger: 'axis' },
  grid: { left: 50, right: 16, top: 20, bottom: 40 },
  xAxis: { type: 'category', data: stats.byProcess.map(s => s.label),
           axisLabel: { rotate: 30, color: darkText }, axisLine: { lineStyle: { color: '#334155' } } },
  yAxis: { type: 'value', axisLabel: { color: darkText }, splitLine: { lineStyle: { color: '#1e293b' } } },
  series: [{
    type: 'bar', data: stats.byProcess.map(s => s.count),
    itemStyle: {
      color: { type: 'linear', x: 0, y: 0, x2: 0, y2: 1,
        colorStops: [{ offset: 0, color: '#60a5fa' }, { offset: 1, color: '#1e3a8a' }] },
      borderRadius: [6, 6, 0, 0],
    },
    label: { show: true, position: 'top', color: darkText },
  }],
}))

const pieOpt = computed(() => ({
  tooltip: { trigger: 'item' },
  legend: { right: 0, top: 'center', orient: 'vertical', textStyle: { color: darkText } },
  series: [{
    type: 'pie', radius: ['38%', '70%'], center: ['38%', '50%'],
    avoidLabelOverlap: true,
    label: { color: darkText, formatter: '{b}\n{d}%' },
    labelLine: { lineStyle: { color: '#475569' } },
    data: stats.approvedByProcess.map(s => ({ name: s.label, value: s.count })),
  }],
}))

const monthlyOpt = computed(() => ({
  tooltip: { trigger: 'axis' },
  grid: { left: 50, right: 16, top: 20, bottom: 30 },
  xAxis: { type: 'category', data: stats.monthlyStarted.map(s => s.label),
           axisLabel: { color: darkText }, axisLine: { lineStyle: { color: '#334155' } } },
  yAxis: { type: 'value', axisLabel: { color: darkText }, splitLine: { lineStyle: { color: '#1e293b' } } },
  series: [{
    type: 'line', smooth: true, symbolSize: 8,
    data: stats.monthlyStarted.map(s => s.count),
    lineStyle: { color: '#34d399', width: 3 },
    itemStyle: { color: '#34d399' },
    areaStyle: { color: { type: 'linear', x: 0, y: 0, x2: 0, y2: 1,
      colorStops: [{ offset: 0, color: 'rgba(52,211,153,0.4)' }, { offset: 1, color: 'rgba(52,211,153,0.02)' }] } },
  }],
}))

const topOpt = computed(() => ({
  tooltip: { trigger: 'axis' },
  grid: { left: 80, right: 30, top: 20, bottom: 30 },
  xAxis: { type: 'value', axisLabel: { color: darkText }, splitLine: { lineStyle: { color: '#1e293b' } } },
  yAxis: { type: 'category', data: stats.topApplicants.map(s => s.label).reverse(),
           axisLabel: { color: darkText }, axisLine: { lineStyle: { color: '#334155' } } },
  series: [{
    type: 'bar',
    data: stats.topApplicants.map(s => s.count).reverse(),
    itemStyle: {
      color: { type: 'linear', x: 0, y: 0, x2: 1, y2: 0,
        colorStops: [{ offset: 0, color: '#fbbf24' }, { offset: 1, color: '#92400e' }] },
      borderRadius: [0, 6, 6, 0],
    },
    label: { show: true, position: 'right', color: darkText },
  }],
}))

function shortTime(t: string): string {
  if (!t) return ''
  const m = t.match(/(\d{2}:\d{2}:\d{2})/)
  return m ? m[1] : t.slice(-8)
}
function evtClass(r: string): string {
  if (r === 'flow.approved') return 'evt-ok'
  if (r === 'flow.rejected') return 'evt-no'
  if (r === 'flow.started')  return 'evt-go'
  return ''
}
function evtTagType(r: string): any {
  if (r === 'flow.approved') return 'success'
  if (r === 'flow.rejected') return 'danger'
  if (r === 'flow.started')  return 'primary'
  return 'info'
}
</script>

<style scoped lang="scss">
.big-screen {
  position: fixed; inset: 0;
  background:
    radial-gradient(ellipse at top, #1e3a8a 0%, transparent 50%),
    linear-gradient(180deg, #0f172a 0%, #020617 100%);
  color: #e2e8f0;
  display: flex; flex-direction: column;
  font-family: 'Inter', -apple-system, sans-serif;
  overflow: hidden;
  padding: 24px;
  gap: 16px;
}
.bs-header {
  display: flex; justify-content: space-between; align-items: center;
  padding: 0 8px;
  .logo {
    font-size: 30px; font-weight: 700;
    background: linear-gradient(90deg, #60a5fa, #a78bfa, #f472b6);
    -webkit-background-clip: text; background-clip: text; color: transparent;
    letter-spacing: 1px;
  }
  .meta { display: flex; gap: 24px; align-items: center; font-size: 16px; color: #94a3b8; }
  .clock { font-family: 'JetBrains Mono', monospace; }
  .status { color: #ef4444; transition: color 0.3s; }
  .status.live { color: #10b981; animation: pulse 1.5s infinite; }
  @keyframes pulse { 0%,100% { opacity: 1; } 50% { opacity: 0.4; } }
}

.kpi-row {
  display: grid; grid-template-columns: repeat(4, 1fr); gap: 16px;
}
.kpi {
  background: rgba(15, 23, 42, 0.6);
  border: 1px solid rgba(148, 163, 184, 0.15);
  border-left: 4px solid var(--c);
  border-radius: 10px;
  padding: 18px 24px;
  backdrop-filter: blur(6px);
  .kn { display: flex; align-items: baseline; gap: 4px; }
  .num { font-size: 44px; font-weight: 700; color: var(--c);
         font-family: 'JetBrains Mono', monospace; }
  .unit { font-size: 16px; color: #94a3b8; }
  .kl { font-size: 14px; color: #94a3b8; margin-top: 4px; }
}

.grid-row {
  display: grid; grid-template-columns: 1fr 1fr 1fr;
  gap: 16px; flex: 1; min-height: 0;
}
.card {
  background: rgba(15, 23, 42, 0.6);
  border: 1px solid rgba(148, 163, 184, 0.15);
  border-radius: 10px;
  padding: 16px;
  display: flex; flex-direction: column;
  min-height: 0;
  &.card-wide { grid-column: span 2; }
}
.card-title {
  font-size: 14px; color: #94a3b8;
  padding-bottom: 8px; margin-bottom: 8px;
  border-bottom: 1px dashed rgba(148, 163, 184, 0.2);
  letter-spacing: 0.5px;
}

.evt-list { flex: 1; overflow-y: auto; min-height: 0;
  display: flex; flex-direction: column; gap: 6px; padding-right: 6px;
  &::-webkit-scrollbar { width: 4px; }
  &::-webkit-scrollbar-thumb { background: #475569; border-radius: 2px; }
}
.evt {
  display: grid; grid-template-columns: 80px 130px 1fr 1fr;
  gap: 12px; align-items: center;
  padding: 6px 8px; border-radius: 6px;
  background: rgba(30, 41, 59, 0.4);
  font-size: 13px;
  &.evt-ok { border-left: 3px solid #10b981; }
  &.evt-no { border-left: 3px solid #ef4444; }
  &.evt-go { border-left: 3px solid #3b82f6; }
  .evt-time { font-family: 'JetBrains Mono', monospace; color: #94a3b8; }
  .evt-proc { color: #cbd5e1; }
  .evt-biz  { color: #94a3b8; font-family: 'JetBrains Mono', monospace; }
}
.evt-enter-active, .evt-leave-active { transition: all 0.5s ease; }
.evt-enter-from { opacity: 0; transform: translateX(-20px); }
.evt-leave-to   { opacity: 0; transform: translateX(20px); }
</style>
