<template>
  <div class="ma-page">
    <header class="page-header">
      <div>
        <h2 class="page-title">
          我的已审批
        </h2>
        <p class="page-subtitle">
          我发起的全部已审批通过的流程（覆盖 Top-10 / 11 条）
        </p>
      </div>
      <div class="hd-actions">
        <el-select
          v-model="processKey"
          placeholder="按流程过滤"
          clearable
          style="width:180px"
          @change="filter"
        >
          <el-option
            v-for="k in processKeys"
            :key="k"
            :value="k"
            :label="k"
          />
        </el-select>
        <el-button
          :icon="Refresh"
          plain
          @click="load"
        >
          刷新
        </el-button>
      </div>
    </header>

    <div
      v-loading="loading"
      class="oa-card list"
    >
      <el-table
        :data="filteredRows"
        stripe
        empty-text="暂无已审批的流程"
      >
        <el-table-column
          type="index"
          width="55"
          label="#"
        />
        <el-table-column
          label="流程"
          min-width="180"
        >
          <template #default="{ row }">
            <a
              class="link"
              @click="goDetail(row)"
            >{{ row.processName || row.processKey }}</a>
            <div class="muted small">
              {{ row.processKey }}
            </div>
          </template>
        </el-table-column>
        <el-table-column
          label="业务键"
          width="200"
        >
          <template #default="{ row }">
            <code class="mono">{{ row.businessKey || '—' }}</code>
          </template>
        </el-table-column>
        <el-table-column
          label="状态"
          width="120"
        >
          <template #default="{ row }">
            <el-tag :type="row.status === 'terminated' ? 'danger' : 'success'">
              {{ row.status === 'terminated' ? '已终止' : '已完成' }}
            </el-tag>
          </template>
        </el-table-column>
        <el-table-column
          label="发起"
          width="170"
          prop="startTime"
        >
          <template #default="{ row }">
            {{ fmtTime(row.startTime) }}
          </template>
        </el-table-column>
        <el-table-column
          label="完成"
          width="170"
          prop="endTime"
        >
          <template #default="{ row }">
            {{ fmtTime(row.endTime) }}
          </template>
        </el-table-column>
        <el-table-column
          label="操作"
          width="120"
          align="center"
        >
          <template #default="{ row }">
            <el-button
              size="small"
              type="primary"
              plain
              @click="goDetail(row)"
            >
              查看详情
            </el-button>
          </template>
        </el-table-column>
      </el-table>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, ref, onActivated } from 'vue'
import { useRouter } from 'vue-router'
import { Refresh } from '@element-plus/icons-vue'
import http from '@/api/client'

interface ApprovedInstance {
  id: string
  processKey: string
  processName: string
  businessKey?: string
  status: 'completed' | 'terminated' | 'running'
  startTime: string
  endTime?: string
}

const router    = useRouter()
const loading   = ref(false)
const allRows   = ref<ApprovedInstance[]>([])
const processKey = ref<string>('')

async function load() {
  loading.value = true
  try {
    const r = await http.get<any, { items: ApprovedInstance[]; total: number }>('/flow/my-approved')
    allRows.value = r.items || []
  } finally { loading.value = false }
}

const processKeys = computed(() => {
  const s = new Set(allRows.value.map(r => r.processKey).filter(Boolean))
  return Array.from(s).sort()
})

const filteredRows = computed(() =>
  processKey.value ? allRows.value.filter(r => r.processKey === processKey.value) : allRows.value
)

function filter() { /* computed 已联动 */ }

function goDetail(row: ApprovedInstance) {
  router.push(`/flow/instances/${encodeURIComponent(row.id)}`)
}

function fmtTime(t?: string): string {
  if (!t) return '—'
  const d = new Date(t)
  if (isNaN(d.getTime())) return t
  const pad = (n: number) => n.toString().padStart(2, '0')
  return `${d.getFullYear()}-${pad(d.getMonth()+1)}-${pad(d.getDate())} ${pad(d.getHours())}:${pad(d.getMinutes())}`
}

onActivated(load)
</script>

<style scoped lang="scss">
@use '@/styles/variables.scss' as *;
.ma-page { display: flex; flex-direction: column; gap: $sp-4; }
.page-header { display: flex; justify-content: space-between; align-items: center; }
.hd-actions { display: flex; gap: $sp-3; align-items: center; }
.muted { color: $text-tertiary; }
.small { font-size: $fs-xs; }
.mono  { font-family: ui-monospace, monospace; font-size: 13px; }
.link  { color: var(--brand-primary); cursor: pointer; font-weight: 500; }
</style>
