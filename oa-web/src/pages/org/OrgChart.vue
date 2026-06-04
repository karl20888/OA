<template>
  <div class="orgchart-page">
    <header class="page-header">
      <h2 class="page-title">
        组织架构图
      </h2>
      <p class="page-subtitle">
        按公司可视化部门层级（含负责人）+ 人员调动留痕（P2-B / 需求 3.2 item7）
      </p>
    </header>

    <!-- 架构图卡片 -->
    <section class="oa-card chart-card">
      <div class="oa-card-header">
        <div>
          <div class="title">
            部门层级架构图
          </div>
          <div class="subtitle">
            支持节点展开/折叠、滚轮缩放、拖拽平移
          </div>
        </div>
        <div class="actions">
          <el-select
            v-model="companyId"
            placeholder="选择公司"
            style="width: 220px"
            @change="loadTree"
          >
            <el-option
              v-for="c in companies"
              :key="c.id"
              :label="c.compName"
              :value="Number(c.id)"
            />
          </el-select>
        </div>
      </div>
      <div class="oa-card-body">
        <v-chart
          v-if="treeData.children && treeData.children.length"
          :option="chartOption"
          :autoresize="{ throttle: 300 }"
          style="height: 480px"
        />
        <el-empty
          v-else
          v-loading="treeLoading"
          description="该公司暂无部门数据"
          style="height: 480px"
        />
      </div>
    </section>

    <!-- 调动记录卡片 -->
    <section class="oa-card">
      <div class="oa-card-header">
        <div>
          <div class="title">
            人员调动记录
          </div>
          <div class="subtitle">
            最近 200 条，按时间倒序
          </div>
        </div>
        <div class="actions">
          <el-button
            :icon="Refresh"
            size="default"
            @click="loadLogs"
          >
            刷新
          </el-button>
        </div>
      </div>
      <el-table
        v-loading="logLoading"
        :data="logs"
        stripe
        empty-text="暂无调动记录"
      >
        <el-table-column
          type="index"
          width="55"
          label="#"
        />
        <el-table-column
          label="用户"
          min-width="140"
        >
          <template #default="{ row }">
            {{ row.userName || '—' }}
          </template>
        </el-table-column>
        <el-table-column
          label="调动方向"
          min-width="260"
        >
          <template #default="{ row }">
            <span class="muted">{{ row.fromDeptName || '—' }}</span>
            <el-icon style="margin: 0 6px; vertical-align: middle">
              <Right />
            </el-icon>
            <strong>{{ row.toDeptName || '—' }}</strong>
          </template>
        </el-table-column>
        <el-table-column
          label="操作人"
          width="140"
        >
          <template #default="{ row }">
            {{ row.operatorName || '—' }}
          </template>
        </el-table-column>
        <el-table-column
          label="原因"
          min-width="180"
        >
          <template #default="{ row }">
            <span class="muted">{{ row.reason || '—' }}</span>
          </template>
        </el-table-column>
        <el-table-column
          label="时间"
          width="180"
        >
          <template #default="{ row }">
            {{ fmtTime(row.createdAt) }}
          </template>
        </el-table-column>
      </el-table>
    </section>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, onActivated } from 'vue'
import { use } from 'echarts/core'
import { CanvasRenderer } from 'echarts/renderers'
import { TreeChart } from 'echarts/charts'
import { TooltipComponent } from 'echarts/components'
import VChart from 'vue-echarts'
import dayjs from 'dayjs'
import { Refresh, Right } from '@element-plus/icons-vue'
import { orgApi, type CompanyDTO, type DeptDTO, type TransferLogDTO } from '@/api/org'

use([CanvasRenderer, TreeChart, TooltipComponent])

// ── 公司选择 ──
const companies = ref<CompanyDTO[]>([])
const companyId = ref<number>(1)

// ── 部门树 → echarts tree 数据 ──
interface TreeNode {
  name: string
  leaderName?: string | null
  children?: TreeNode[]
}
const treeData = ref<TreeNode>({ name: '组织', children: [] })
const treeLoading = ref(false)

function deptToNode(d: DeptDTO): TreeNode {
  return {
    name: d.deptName,
    leaderName: d.leaderName,
    children: (d.children || []).map(deptToNode),
  }
}

async function loadCompanies() {
  try {
    companies.value = await orgApi.listCompanies()
    if (companies.value.length && !companies.value.some(c => Number(c.id) === companyId.value)) {
      companyId.value = Number(companies.value[0].id)
    }
  } catch {
    companies.value = []
  }
}

async function loadTree() {
  treeLoading.value = true
  try {
    const tree = await orgApi.deptTree(companyId.value)
    const rootName = companies.value.find(c => Number(c.id) === companyId.value)?.compName || '组织'
    treeData.value = { name: rootName, children: tree.map(deptToNode) }
  } catch {
    treeData.value = { name: '组织', children: [] }
  } finally {
    treeLoading.value = false
  }
}

const chartOption = computed(() => ({
  tooltip: {
    trigger: 'item',
    triggerOn: 'mousemove',
    backgroundColor: 'rgba(15,23,42,0.95)',
    textStyle: { color: '#fff' },
    formatter: (p: any) => {
      const leader = p.data?.leaderName
      return leader ? `${p.name}<br/>负责人：${leader}` : p.name
    },
  },
  series: [
    {
      type: 'tree',
      data: [treeData.value],
      top: '4%',
      left: '8%',
      bottom: '4%',
      right: '20%',
      orient: 'LR',
      symbol: 'circle',
      symbolSize: 9,
      roam: true,
      initialTreeDepth: 3,
      expandAndCollapse: true,
      lineStyle: { color: '#cbd5e1', width: 1.5, curveness: 0.5 },
      itemStyle: { color: '#2563eb', borderColor: '#2563eb' },
      label: {
        position: 'right',
        verticalAlign: 'middle',
        align: 'left',
        fontSize: 12,
        color: '#374151',
        formatter: (p: any) => (p.data?.leaderName ? `${p.name}（${p.data.leaderName}）` : p.name),
      },
      leaves: {
        label: { position: 'right', verticalAlign: 'middle', align: 'left' },
      },
      emphasis: { focus: 'descendant' },
      animationDuration: 400,
      animationDurationUpdate: 400,
    },
  ],
}))

// ── 调动记录 ──
const logs = ref<TransferLogDTO[]>([])
const logLoading = ref(false)
async function loadLogs() {
  logLoading.value = true
  try {
    logs.value = await orgApi.transferLogs()
  } catch {
    logs.value = []
  } finally {
    logLoading.value = false
  }
}

function fmtTime(t?: string): string {
  if (!t) return '—'
  const d = dayjs(t)
  return d.isValid() ? d.format('YYYY-MM-DD HH:mm') : t
}

onActivated(async () => {
  await loadCompanies()
  await Promise.all([loadTree(), loadLogs()])
})
</script>

<style scoped lang="scss">
@use '@/styles/variables.scss' as *;

.orgchart-page { display: flex; flex-direction: column; gap: $sp-5; }
.chart-card { display: flex; flex-direction: column; }
.actions { display: flex; align-items: center; gap: $sp-2; }
.muted { color: $text-tertiary; }
</style>
