<template>
  <div class="exp-page">
    <header class="page-header">
      <div>
        <h2 class="page-title">
          我的报销
        </h2>
        <p class="page-subtitle">
          已审批通过的报销记录（流程结束后由 outbox 自动回写 biz_expense_record）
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
        empty-text="暂无已通过的报销记录"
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
          label="标题"
          prop="title"
          min-width="180"
          show-overflow-tooltip
        />
        <el-table-column
          label="分类"
          prop="category"
          width="120"
        />
        <el-table-column
          label="金额 (元)"
          width="140"
          align="right"
        >
          <template #default="{ row }">
            <span class="amount">¥ {{ Number(row.amount || 0).toLocaleString() }}</span>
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

interface ExpenseRow {
  id: number
  instanceId: string
  businessKey?: string
  applicantId?: number
  applicantUsername?: string
  amount?: number
  category?: string
  title?: string
  outcome?: string
  approvedAt: string
}

const loading = ref(false)
const rows    = ref<ExpenseRow[]>([])
const scope   = ref<'mine' | 'all'>('mine')

const { nameOf, preload } = useUserNames()
const drawerVisible    = ref(false)
const drawerInstanceId = ref<string>('')

async function load() {
  loading.value = true
  try {
    rows.value = await http.get<any, ExpenseRow[]>('/biz/expenses', {
      params: { scope: scope.value, limit: 200 },
    })
    preload(rows.value.map(r => r.applicantId).filter((x): x is number => x != null))
  } finally { loading.value = false }
}
function goDetail(row: ExpenseRow) {
  drawerInstanceId.value = row.instanceId
  drawerVisible.value = true
}
onActivated(load)
</script>

<style scoped lang="scss">
@use '@/styles/variables.scss' as *;
.exp-page { display: flex; flex-direction: column; gap: $sp-4; }
.page-header { display: flex; justify-content: space-between; align-items: center; }
.hd-actions { display: flex; gap: $sp-3; align-items: center; }
.amount { font-weight: 600; color: $color-warning; }
.mono   { font-family: ui-monospace, monospace; font-size: 13px; }
.link   { color: var(--brand-primary); cursor: pointer; }
</style>
