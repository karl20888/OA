<template>
  <div class="cc-page">
    <header class="page-header">
      <div>
        <h2 class="page-title">
          抄送给我
        </h2>
        <p class="page-subtitle">
          流程发起人抄送给您知会的流程（点击行查看并标记已读）
        </p>
      </div>
      <el-radio-group
        v-model="status"
        @change="onStatusChange"
      >
        <el-radio-button value="unread">
          未读{{ unreadCount ? `（${unreadCount}）` : '' }}
        </el-radio-button>
        <el-radio-button value="all">
          全部
        </el-radio-button>
      </el-radio-group>
    </header>

    <div
      v-loading="loading"
      class="oa-card list"
    >
      <el-table
        :data="rows"
        stripe
        style="width:100%"
        empty-text="暂无抄送"
        @row-click="onRowClick"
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
            <a class="link">{{ row.title || row.processKey }}</a>
            <div class="cell-meta">
              <el-tag
                size="small"
                type="primary"
              >
                {{ row.processKey }}
              </el-tag>
              <el-tag
                v-if="!row.readAt"
                size="small"
                type="danger"
                effect="plain"
              >
                未读
              </el-tag>
            </div>
          </template>
        </el-table-column>
        <el-table-column
          label="抄送人"
          width="160"
        >
          <template #default="{ row }">
            {{ nameOf(row.fromUserId) }}
          </template>
        </el-table-column>
        <el-table-column
          label="实例"
          width="160"
        >
          <template #default="{ row }">
            <code class="mono">{{ row.instanceId.slice(0, 12) }}…</code>
          </template>
        </el-table-column>
        <el-table-column
          label="抄送时间"
          width="180"
        >
          <template #default="{ row }">
            {{ fmtTime(row.createdAt) }}
          </template>
        </el-table-column>
      </el-table>

      <div class="pagination">
        <span class="muted">共 {{ rows.length }} 条</span>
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
import { ref, onActivated } from 'vue'
import { ccApi, type FlowCc } from '@/api/flow'
import ApprovalDrawer from '@/components/flow/ApprovalDrawer.vue'
import { useUserNames } from '@/composables/useUserNames'

const { nameOf, preload } = useUserNames()

const loading = ref(false)
const rows    = ref<FlowCc[]>([])
const status  = ref<'unread' | 'all'>('unread')
const unreadCount = ref(0)

const drawerVisible    = ref(false)
const drawerInstanceId = ref<string>('')

async function load() {
  loading.value = true
  try {
    rows.value = await ccApi.ccList(status.value)
    preload(rows.value.map(r => r.fromUserId).filter((x): x is number => x != null))
  } catch {
    rows.value = []
  } finally {
    loading.value = false
  }
  loadUnread()
}

async function loadUnread() {
  try {
    const r = await ccApi.ccUnreadCount()
    unreadCount.value = r?.count ?? 0
  } catch { /* */ }
}

function onStatusChange() {
  load()
}

async function onRowClick(row: FlowCc) {
  drawerInstanceId.value = row.instanceId
  drawerVisible.value = true
  if (!row.readAt) {
    try {
      await ccApi.ccRead(row.id)
      row.readAt = new Date().toISOString()
      loadUnread()
      // 未读视图下：标记已读后从当前列表移除
      if (status.value === 'unread') {
        rows.value = rows.value.filter(r => r.id !== row.id)
      }
    } catch { /* 拦截器已 toast */ }
  }
}

function fmtTime(t?: string): string {
  if (!t) return '—'
  const d = new Date(t)
  if (isNaN(d.getTime())) return t
  const pad = (n: number) => n.toString().padStart(2, '0')
  return `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())} ${pad(d.getHours())}:${pad(d.getMinutes())}`
}

onActivated(load)
</script>

<style scoped lang="scss">
@use '@/styles/variables.scss' as *;

.cc-page { display: flex; flex-direction: column; gap: $sp-5; }
.page-header { display: flex; justify-content: space-between; align-items: center; }
.link { color: var(--brand-primary); cursor: pointer; font-weight: 500; }
.cell-meta { display: flex; gap: $sp-2; align-items: center; margin-top: 4px; }
.muted { color: $text-tertiary; font-size: $fs-sm; }
.mono  { font-family: ui-monospace, monospace; font-size: 13px; }
.pagination { padding: $sp-4 $sp-5; display: flex; justify-content: flex-end; }
:deep(.el-table__row) { cursor: pointer; }
</style>
