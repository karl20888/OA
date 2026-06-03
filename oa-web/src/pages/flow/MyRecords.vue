<template>
  <div class="rec-page">
    <header class="page-header">
      <div>
        <h2 class="page-title">
          我的全部审批记录
        </h2>
        <p class="page-subtitle">
          通用业务归档（biz_generic_record）+ 专用业务（leave / expense / overtime）
        </p>
      </div>
      <div class="hd-actions">
        <el-select
          v-model="processKey"
          placeholder="按流程过滤"
          clearable
          style="width:180px"
          @change="load"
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
          @change="load"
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
            {{ row.applicantUsername || `user-${row.applicantId || '?'}` }}
          </template>
        </el-table-column>
        <el-table-column
          label="表单 vars 摘要"
          min-width="320"
        >
          <template #default="{ row }">
            <code class="json">{{ summarize(row.payload) }}</code>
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
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, onActivated } from 'vue'
import { useRouter } from 'vue-router'
import { Refresh } from '@element-plus/icons-vue'
import http from '@/api/client'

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

const router  = useRouter()
const loading = ref(false)
const rows    = ref<GenericRow[]>([])
const scope   = ref<'mine' | 'all'>('mine')
const processKey = ref<string>('')

async function load() {
  loading.value = true
  try {
    rows.value = await http.get<any, GenericRow[]>('/biz/records', {
      params: {
        scope: scope.value,
        processKey: processKey.value || undefined,
        limit: 200,
      },
    })
  } finally { loading.value = false }
}

function goDetail(row: GenericRow) { router.push(`/flow/instances/${encodeURIComponent(row.instanceId)}`) }

function summarize(payload: string): string {
  try {
    const obj = JSON.parse(payload || '{}')
    const skip = new Set(['lastOutcome', 'lastApprover', 'applicantId', 'applicantUsername'])
    const pairs: string[] = []
    for (const [k, v] of Object.entries(obj)) {
      if (skip.has(k)) continue
      pairs.push(`${k}=${typeof v === 'object' ? JSON.stringify(v) : String(v)}`)
      if (pairs.length >= 5) break
    }
    return pairs.length ? pairs.join(', ') : '(无业务字段)'
  } catch { return payload }
}

onActivated(load)
</script>

<style scoped lang="scss">
@use '@/styles/variables.scss' as *;
.rec-page { display: flex; flex-direction: column; gap: $sp-4; }
.page-header { display: flex; justify-content: space-between; align-items: center; gap: $sp-3; }
.hd-actions { display: flex; gap: $sp-3; align-items: center; }
.json { color: $text-primary; font-size: 12px; word-break: break-all; }
.mono { font-family: ui-monospace, monospace; font-size: 13px; }
.link { color: var(--brand-primary); cursor: pointer; }
</style>
