<script setup lang="ts">
import { ref, onMounted } from 'vue'
import { ElMessage } from 'element-plus'
import { orgApi, permChangeTypeText, type PermLogRow } from '@/api/org'

// 权限审计（item6）：权限变更留痕查询 + 异常预警。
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

onMounted(load)
</script>

<template>
  <div class="perm-audit">
    <div class="toolbar">
      <h3>权限审计</h3>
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
.toolbar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  margin-bottom: 12px;
}
.toolbar .ops {
  display: flex;
  align-items: center;
  gap: 12px;
}
</style>
