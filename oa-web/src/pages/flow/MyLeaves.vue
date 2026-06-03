<template>
  <div class="leaves-page">
    <header class="page-header">
      <div>
        <h2 class="page-title">
          我的请假记录
        </h2>
        <p class="page-subtitle">
          流程审批通过后由业务模块自动回写（biz_leave_record）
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
        empty-text="暂无已审批通过的请假记录（发起后请等待审批结束）"
      >
        <el-table-column
          type="index"
          width="55"
          label="#"
        />
        <el-table-column
          label="申请人"
          width="180"
        >
          <template #default="{ row }">
            {{ row.applicantUsername || nameOf(row.applicantId) }}
          </template>
        </el-table-column>
        <el-table-column
          label="天数"
          prop="days"
          width="100"
        >
          <template #default="{ row }">
            {{ row.days != null ? row.days + ' 天' : '—' }}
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
          width="180"
          prop="approvedAt"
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

interface LeaveRow {
  id: number
  instanceId: string
  businessKey?: string
  applicantId?: number
  applicantUsername?: string
  days?: number
  reason?: string
  outcome?: string
  approvedAt: string
}

const loading = ref(false)
const rows    = ref<LeaveRow[]>([])
const scope   = ref<'mine' | 'all'>('mine')

const { nameOf, preload } = useUserNames()
const drawerVisible    = ref(false)
const drawerInstanceId = ref<string>('')

async function load() {
  loading.value = true
  try {
    rows.value = await http.get<any, LeaveRow[]>('/biz/leaves', {
      params: { scope: scope.value, limit: 200 },
    })
    preload(rows.value.map(r => r.applicantId).filter((x): x is number => x != null))
  } finally { loading.value = false }
}

function goDetail(row: LeaveRow) {
  drawerInstanceId.value = row.instanceId
  drawerVisible.value = true
}

onActivated(load)
</script>

<style scoped lang="scss">
@use '@/styles/variables.scss' as *;
.leaves-page { display: flex; flex-direction: column; gap: $sp-4; }
.page-header { display: flex; justify-content: space-between; align-items: center; }
.hd-actions { display: flex; gap: $sp-3; align-items: center; }
.muted { color: $text-tertiary; }
.mono  { font-family: ui-monospace, monospace; font-size: 13px; }
.link  { color: var(--brand-primary); cursor: pointer; }
</style>
