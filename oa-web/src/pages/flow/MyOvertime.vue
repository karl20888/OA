<template>
  <div class="ot-page">
    <header class="page-header">
      <div>
        <h2 class="page-title">
          我的加班
        </h2>
        <p class="page-subtitle">
          已审批通过的加班记录（流程结束后由 outbox 自动回写 biz_overtime_record）
        </p>
      </div>
      <div class="hd-actions">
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
        empty-text="暂无加班记录"
      >
        <el-table-column
          type="index"
          width="55"
          label="#"
        />
        <el-table-column
          label="申请人"
          width="160"
        >
          <template #default="{ row }">
            {{ row.applicantUsername || nameOf(row.applicantId) }}
          </template>
        </el-table-column>
        <el-table-column
          label="加班日期"
          prop="otDate"
          width="130"
        />
        <el-table-column
          label="时长"
          width="100"
        >
          <template #default="{ row }">
            {{ row.hours != null ? row.hours + ' h' : '—' }}
          </template>
        </el-table-column>
        <el-table-column
          label="原因"
          prop="reason"
          min-width="220"
          show-overflow-tooltip
        />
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

interface OvertimeRow {
  id: number
  instanceId: string
  businessKey?: string
  applicantId?: number
  applicantUsername?: string
  hours?: number
  reason?: string
  otDate?: string
  outcome?: string
  approvedAt: string
}

const loading = ref(false)
const rows    = ref<OvertimeRow[]>([])
const scope   = ref<'mine' | 'all'>('mine')

const { nameOf, preload } = useUserNames()
const drawerVisible    = ref(false)
const drawerInstanceId = ref<string>('')

async function load() {
  loading.value = true
  try {
    rows.value = await http.get<any, OvertimeRow[]>('/biz/overtimes', {
      params: { scope: scope.value, limit: 200 },
    })
    preload(rows.value.map(r => r.applicantId).filter((x): x is number => x != null))
  } finally { loading.value = false }
}
function goDetail(row: OvertimeRow) {
  drawerInstanceId.value = row.instanceId
  drawerVisible.value = true
}
onActivated(load)
</script>

<style scoped lang="scss">
@use '@/styles/variables.scss' as *;
.ot-page { display: flex; flex-direction: column; gap: $sp-4; }
.page-header { display: flex; justify-content: space-between; align-items: center; }
.hd-actions { display: flex; gap: $sp-3; align-items: center; }
.mono { font-family: ui-monospace, monospace; font-size: 13px; }
.link { color: var(--brand-primary); cursor: pointer; }
</style>
