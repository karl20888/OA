<template>
  <el-card shadow="never">
    <template #header>
      <div style="display:flex;align-items:center;justify-content:space-between;">
        <span>Java 流程子服务健康检查（经 Rust 主体代理）</span>
        <el-button
          type="primary"
          :loading="loading"
          @click="load"
        >
          刷新
        </el-button>
      </div>
    </template>
    <el-descriptions
      v-if="data"
      :column="2"
      border
    >
      <el-descriptions-item label="服务">
        {{ data.service }}
      </el-descriptions-item>
      <el-descriptions-item label="状态">
        <el-tag :type="data.status === 'ok' ? 'success' : 'danger'">
          {{ data.status }}
        </el-tag>
      </el-descriptions-item>
      <el-descriptions-item label="Flowable 版本">
        {{ data.flowableVersion }}
      </el-descriptions-item>
      <el-descriptions-item label="引擎">
        {{ data.engine }}
      </el-descriptions-item>
      <el-descriptions-item label="部署数">
        {{ data.deployments }}
      </el-descriptions-item>
      <el-descriptions-item label="流程定义数">
        {{ data.processDefinitions }}
      </el-descriptions-item>
    </el-descriptions>
    <el-alert
      v-else
      type="info"
      :title="loading ? '加载中…' : '尚未加载'"
    />
  </el-card>
</template>

<script setup lang="ts">
import { ref, onActivated } from 'vue'
import http from '@/api/client'

const data = ref<Record<string, any> | null>(null)
const loading = ref(false)

async function load() {
  loading.value = true
  try {
    data.value = await http.get<any, Record<string, any>>('/flow/health')
  } finally {
    loading.value = false
  }
}

onActivated(load)
</script>
