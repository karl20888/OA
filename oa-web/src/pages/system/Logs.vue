<template>
  <div class="logs-page">
    <header class="page-header">
      <h2 class="page-title">
        日志中心
      </h2>
      <p class="page-subtitle">
        操作日志检索（操作人 / 模块 / 关键字 / 时间范围，按操作时间倒序）
      </p>
    </header>

    <section class="oa-card filter">
      <el-form
        inline
        :model="filter"
      >
        <el-form-item label="操作人">
          <el-input
            v-model="filter.operator"
            placeholder="用户名"
            clearable
            style="width: 150px"
            @keyup.enter="reload"
          />
        </el-form-item>
        <el-form-item label="模块">
          <el-input
            v-model="filter.module"
            placeholder="模块名"
            clearable
            style="width: 150px"
            @keyup.enter="reload"
          />
        </el-form-item>
        <el-form-item label="关键字">
          <el-input
            v-model="filter.keyword"
            placeholder="动作 / 路径 / 参数"
            clearable
            style="width: 180px"
            @keyup.enter="reload"
          />
        </el-form-item>
        <el-form-item label="时间范围">
          <el-date-picker
            v-model="dateRange"
            type="datetimerange"
            range-separator="至"
            start-placeholder="开始时间"
            end-placeholder="结束时间"
            value-format="YYYY-MM-DD HH:mm:ss"
            style="width: 340px"
          />
        </el-form-item>
        <el-form-item>
          <el-button
            type="primary"
            :icon="Search"
            @click="reload"
          >
            查询
          </el-button>
          <el-button
            :icon="Refresh"
            @click="resetFilter"
          >
            重置
          </el-button>
        </el-form-item>
      </el-form>
    </section>

    <section class="oa-card">
      <el-table
        v-loading="loading"
        :data="rows"
        stripe
      >
        <el-table-column type="expand">
          <template #default="{ row }">
            <div class="expand-detail">
              <div><span class="dl">追踪 ID：</span>{{ row.traceId || '—' }}</div>
              <div><span class="dl">业务：</span>{{ [row.bizType, row.bizId].filter(Boolean).join(' #') || '—' }}</div>
              <div><span class="dl">UA：</span>{{ row.ua || '—' }}</div>
              <div><span class="dl">参数：</span><span class="mono">{{ row.param || '—' }}</span></div>
              <div v-if="row.errMsg">
                <span class="dl err">错误：</span><span class="mono err">{{ row.errMsg }}</span>
              </div>
            </div>
          </template>
        </el-table-column>
        <el-table-column
          prop="opAt"
          label="操作时间"
          width="170"
        />
        <el-table-column
          prop="username"
          label="操作人"
          width="120"
        >
          <template #default="{ row }">
            {{ row.username || '—' }}
          </template>
        </el-table-column>
        <el-table-column
          prop="module"
          label="模块"
          width="110"
        >
          <template #default="{ row }">
            {{ row.module || '—' }}
          </template>
        </el-table-column>
        <el-table-column
          prop="action"
          label="动作"
          min-width="120"
        >
          <template #default="{ row }">
            {{ row.action || '—' }}
          </template>
        </el-table-column>
        <el-table-column
          label="方法 / 路径"
          min-width="240"
        >
          <template #default="{ row }">
            <el-tag
              size="small"
              effect="plain"
              type="info"
            >
              {{ row.method || '—' }}
            </el-tag>
            <span class="url">{{ row.url || '—' }}</span>
          </template>
        </el-table-column>
        <el-table-column
          prop="ip"
          label="来源IP"
          width="130"
        >
          <template #default="{ row }">
            {{ row.ip || '—' }}
          </template>
        </el-table-column>
        <el-table-column
          label="结果"
          width="90"
          align="center"
        >
          <template #default="{ row }">
            <el-tag
              :type="row.result === 1 ? 'success' : 'danger'"
              effect="dark"
            >
              {{ row.result === 1 ? '成功' : '失败' }}
            </el-tag>
          </template>
        </el-table-column>
        <el-table-column
          label="耗时"
          width="90"
          align="right"
        >
          <template #default="{ row }">
            {{ row.costMs != null ? row.costMs + ' ms' : '—' }}
          </template>
        </el-table-column>
      </el-table>

      <div class="pagination">
        <el-pagination
          v-model:current-page="page.pageNo"
          v-model:page-size="page.pageSize"
          background
          layout="total, sizes, prev, pager, next, jumper"
          :total="page.total"
          :page-sizes="[10, 20, 50, 100]"
          @current-change="load"
          @size-change="onSizeChange"
        />
      </div>
    </section>
  </div>
</template>

<script setup lang="ts">
import { reactive, ref, computed, onMounted } from 'vue'
import { Search, Refresh } from '@element-plus/icons-vue'
import { systemApi, type LogOpRow } from '@/api/system'

const filter = reactive<{ operator: string; module: string; keyword: string }>({
  operator: '',
  module: '',
  keyword: '',
})
const dateRange = ref<[string, string] | null>(null)
const startAt = computed(() => dateRange.value?.[0])
const endAt = computed(() => dateRange.value?.[1])

const page = reactive({ pageNo: 1, pageSize: 20, total: 0 })
const rows = ref<LogOpRow[]>([])
const loading = ref(false)

async function load() {
  loading.value = true
  try {
    const res = await systemApi.searchLogs({
      operator: filter.operator || undefined,
      module: filter.module || undefined,
      keyword: filter.keyword || undefined,
      startAt: startAt.value || undefined,
      endAt: endAt.value || undefined,
      pageNo: page.pageNo,
      pageSize: page.pageSize,
    })
    rows.value = res.records
    page.total = res.total
  } finally {
    loading.value = false
  }
}

function reload() {
  page.pageNo = 1
  load()
}
function onSizeChange() {
  page.pageNo = 1
  load()
}
function resetFilter() {
  filter.operator = ''
  filter.module = ''
  filter.keyword = ''
  dateRange.value = null
  reload()
}

onMounted(load)
</script>

<style scoped lang="scss">
@use '@/styles/variables.scss' as *;

.logs-page { display: flex; flex-direction: column; gap: $sp-5; }
.filter { padding: $sp-4 $sp-5 0; }
.pagination { padding: $sp-4 $sp-5; display: flex; justify-content: flex-end; }
.url { margin-left: $sp-2; color: $text-secondary; font-size: $fs-sm; }
.expand-detail {
  padding: $sp-3 $sp-5;
  display: flex; flex-direction: column; gap: $sp-2;
  font-size: $fs-sm; color: $text-secondary;
  .dl { color: $text-tertiary; }
  .mono { font-family: monospace; word-break: break-all; }
  .err { color: var(--el-color-danger); }
}
</style>
