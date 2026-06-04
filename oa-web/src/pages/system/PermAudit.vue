<script setup lang="ts">
import { ref, onMounted } from 'vue'
import { ElMessage } from 'element-plus'
import { Download } from '@element-plus/icons-vue'
import { orgApi, permChangeTypeText, dataScopeText, type PermLogRow } from '@/api/org'
import UserSelect from '@/components/common/UserSelect.vue'

// 权限审计（item6/item14）：权限变更留痕查询 + 异常预警 + 账号权限校验 + 报表导出。
const rows = ref<PermLogRow[]>([])
const loading = ref(false)
const onlyAlert = ref(false)
const alertCount = ref(0)

async function load() {
  loading.value = true
  try {
    rows.value = await orgApi.permLogs({ onlyAlert: onlyAlert.value })
    const alerts = await orgApi.permLogAlerts()
    alertCount.value = alerts.length
  } catch {
    ElMessage.error('加载权限审计日志失败')
  } finally {
    loading.value = false
  }
}

function typeText(t: string) {
  return permChangeTypeText[t] || t
}

// ── 账号权限校验（item14）：查任意账号当前权限点 + 数据范围 ──
const queryUid = ref<number | null>(null)
const querying = ref(false)
const queryResult = ref<{ permissions: string[]; dataScope: number } | null>(null)
async function queryUserPerms() {
  const uid = queryUid.value
  if (!uid) return
  querying.value = true
  try {
    queryResult.value = await orgApi.userPerms(uid)
  } catch {
    ElMessage.error('查询账号权限失败')
  } finally {
    querying.value = false
  }
}

// ── 审计报表导出（item14）：前端生成 CSV（带 BOM 防 Excel 中文乱码）──
function csvCell(v: unknown): string {
  const s = String(v ?? '')
  return /[",\n]/.test(s) ? `"${s.replace(/"/g, '""')}"` : s
}
function exportCsv() {
  const header = ['ID', '变更类型', '对象', '操作人', '变更前', '变更后', '预警', '时间']
  const lines = rows.value.map((r) =>
    [
      r.id,
      typeText(r.changeType),
      `${r.targetType}:${r.targetId}`,
      r.operatorName || `#${r.operatorId}`,
      r.beforeVal || '',
      r.afterVal || '',
      r.isAlert ? '异常' : '',
      r.createdAt,
    ]
      .map(csvCell)
      .join(','),
  )
  const csv = '﻿' + [header.join(','), ...lines].join('\n')
  const blob = new Blob([csv], { type: 'text/csv;charset=utf-8' })
  const url = URL.createObjectURL(blob)
  const a = document.createElement('a')
  a.href = url
  a.download = `权限审计_${new Date().toISOString().slice(0, 10)}.csv`
  a.click()
  URL.revokeObjectURL(url)
}

onMounted(load)
</script>

<template>
  <div class="perm-audit">
    <!-- 账号权限校验（item14）-->
    <section class="oa-card check-card">
      <div class="oa-card-header">
        <span class="title">账号权限校验</span>
        <span class="subtitle">核验任意账号当前生效的权限点与数据范围</span>
      </div>
      <div class="check-body">
        <UserSelect
          v-model="queryUid"
          placeholder="选择要核验的账号"
          style="width: 280px"
        />
        <el-button
          type="primary"
          :loading="querying"
          :disabled="!queryUid"
          @click="queryUserPerms"
        >
          查询权限
        </el-button>
        <template v-if="queryResult">
          <el-tag
            type="warning"
            effect="plain"
          >
            数据范围：{{ dataScopeText[queryResult.dataScope] || queryResult.dataScope }}
          </el-tag>
          <span class="muted">共 {{ queryResult.permissions.length }} 个权限点</span>
        </template>
      </div>
      <div
        v-if="queryResult"
        class="perm-tags"
      >
        <el-tag
          v-for="p in queryResult.permissions"
          :key="p"
          size="small"
          effect="plain"
        >
          {{ p }}
        </el-tag>
        <el-empty
          v-if="!queryResult.permissions.length"
          description="该账号无显式权限点（或为最小可见 / 超管通配）"
          :image-size="40"
        />
      </div>
    </section>

    <!-- 权限变更审计 -->
    <div class="toolbar">
      <h3>权限变更审计</h3>
      <div class="ops">
        <el-tag
          v-if="alertCount > 0"
          type="danger"
          effect="dark"
        >
          异常预警 {{ alertCount }}
        </el-tag>
        <el-checkbox
          v-model="onlyAlert"
          @change="load"
        >
          仅看异常
        </el-checkbox>
        <el-button
          :icon="Download"
          :disabled="!rows.length"
          @click="exportCsv"
        >
          导出 CSV
        </el-button>
        <el-button
          :loading="loading"
          @click="load"
        >
          刷新
        </el-button>
      </div>
    </div>
    <el-table
      v-loading="loading"
      :data="rows"
      stripe
      border
      size="small"
    >
      <el-table-column
        prop="id"
        label="ID"
        width="70"
      />
      <el-table-column
        label="变更类型"
        width="130"
      >
        <template #default="{ row }">
          <el-tag
            size="small"
            :type="row.isAlert ? 'danger' : 'info'"
          >
            {{ typeText(row.changeType) }}
          </el-tag>
        </template>
      </el-table-column>
      <el-table-column
        label="对象"
        width="160"
      >
        <template #default="{ row }">
          {{ row.targetType }}:{{ row.targetId }}
        </template>
      </el-table-column>
      <el-table-column
        label="操作人"
        width="140"
      >
        <template #default="{ row }">
          {{ row.operatorName || `#${row.operatorId}` }}
        </template>
      </el-table-column>
      <el-table-column
        prop="beforeVal"
        label="变更前"
        show-overflow-tooltip
      />
      <el-table-column
        prop="afterVal"
        label="变更后"
        show-overflow-tooltip
      />
      <el-table-column
        label="预警"
        width="80"
      >
        <template #default="{ row }">
          <el-tag
            v-if="row.isAlert"
            type="danger"
            size="small"
          >
            异常
          </el-tag>
          <span v-else>—</span>
        </template>
      </el-table-column>
      <el-table-column
        prop="createdAt"
        label="时间"
        width="170"
      />
    </el-table>
  </div>
</template>

<style scoped>
.perm-audit { display: flex; flex-direction: column; gap: 16px; }
.check-card { padding-bottom: 12px; }
.check-body {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 12px 16px;
  flex-wrap: wrap;
}
.perm-tags {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
  padding: 0 16px 12px;
}
.muted { color: var(--text-tertiary); font-size: 13px; }
.toolbar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  margin-bottom: 4px;
}
.toolbar .ops {
  display: flex;
  align-items: center;
  gap: 12px;
}
</style>
