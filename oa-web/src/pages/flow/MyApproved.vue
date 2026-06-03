<template>
  <div class="ma-page">
    <header class="page-header">
      <div>
        <h2 class="page-title">
          我的已审批
        </h2>
        <p class="page-subtitle">
          我发起并已审结的流程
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
            :label="processNameOf(k)"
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
        :data="rows"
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

      <div class="pagination">
        <el-pagination
          v-model:current-page="page.current"
          v-model:page-size="page.size"
          background
          layout="total, sizes, prev, pager, next, jumper"
          :total="total"
          :page-sizes="[10, 20, 50, 100]"
          @current-change="load"
          @size-change="load"
        />
      </div>
    </div>

    <ApprovalDrawer
      v-model:visible="drawerVisible"
      :instance-id="drawerInstanceId"
      mode="view"
    />
  </div>
</template>

<script setup lang="ts">
import { reactive, ref, onActivated } from 'vue'
import { Refresh } from '@element-plus/icons-vue'
import http from '@/api/client'
import ApprovalDrawer from '@/components/flow/ApprovalDrawer.vue'

interface ApprovedInstance {
  id: string
  processKey: string
  processName: string
  businessKey?: string
  status: 'completed' | 'terminated' | 'running'
  startTime: string
  endTime?: string
}

const loading    = ref(false)
const rows       = ref<ApprovedInstance[]>([])
const total      = ref(0)
const processKey = ref<string>('')
const processKeys = ref<string[]>([])
// processKey → 中文流程名（从已加载行收集，供过滤下拉显示）
const processNameMap = reactive<Record<string, string>>({})
function processNameOf(key: string): string {
  return processNameMap[key] || key
}
const page = reactive({ current: 1, size: 20 })

const drawerVisible    = ref(false)
const drawerInstanceId = ref<string>('')

async function load() {
  loading.value = true
  try {
    const r = await http.get<any, { items: ApprovedInstance[]; total: number }>('/flow/my-approved', {
      params: {
        processKey: processKey.value || undefined,
        page: page.current,
        pageSize: page.size,
      },
    })
    rows.value  = r.items || []
    total.value = r.total ?? rows.value.length
    // 从已加载行累积 processKey → 中文名映射（供下拉显示中文名）
    for (const x of rows.value) {
      if (x.processKey && x.processName) processNameMap[x.processKey] = x.processName
    }
    // 仅在首屏（无过滤、第 1 页）时刷新过滤下拉候选
    if (!processKey.value && page.current === 1) {
      const s = new Set(rows.value.map(x => x.processKey).filter(Boolean))
      const merged = new Set([...processKeys.value, ...s])
      processKeys.value = Array.from(merged).sort()
    }
  } finally { loading.value = false }
}

function filter() {
  page.current = 1
  load()
}

function goDetail(row: ApprovedInstance) {
  drawerInstanceId.value = row.id
  drawerVisible.value = true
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
