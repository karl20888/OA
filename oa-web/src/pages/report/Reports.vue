<template>
  <div class="reports-page">
    <header class="page-header">
      <h2 class="page-title">
        数据报表
      </h2>
      <p class="page-subtitle">
        行政 / 人事 / 资产 / 考勤 综合统计与导出（item14）
      </p>
    </header>

    <!-- KPI 卡片 -->
    <section class="kpi-row">
      <div
        v-for="k in kpis"
        :key="k.label"
        class="oa-card kpi"
      >
        <div class="kpi-val">
          {{ k.value }}
        </div>
        <div class="kpi-label">
          {{ k.label }}
        </div>
      </div>
    </section>

    <div class="chart-grid">
      <!-- 资产按状态 -->
      <section class="oa-card chart-card">
        <div class="card-head">
          资产按状态分布
        </div>
        <v-chart
          class="chart"
          :option="assetStatusOption"
          autoresize
        />
      </section>
      <!-- 资产按分类 -->
      <section class="oa-card chart-card">
        <div class="card-head">
          资产按分类数量
        </div>
        <v-chart
          class="chart"
          :option="assetCategoryOption"
          autoresize
        />
      </section>
      <!-- 考勤月报 -->
      <section class="oa-card chart-card">
        <div class="card-head">
          <span>考勤月报</span>
          <div class="head-ops">
            <el-date-picker
              v-model="attMonth"
              type="month"
              value-format="YYYY-MM"
              placeholder="选择月份"
              size="small"
              style="width: 130px"
              @change="loadMonthly"
            />
            <el-button
              size="small"
              :icon="Download"
              :disabled="!attRows.length"
              @click="exportAttendance"
            >
              导出CSV
            </el-button>
          </div>
        </div>
        <v-chart
          class="chart"
          :option="attendanceOption"
          autoresize
        />
      </section>
      <!-- 合同到期提醒 -->
      <section class="oa-card chart-card">
        <div class="card-head">
          <span>劳动合同到期提醒（90天内）</span>
          <el-button
            size="small"
            type="warning"
            :loading="reminding"
            @click="remind"
          >
            一键提醒
          </el-button>
        </div>
        <el-table
          :data="expiring"
          size="small"
          height="240"
        >
          <el-table-column
            prop="empName"
            label="员工"
            width="100"
          />
          <el-table-column
            prop="contractNo"
            label="合同编号"
            min-width="140"
          />
          <el-table-column
            prop="endDate"
            label="到期日"
            width="120"
          />
        </el-table>
        <el-empty
          v-if="!expiring.length"
          description="90天内无到期合同"
          :image-size="50"
        />
      </section>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, onMounted } from 'vue'
import { ElMessage } from 'element-plus'
import { Download } from '@element-plus/icons-vue'
import { use } from 'echarts/core'
import { CanvasRenderer } from 'echarts/renderers'
import { BarChart, PieChart } from 'echarts/charts'
import { TitleComponent, TooltipComponent, GridComponent, LegendComponent } from 'echarts/components'
import VChart from 'vue-echarts'
import { officeApi } from '@/api/office'
import { assetApi } from '@/api/asset'
import { hrApi, type Contract } from '@/api/hr'

use([CanvasRenderer, BarChart, PieChart, TitleComponent, TooltipComponent, GridComponent, LegendComponent])

const ASSET_STATUS: Record<string, string> = {
  idle: '闲置', in_use: '在用', repair: '维修', borrowed: '借出', scrapped: '报废', lost: '丢失',
}
const ATT_STATUS: Record<string, string> = {
  normal: '正常', late: '迟到', early: '早退', absent: '缺勤', leave: '请假', overtime: '加班', business: '出差',
}

const office = ref<any>({})
const hr = ref<any>({})
const asset = ref<any>({})
const expiring = ref<Contract[]>([])

const kpis = computed(() => [
  { label: '员工总数', value: hr.value.empTotal ?? 0 },
  { label: '在职员工', value: hr.value.active ?? 0 },
  { label: '资产总数', value: asset.value.total ?? 0 },
  { label: '资产净值(万)', value: ((asset.value.depreciation ?? 0) / 10000).toFixed(1) },
  { label: '在用会议室', value: office.value.rooms ?? 0 },
  { label: '低库存用品', value: office.value.lowStock ?? 0 },
  { label: '合同将到期', value: hr.value.contractExpiring ?? 0 },
])

