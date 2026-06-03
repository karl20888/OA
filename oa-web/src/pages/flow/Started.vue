<template>
  <div class="started-page">
    <header class="page-header">
      <h2 class="page-title">
        我发起的
      </h2>
      <p class="page-subtitle">
        您发起的所有流程实例及当前状态（Flowable 真实数据）
      </p>
    </header>

    <div class="oa-card filter">
      <el-form
        inline
        :model="filter"
      >
        <el-form-item label="流程">
          <el-select
            v-model="filter.processKey"
            placeholder="全部流程"
            clearable
            filterable
            style="width: 200px"
            @change="load"
          >
            <el-option
              v-for="d in defs"
              :key="d.key"
              :label="d.name"
              :value="d.key"
            />
          </el-select>
        </el-form-item>
        <el-form-item label="业务键">
          <el-input
            v-model="filter.businessKey"
            placeholder="businessKey"
            clearable
            style="width:200px"
          />
        </el-form-item>
        <el-form-item label="状态">
          <el-select
            v-model="filter.status"
            placeholder="全部"
            clearable
            style="width:140px"
          >
            <el-option
              label="进行中"
              value="running"
            />
            <el-option
              label="已完成"
              value="completed"
            />
            <el-option
              label="已终止"
              value="terminated"
            />
          </el-select>
        </el-form-item>
        <el-form-item>
          <el-button
            type="primary"
            :icon="Search"
            @click="load"
          >
            查询
          </el-button>
          <el-button
            :icon="Refresh"
            @click="reset"
          >
            重置
          </el-button>
        </el-form-item>
      </el-form>
    </div>

    <div
      v-loading="loading"
      class="oa-card list"
    >
      <el-table
        :data="rows"
        stripe
        style="width:100%"
        empty-text="您尚未发起任何流程"
      >
        <el-table-column
          type="index"
          width="55"
          label="#"
        />
        <el-table-column
          label="流程"
          min-width="200"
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
          prop="businessKey"
          min-width="180"
        >
          <template #default="{ row }">
            <span class="mono">{{ row.businessKey || '—' }}</span>
          </template>
        </el-table-column>
        <el-table-column
          label="实例 ID"
          width="160"
        >
          <template #default="{ row }">
            <code class="mono">{{ row.id.slice(0,12) }}…</code>
          </template>
        </el-table-column>
        <el-table-column
          label="状态"
          width="110"
        >
          <template #default="{ row }">
            <el-tag :type="statusType(row.status)">
              {{ statusLabel(row.status) }}
            </el-tag>
          </template>
        </el-table-column>
        <el-table-column
          label="发起时间"
          width="170"
        >
          <template #default="{ row }">
            {{ fmtTime(row.startTime) }}
          </template>
        </el-table-column>
        <el-table-column
          label="完成时间"
          width="170"
        >
          <template #default="{ row }">
            {{ fmtTime(row.endTime) }}
          </template>
        </el-table-column>
        <el-table-column
          label="操作"
          width="180"
          align="center"
          fixed="right"
        >
          <template #default="{ row }">
            <el-button
              size="small"
              type="primary"
              plain
              @click="goDetail(row)"
            >
              查看
            </el-button>
            <el-button
              v-if="row.status === 'running'"
              size="small"
              type="warning"
              plain
              @click="onWithdraw(row)"
            >
              撤回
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
import { reactive, ref, onActivated, onMounted } from 'vue'
import { Search, Refresh } from '@element-plus/icons-vue'
import { ElMessage, ElMessageBox } from 'element-plus'
import { flowApi, type FlowInstance, type FlowDefinition } from '@/api/flow'
import ApprovalDrawer from '@/components/flow/ApprovalDrawer.vue'
import { useAuthStore } from '@/stores/auth'

const authStore = useAuthStore()

const loading = ref(false)
const rows    = ref<FlowInstance[]>([])
const total   = ref(0)
const page    = reactive({ current: 1, size: 20 })
const filter  = reactive<{ processKey: string; businessKey: string; status: 'running' | 'completed' | 'terminated' | '' }>({
  processKey: '',
  businessKey: '',
  status:     '',
})

// 「流程」筛选下拉候选（Task 23：替代手敲 processKey）
const defs = ref<FlowDefinition[]>([])
async function loadDefs() {
  try { defs.value = await flowApi.listDefinitions() } catch { /* 拦截器已提示 */ }
}

async function load() {
  loading.value = true
  try {
    const me = authStore.user?.id ? Number(authStore.user.id) : undefined
    const r = await flowApi.searchInstances({
      applicantId: me,
      processKey:  filter.processKey || undefined,
      businessKey: filter.businessKey || undefined,
      status:      (filter.status as any) || 'all',
      page:        page.current,
      pageSize:    page.size,
    })
    rows.value  = r.items || []
    total.value = r.total || 0
  } finally {
    loading.value = false
  }
}

function reset() {
  filter.processKey = ''
  filter.businessKey = ''
  filter.status = ''
  page.current = 1
  load()
}

const drawerVisible    = ref(false)
const drawerInstanceId = ref<string>('')
function goDetail(row: FlowInstance) {
  drawerInstanceId.value = row.id
  drawerVisible.value = true
}

async function onWithdraw(row: FlowInstance) {
  try {
    await ElMessageBox.confirm(`确认撤回 ${row.processName || row.processKey}？`, '撤回', { type: 'warning' })
    await flowApi.withdraw(row.id, 'withdrawn by applicant')
    ElMessage.success('已撤回')
    load()
  } catch { /* cancel */ }
}

function statusType(s: string): any {
  return s === 'completed' ? 'success' : s === 'terminated' ? 'danger' : 'primary'
}
function statusLabel(s: string): string {
  return ({ running: '进行中', completed: '已完成', terminated: '已终止' } as any)[s] || s
}
function fmtTime(t?: string): string {
  if (!t) return '—'
  const d = new Date(t)
  if (isNaN(d.getTime())) return t
  const pad = (n: number) => n.toString().padStart(2, '0')
  return `${d.getFullYear()}-${pad(d.getMonth()+1)}-${pad(d.getDate())} ${pad(d.getHours())}:${pad(d.getMinutes())}`
}

onMounted(loadDefs)
onActivated(load)
</script>

<style scoped lang="scss">
@use '@/styles/variables.scss' as *;

.started-page { display: flex; flex-direction: column; gap: $sp-5; }
.filter { padding: $sp-4 $sp-5 0; }
.link { color: var(--brand-primary); cursor: pointer; font-weight: 500; }
.muted { color: $text-tertiary; }
.small { font-size: $fs-xs; }
.mono  { font-family: ui-monospace, monospace; font-size: 13px; }
.pagination { padding: $sp-4 $sp-5; display: flex; justify-content: flex-end; }
</style>
