<template>
  <div class="cc-page">
    <header class="page-header">
      <h2 class="page-title">
        抄送给我
      </h2>
      <p class="page-subtitle">
        您参与过的、已完成的流程任务（已办列表）
      </p>
    </header>

    <div
      v-loading="loading"
      class="oa-card list"
    >
      <el-table
        :data="rows"
        stripe
        style="width:100%"
        empty-text="暂无抄送 / 已办"
      >
        <el-table-column
          type="index"
          width="55"
          label="#"
        />
        <el-table-column
          label="标题"
          min-width="280"
        >
          <template #default="{ row }">
            <a
              class="link"
              @click="goDetail(row)"
            >{{ row.processName || row.processKey }} · {{ row.name }}</a>
            <div class="cell-meta">
              <el-tag
                size="small"
                type="primary"
              >
                {{ row.processKey }}
              </el-tag>
              <span class="muted small">节点 {{ row.nodeKey }}</span>
            </div>
          </template>
        </el-table-column>
        <el-table-column
          label="实例"
          width="160"
        >
          <template #default="{ row }">
            <code class="mono">{{ row.processInstanceId.slice(0, 12) }}…</code>
          </template>
        </el-table-column>
        <el-table-column
          label="完成时间"
          width="180"
        >
          <template #default="{ row }">
            {{ fmtTime(row.endTime) }}
          </template>
        </el-table-column>
        <el-table-column
          label="耗时"
          width="100"
        >
          <template #default="{ row }">
            {{ fmtDuration(row.durationInMillis) }}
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
  </div>
</template>

<script setup lang="ts">
import { reactive, ref, onActivated } from 'vue'
import { useRouter } from 'vue-router'
import { flowApi, type FlowTask } from '@/api/flow'
import { useAuthStore } from '@/stores/auth'

const router    = useRouter()
const authStore = useAuthStore()

const loading = ref(false)
const rows    = ref<FlowTask[]>([])
const total   = ref(0)
const page    = reactive({ current: 1, size: 20 })

async function load() {
  loading.value = true
  try {
    const me = authStore.user?.id ? String(authStore.user.id) : undefined
    const r = await flowApi.searchTasks({
      assignee:        me,
      includeFinished: true,
      page:            page.current,
      pageSize:        page.size,
    })
    rows.value  = r.items || []
    total.value = r.total || 0
  } finally {
    loading.value = false
  }
}

function goDetail(row: FlowTask) {
  router.push(`/flow/instances/${encodeURIComponent(row.processInstanceId)}`)
}

function fmtTime(t?: string): string {
  if (!t) return '—'
  const d = new Date(t)
  if (isNaN(d.getTime())) return t
  const pad = (n: number) => n.toString().padStart(2, '0')
  return `${d.getFullYear()}-${pad(d.getMonth()+1)}-${pad(d.getDate())} ${pad(d.getHours())}:${pad(d.getMinutes())}`
}
function fmtDuration(ms?: number): string {
  if (!ms) return '—'
  if (ms < 60_000) return `${Math.round(ms/1000)} 秒`
  if (ms < 3600_000) return `${Math.round(ms/60_000)} 分`
  return `${(ms/3600_000).toFixed(1)} 小时`
}

onActivated(load)
</script>

<style scoped lang="scss">
@use '@/styles/variables.scss' as *;

.cc-page { display: flex; flex-direction: column; gap: $sp-5; }
.link { color: var(--brand-primary); cursor: pointer; font-weight: 500; }
.cell-meta { display: flex; gap: $sp-2; align-items: center; margin-top: 4px; }
.muted { color: $text-tertiary; }
.small { font-size: $fs-xs; }
.mono  { font-family: ui-monospace, monospace; font-size: 13px; }
.pagination { padding: $sp-4 $sp-5; display: flex; justify-content: flex-end; }
</style>