const assetStatusOption = computed(() => ({
  tooltip: { trigger: 'item' },
  legend: { bottom: 0, type: 'scroll' },
  series: [{
    type: 'pie', radius: ['40%', '68%'], center: ['50%', '44%'],
    data: (asset.value.byStatus || []).map((s: any) => ({ name: ASSET_STATUS[s.status] || s.status, value: s.count })),
  }],
}))
const assetCategoryOption = computed(() => {
  const rows = asset.value.byCategory || []
  return {
    tooltip: { trigger: 'axis' },
    grid: { left: 50, right: 16, top: 20, bottom: 40 },
    xAxis: { type: 'category', data: rows.map((r: any) => r.category), axisLabel: { interval: 0, rotate: 30 } },
    yAxis: { type: 'value' },
    series: [{ type: 'bar', data: rows.map((r: any) => r.count), itemStyle: { color: '#3b82f6' }, barMaxWidth: 36 }],
  }
})
const attRows = ref<{ status: string; days: number }[]>([])
const attendanceOption = computed(() => ({
  tooltip: { trigger: 'axis' },
  grid: { left: 50, right: 16, top: 20, bottom: 30 },
  xAxis: { type: 'category', data: attRows.value.map(r => ATT_STATUS[r.status] || r.status) },
  yAxis: { type: 'value' },
  series: [{ type: 'bar', data: attRows.value.map(r => r.days), itemStyle: { color: '#10b981' }, barMaxWidth: 40 }],
}))

const attMonth = ref('')
async function loadMonthly() {
  if (!attMonth.value) return
  const r = await hrApi.monthlyAttendance(attMonth.value)
  attRows.value = r.byStatus || []
}

function exportAttendance() {
  const header = ['月份', '考勤状态', '天数']
  const lines = attRows.value.map(r => [attMonth.value, ATT_STATUS[r.status] || r.status, r.days].join(','))
  const csv = '﻿' + [header.join(','), ...lines].join('\n')
  const url = URL.createObjectURL(new Blob([csv], { type: 'text/csv;charset=utf-8' }))
  const a = document.createElement('a')
  a.href = url
  a.download = `考勤月报_${attMonth.value}.csv`
  a.click()
  URL.revokeObjectURL(url)
}

const reminding = ref(false)
async function remind() {
  reminding.value = true
  try {
    const r = await hrApi.remindExpiring()
    ElMessage.success(`已发送 ${r.notified} 条合同到期提醒`)
  } finally {
    reminding.value = false
  }
}

onMounted(async () => {
  [office.value, hr.value, asset.value, expiring.value] = await Promise.all([
    officeApi.stats().catch(() => ({})),
    hrApi.stats().catch(() => ({})),
    assetApi.stats().catch(() => ({})),
    hrApi.expiringContracts().catch(() => []),
  ])
  // 默认当月考勤（取本地年月）
  const now = new Date()
  attMonth.value = `${now.getFullYear()}-${String(now.getMonth() + 1).padStart(2, '0')}`
  loadMonthly()
})
</script>

<style scoped lang="scss">
.reports-page { display: flex; flex-direction: column; gap: 16px; }
.kpi-row { display: grid; grid-template-columns: repeat(7, 1fr); gap: 12px; }
@media (max-width: 1200px) { .kpi-row { grid-template-columns: repeat(4, 1fr); } }
.kpi { padding: 16px; text-align: center; }
.kpi-val { font-size: 26px; font-weight: 700; color: var(--el-color-primary); }
.kpi-label { color: var(--el-text-color-secondary); margin-top: 4px; font-size: 13px; }
.chart-grid { display: grid; grid-template-columns: 1fr 1fr; gap: 16px; }
@media (max-width: 900px) { .chart-grid { grid-template-columns: 1fr; } }
.chart-card { padding: 12px 16px; }
.card-head {
  display: flex; align-items: center; justify-content: space-between;
  font-weight: 600; margin-bottom: 8px;
}
.head-ops { display: flex; gap: 8px; align-items: center; }
.chart { height: 280px; }
</style>
