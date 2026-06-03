<template>
  <div class="notif-page">
    <header class="page-header">
      <h2 class="page-title">
        通知中心
      </h2>
      <p class="page-subtitle">
        流程审批 / 公告 / 系统消息聚合 · 点击查看详情或标记已读
      </p>
    </header>

    <section class="oa-card">
      <div class="toolbar">
        <div class="filters">
          <el-radio-group
            v-model="onlyUnread"
            @change="reload"
          >
            <el-radio-button :value="false">
              全部
            </el-radio-button>
            <el-radio-button :value="true">
              未读
            </el-radio-button>
          </el-radio-group>
          <el-select
            v-model="typeFilter"
            placeholder="按类型"
            clearable
            style="width: 130px"
            @change="reload"
          >
            <el-option
              label="流程"
              value="flow"
            />
            <el-option
              label="公告"
              value="announce"
            />
            <el-option
              label="系统"
              value="system"
            />
            <el-option
              label="待办"
              value="todo"
            />
          </el-select>
        </div>
        <el-button
          :icon="Select"
          @click="onMarkAllRead"
        >
          全部已读
        </el-button>
      </div>

      <el-table
        v-loading="loading"
        :data="rows"
        stripe
        @row-click="onRowClick"
      >
        <el-table-column
          label=""
          width="44"
          align="center"
        >
          <template #default="{ row }">
            <span
              class="dot"
              :class="{ on: !row.isRead }"
            />
          </template>
        </el-table-column>
        <el-table-column
          label="类型"
          width="90"
        >
          <template #default="{ row }">
            <el-tag
              size="small"
              effect="plain"
              :type="tagType(row.type)"
            >
              {{ typeLabel(row.type) }}
            </el-tag>
          </template>
        </el-table-column>
        <el-table-column
          label="标题"
          min-width="220"
          show-overflow-tooltip
        >
          <template #default="{ row }">
            <span
              v-if="row.isPinned"
              title="已置顶"
            >📌 </span>
            <span :class="{ unread: !row.isRead }">{{ row.title }}</span>
          </template>
        </el-table-column>
        <el-table-column
          label="内容"
          min-width="300"
          show-overflow-tooltip
        >
          <template #default="{ row }">
            {{ row.content || '—' }}
          </template>
        </el-table-column>
        <el-table-column
          prop="createdAt"
          label="时间"
          width="170"
        />
        <el-table-column
          label="操作"
          width="150"
          align="center"
          fixed="right"
        >
          <template #default="{ row }">
            <el-button
              v-if="!row.isRead"
              link
              size="small"
              @click.stop="markOne(row)"
            >
              标记已读
            </el-button>
            <el-button
              v-if="row.link"
              link
              size="small"
              type="primary"
              @click.stop="goLink(row)"
            >
              查看
            </el-button>
            <el-button
              link
              size="small"
              @click.stop="togglePin(row)"
            >
              {{ row.isPinned ? '取消置顶' : '置顶' }}
            </el-button>
          </template>
        </el-table-column>
      </el-table>
      <el-empty
        v-if="!rows.length && !loading"
        description="暂无通知"
      />

      <div class="pagination">
        <el-pagination
          v-model:current-page="page.current"
          v-model:page-size="page.size"
          background
          layout="total, sizes, prev, pager, next, jumper"
          :total="page.total"
          :page-sizes="[10, 20, 50]"
          @current-change="reload"
          @size-change="reload"
        />
      </div>
    </section>
  </div>
</template>

<script setup lang="ts">
import { reactive, ref, onActivated } from 'vue'
import { useRouter } from 'vue-router'
import { ElMessage } from 'element-plus'
import { Select } from '@element-plus/icons-vue'
import { notificationApi, type Notification } from '@/api/notification'

const router = useRouter()
const onlyUnread = ref(false)
const typeFilter = ref<string>()
const rows = ref<Notification[]>([])
const loading = ref(false)
const page = reactive({ current: 1, size: 20, total: 0 })

const TYPE_LABEL: Record<string, string> = { flow: '流程', announce: '公告', system: '系统', todo: '待办' }
const TAG_TYPE: Record<string, string> = { flow: 'primary', announce: 'success', system: 'info', todo: 'warning' }
function typeLabel(t: string) { return TYPE_LABEL[t] || '其他' }
function tagType(t: string) { return TAG_TYPE[t] || 'info' }

async function reload() {
  loading.value = true
  try {
    const res = await notificationApi.list({
      unreadOnly: onlyUnread.value || undefined,
      type: typeFilter.value || undefined,
      pageNo: page.current,
      pageSize: page.size,
    })
    rows.value = res.records
    page.total = res.total
  } finally {
    loading.value = false
  }
}

async function togglePin(row: Notification) {
  if (row.isPinned) await notificationApi.unpin(row.id)
  else await notificationApi.pin(row.id)
  reload()
}

async function markOne(row: Notification) {
  await notificationApi.markRead(row.id)
  row.isRead = true
}
async function onMarkAllRead() {
  await notificationApi.markAllRead()
  ElMessage.success('已全部标为已读')
  reload()
}
function goLink(row: Notification) {
  if (row.link) router.push(row.link)
}
async function onRowClick(row: Notification) {
  if (!row.isRead) await markOne(row)
  goLink(row)
}

onActivated(reload)
</script>

<style scoped lang="scss">
@use '@/styles/variables.scss' as *;

.notif-page { display: flex; flex-direction: column; gap: $sp-5; }
.toolbar {
  display: flex; justify-content: space-between; align-items: center;
  padding: $sp-3 $sp-4;
  border-bottom: 1px solid $border-light;
}
.filters { display: flex; gap: $sp-3; align-items: center; }
.dot {
  display: inline-block; width: 8px; height: 8px; border-radius: $radius-full;
  background: transparent;
  &.on { background: var(--brand-primary); }
}
.unread { font-weight: 600; }
.pagination { padding: $sp-4; display: flex; justify-content: flex-end; }
</style>
