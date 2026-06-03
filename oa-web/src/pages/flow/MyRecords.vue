<template>
  <div class="rec-page">
    <header class="page-header">
      <div>
        <h2 class="page-title">
          我的全部审批记录
        </h2>
        <p class="page-subtitle">
          通用业务归档 + 专用业务（请假 / 报销 / 加班）审批记录
        </p>
      </div>
      <div class="hd-actions">
        <el-select
          v-model="processKey"
          placeholder="按流程过滤"
          clearable
          style="width:180px"
          @change="onFilterChange"
        >
          <el-option
            v-for="k in PROCESS_KEYS"
            :key="k.value"
            :label="k.label"
            :value="k.value"
          />
        </el-select>
        <el-radio-group
          v-model="scope"
          @change="onFilterChange"
        >
          <el-radio-button value="mine">
            我的
          </el-radio-button>
          <el-radio-button value="all">
            全部
          </el-radio-button>
        </el-radio-group>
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
        empty-text="暂无记录"
      >
        <el-table-column
          type="index"
          width="55"
          label="#"
        />
        <el-table-column
          label="流程"
          width="160"
        >
          <template #default="{ row }">
            <el-tag
              size="small"
              type="primary"
            >
              {{ row.processKey }}
            </el-tag>
          </template>
        </el-table-column>
        <el-table-column
          label="申请人"
          width="160"
        >
          <template #default="{ row }">
            {{ row.applicantUsername || nameOf(row.applicantId) }}
          </template>
        </el-table-column>
        <el-table-column
          label="表单摘要"
          min-width="340"
        >
          <template #default="{ row }">
            <el-descriptions
              v-if="summarize(row.payload).length"
              :column="1"
              size="small"
              border
              class="vars-desc"
            >
              <el-descriptions-item
                v-for="p in summarize(row.payload)"
                :key="p.k"
                :label="p.k"
              >
                {{ p.v }}
              </el-descriptions-item>
            </el-descriptions>
            <span
              v-else
              class="muted"
            >（无业务字段）</span>
          </template>
        </el-table-column>
        <el-table-column
          label="结果"
          width="100"
        >
          <template #default="{ row }">
            <el-tag :type="row.outcome === 'reject' ? 'danger' : 'success'">
              {{ row.outcome === 'reject' ? '驳回' : '通过' }}
            </el-tag>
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
          label="实例"
          width="160"
        >
          <template #default="{ row }">
            <a
              class="link"
              @click="goDetail(row)"
            ><code class="mono">{{ row.instanceId.slice(0,12) }}…</code></a>
          </template>
        </el-table-column>
        <el-table-column
          label="完成时间"
          prop="approvedAt"
          width="180"
        />
      </el-table>

      <el-pagination
        v-model:current-page="page"
        v-model:page-size="pageSize"
        :total="total"
        :page-sizes="[10, 20, 50, 100]"
        layout="total, sizes, prev, pager, next"
        background
        class="pager"
        @current-change="load"
        @size-change="onSizeChange"
      />
    </div>

    <ApprovalDrawer
      v-model:visible="drawerVisible"
      :instance-id="drawerInstanceId"
      mode="view"
    />
  </div>
</template>

<script setup lang="ts">
import { ref, onActivated } from 'vue'
import { Refresh } from '@element-plus/icons-vue'
import http from '@/api/client'
import ApprovalDrawer from '@/components/flow/ApprovalDrawer.vue'
import { useUserNames } from '@/composables/useUserNames'

interface GenericRow {
  id: number
  instanceId: string
  processKey: string
  businessKey?: string
  applicantId?: number
  applicantUsername?: string
  outcome?: string
  payload: string   // JSON string
  approvedAt: string
}

const PROCESS_KEYS = [
  { label: '入职 entry',                 value: 'entry' },
  { label: '离职 resignation',           value: 'resignation' },
  { label: '出差 business-trip',         value: 'business-trip' },
  { label: '用印 seal-apply',            value: 'seal-apply' },
  { label: '用车 vehicle-apply',         value: 'vehicle-apply' },
  { label: '用品申领 supply-apply',      value: 'supply-apply' },
  { label: '合同审批 contract-approve',  value: 'contract-approve' },
  { label: '对外发文 outgoing-doc',      value: 'outgoing-doc' },
]

const loading = ref(false)
const rows    = ref<GenericRow[]>([])
const scope   = ref<'mine' | 'all'>('mine')
const processKey = ref<string>('')

const page     = ref(1)
const pageSize = ref(20)
const total    = ref(0)

const { nameOf, preload } = useUserNames()
const drawerVisible    = ref(false)
const drawerInstanceId = ref<string>('')

async function load() {
  loading.value = true
  try {
    const res = await http.get<any, { records: GenericRow[]; total: number }>('/biz/records', {
      params: {
        scope: scope.value,
        processKey: processKey.value || undefined,
        page: page.value,
        pageSize: pageSize.value,
      },
    })
    rows.value  = res.records || []
    total.value = res.total || 0
    preload(rows.value.map(r => r.applicantId).filter((x): x is number => x != null))
  } finally { loading.value = false }
}

// 过滤变更（切流程 / 切 mine|all）回到第 1 页
function onFilterChange() { page.value = 1; load() }
// 改每页大小回到第 1 页
function onSizeChange() { page.value = 1; load() }

function goDetail(row: GenericRow) {
  drawerInstanceId.value = row.instanceId
  drawerVisible.value = true
}

function summarize(payload: string): { k: string; v: string }[] {
  try {
    const obj = JSON.parse(payload || '{}')
    const skip = new Set(['lastOutcome', 'lastApprover', 'applicantId', 'applicantUsername'])
    const pairs: { k: string; v: string }[] = []
    for (const [k, v] of Object.entries(obj)) {
      if (skip.has(k)) continue
      pairs.push({ k, v: typeof v === 'object' ? JSON.stringify(v) : String(v) })
      if (pairs.length >= 6) break
    }
    return pairs
  } catch {
    return payload ? [{ k: 'raw', v: payload }] : []
  }
}

onActivated(load)
</script>

<style scoped lang="scss">
@use '@/styles/variables.scss' as *;
.rec-page { display: flex; flex-direction: column; gap: $sp-4; }
.page-header { display: flex; justify-content: space-between; align-items: center; gap: $sp-3; }
.hd-actions { display: flex; gap: $sp-3; align-items: center; }
.mono { font-family: ui-monospace, monospace; font-size: 13px; }
.link { color: var(--brand-primary); cursor: pointer; }
.muted { color: $text-tertiary; }
.vars-desc { :deep(.el-descriptions__label) { width: 110px; } }
.pager { margin-top: $sp-3; display: flex; justify-content: flex-end; }
</style>
