<template>
  <div
    v-loading="loading"
    class="ad-page"
  >
    <header class="page-header">
      <div>
        <h2 class="page-title">
          流程数据报表
        </h2>
        <p class="page-subtitle">
          基于 flow_event_log 实时聚合（W9 雏形；后续切预聚合宽表 rpt_*）
        </p>
      </div>
      <el-button
        :icon="Refresh"
        plain
        @click="load"
      >
        刷新
      </el-button>
    </header>

    <!-- 总览 KPI -->
    <section class="kpis">
      <div class="kpi">
        <span class="num">{{ stats.totalStarted }}</span><span class="lab">总发起</span>
      </div>
      <div class="kpi succ">
        <span class="num">{{ stats.totalApproved }}</span><span class="lab">已通过</span>
      </div>
      <div class="kpi danger">
        <span class="num">{{ stats.totalRejected }}</span><span class="lab">已拒绝</span>
      </div>
      <div class="kpi info">
        <span class="num">{{ approvalRate }}</span><span class="lab">通过率</span>
      </div>
    </section>

    <!-- 图表网格 -->
    <section class="charts">
      <div class="oa-card chart">
        <div class="chart-title">
          📊 各流程发起量
        </div>
        <v-chart
          :option="byProcessOpt"
          :autoresize="{ throttle: 300 }"
          style="height:300px"
        />
      </div>
      <div class="oa-card chart">
        <div class="chart-title">
          🥧 各流程通过分布
        </div>
        <v-chart
          :option="pieOpt"
          :autoresize="{ throttle: 300 }"
          style="height:300px"
        />
      </div>
      <div class="oa-card chart">
        <div class="chart-title">
          📈 月度发起趋势
        </div>
        <v-chart
          :option="monthlyOpt"
          :autoresize="{ throttle: 300 }"
          style="height:300px"
        />
      </div>
      <div class="oa-card chart">
        <div class="chart-title">
          🏆 Top 5 申请人
        </div>
        <v-chart
          :option="topApplicantsOpt"
          :autoresize="{ throttle: 300 }"
          style="height:300px"
        />
      </div>
    </section>
  </div>
</template>

<script setup lang="ts">
import { computed, reactive, ref, onActivated } from 'vue'
import { Refresh } from '@element-plus/icons-vue'
import { use } from 'echarts/core'
import { CanvasRenderer } from 'echarts/renderers'
import { BarChart, PieChart, LineChart } from 'echarts/charts'
import { TitleComponent, TooltipComponent, GridComponent, LegendComponent, DatasetComponent } from 'echarts/components'
import VChart from 'vue-echarts'
import http from '@/api/client'

use([CanvasRenderer, BarChart, PieChart, LineChart, TitleComponent, TooltipComponent, GridComponent, LegendComponent, DatasetComponent])

interface StatCount { label: string; count: number }
interface Stats {
  totalStarted:       number
  totalApproved:      number
  totalRejected:      number
  byProcess:          StatCount[]
  approvedByProcess:  StatCount[]
  monthlyStarted:     StatCount[]
  topApplicants:      StatCount[]
}

const loading = ref(false)
const stats = reactive<Stats>({
  totalStarted: 0, totalApproved: 0, totalRejected: 0,
  byProcess: [], approvedByProcess: [], monthlyStarted: [], topApplicants: [],
})

async function load() {
  loading.value = true
  try {
    const r = await http.get<any, Stats>('/admin/stats')
    Object.assign(stats, r)
  } finally { loading.value = false }
}
onActivated(load)

const approvalRate = computed(() => {
  const done = stats.totalApproved + stats.totalRejected
  if (!done) return '— %'
  return ((stats.totalApproved / done) * 100).toFixed(1) + ' %'
})

const byProcessOpt = computed(() => ({
  tooltip: { trigger: 'axis' },
  grid: { left: 60, right: 20, top: 20, bottom: 30 },
  xAxis: { type: 'category', data: stats.byProcess.map(s => s.label), axisLabel: { rotate: 30 } },
  yAxis: { type: 'value' },
  series: [{
    type: 'bar',
    data: stats.byProcess.map(s => s.count),
    itemStyle: { color: '#3b82f6', borderRadius: [6, 6, 0, 0] },
    label: { show: true, position: 'top' },
  }],
}))

const pieOpt = computed(() => ({
  tooltip: { trigger: 'item' },
  legend: { right: 0, top: 20, orient: 'vertical' },
  series: [{
    type: 'pie',
    radius: ['38%', '70%'],
    center: ['40%', '50%'],
    avoidLabelOverlap: true,
    label: { formatter: '{b}\n{c} ({d}%)' },
    data: stats.approvedByProcess.map(s => ({ name: s.label, value: s.count })),
  }],
}))

const monthlyOpt = computed(() => ({
  tooltip: { trigger: 'axis' },
  grid: { left: 60, right: 20, top: 20, bottom: 30 },
  xAxis: { type: 'category', data: stats.monthlyStarted.map(s => s.label) },
  yAxis: { type: 'value' },
  series: [{
    type: 'line',
    data: stats.monthlyStarted.map(s => s.count),
    smooth: true,
    areaStyle: { color: 'rgba(16,185,129,0.18)' },
    lineStyle: { color: '#10b981', width: 3 },
    itemStyle: { color: '#10b981' },
  }],
}))

const topApplicantsOpt = computed(() => ({
  tooltip: { trigger: 'axis' },
  grid: { left: 100, right: 20, top: 20, bottom: 30 },
  xAxis: { type: 'value' },
  yAxis: { type: 'category', data: stats.topApplicants.map(s => s.label).reverse() },
  series: [{
    type: 'bar',
    data: stats.topApplicants.map(s => s.count).reverse(),
    itemStyle: { color: '#f59e0b', borderRadius: [0, 6, 6, 0] },
    label: { show: true, position: 'right' },
  }],
}))
</script>

<style scoped lang="scss">
@use '@/styles/variables.scss' as *;
.ad-page { display: flex; flex-direction: column; gap: $sp-4; }
.page-header { display: flex; justify-content: space-between; align-items: center; }
.kpis { display: grid; grid-template-columns: repeat(4, 1fr); gap: $sp-4; }
.kpi {
  background: $bg-card; border-radius: $radius-lg; padding: $sp-5;
  display: flex; flex-direction: column; gap: $sp-2; box-shadow: $shadow-sm;
  border-left: 4px solid #3b82f6;
  &.succ { border-color: #10b981; }
  &.danger { border-color: #ef4444; }
  &.info { border-color: #f59e0b; }
  .num { font-size: 32px; font-weight: 700; color: $text-primary; }
  .lab { font-size: $fs-sm; color: $text-tertiary; }
}
.charts { display: grid; grid-template-columns: 1fr 1fr; gap: $sp-4; }
.chart { padding: $sp-5; }
.chart-title { font-weight: 600; margin-bottom: $sp-3; }
@media (max-width: 900px) {
  .kpis, .charts { grid-template-columns: 1fr; }
}
</style>
