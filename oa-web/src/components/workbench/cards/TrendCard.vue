<template>
  <div class="trend-card">
    <div class="trend-toolbar">
      <el-radio-group
        v-model="range"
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
    <v-chart
      :option="option"
      :autoresize="{ throttle: 300 }"
      class="trend-chart"
    />
  </div>
</template>

<script setup lang="ts">
import { ref, computed, watch, onMounted, onActivated } from 'vue'
import http from '@/api/client'
import dayjs from 'dayjs'
import { use } from 'echarts/core'
import { CanvasRenderer } from 'echarts/renderers'
import { LineChart } from 'echarts/charts'
import { GridComponent, TooltipComponent, LegendComponent } from 'echarts/components'
import VChart from 'vue-echarts'

use([CanvasRenderer, LineChart, GridComponent, TooltipComponent, LegendComponent])

interface TrendPoint { date: string; started: number; completed: number }

const range = ref<'7d' | '30d' | '90d'>('30d')
const days = computed(() => (range.value === '7d' ? 7 : range.value === '30d' ? 30 : 90))
const data = ref<TrendPoint[]>([])

async function load() {
  try {
    const r = await http.get<any, TrendPoint[]>('/admin/stats/trend', { params: { days: days.value } })
    data.value = r || []
  } catch {
    data.value = []
  }
}
watch(range, load)
onMounted(load)
onActivated(load)

const option = computed(() => ({
  tooltip: { trigger: 'axis', backgroundColor: 'rgba(15,23,42,0.95)', textStyle: { color: '#fff' } },
  legend: { data: ['发起量', '完成量'], right: 6, top: 0, textStyle: { color: '#6b7280' } },
  grid: { left: 30, right: 16, top: 32, bottom: 26 },
  xAxis: {
    type: 'category', data: data.value.map(d => dayjs(d.date).format('MM-DD')),
    axisLine: { lineStyle: { color: '#e5e7eb' } },
    axisLabel: { color: '#9ca3af', fontSize: 11 },
  },
  yAxis: {
    type: 'value', axisLine: { show: false }, axisTick: { show: false },
    axisLabel: { color: '#9ca3af', fontSize: 11 },
    splitLine: { lineStyle: { color: '#f3f4f6' } },
  },
  series: [
    {
      name: '发起量', type: 'line', smooth: true, symbol: 'none', data: data.value.map(d => d.started),
      lineStyle: { color: '#2563eb', width: 2.5 },
      areaStyle: { color: { type: 'linear', x: 0, y: 0, x2: 0, y2: 1, colorStops: [{ offset: 0, color: 'rgba(37,99,235,0.25)' }, { offset: 1, color: 'rgba(37,99,235,0)' }] } },
    },
    {
      name: '完成量', type: 'line', smooth: true, symbol: 'none', data: data.value.map(d => d.completed),
      lineStyle: { color: '#06b6d4', width: 2.5 },
      areaStyle: { color: { type: 'linear', x: 0, y: 0, x2: 0, y2: 1, colorStops: [{ offset: 0, color: 'rgba(6,182,212,0.2)' }, { offset: 1, color: 'rgba(6,182,212,0)' }] } },
    },
  ],
}))
</script>

<style scoped lang="scss">
@use '@/styles/variables.scss' as *;
.trend-card { height: 100%; display: flex; flex-direction: column; padding: $sp-3 $sp-4 $sp-4; }
.trend-toolbar { display: flex; justify-content: flex-end; margin-bottom: $sp-2; }
.trend-chart { flex: 1; min-height: 160px; width: 100%; }
</style>
