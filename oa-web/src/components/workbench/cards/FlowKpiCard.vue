<template>
  <CardTiles
    :tiles="tiles"
    :loading="loading"
  />
</template>

<script setup lang="ts">
import { ref, onMounted, onActivated } from 'vue'
import http from '@/api/client'
import CardTiles from '../parts/CardTiles.vue'
import type { StatTile } from '../parts/types'

const loading = ref(true)
const tiles = ref<StatTile[]>([
  { label: '我的待办', value: 0, color: '#3b82f6', to: '/flow/todo' },
  { label: '我发起的', value: 0, color: '#10b981', to: '/flow/started' },
  { label: '我已审批', value: 0, color: '#06b6d4', to: '/flow/my-approved' },
  { label: '已部署流程', value: 0, color: '#a855f7', to: '/flow/definitions' },
])

async function load() {
  loading.value = true
  try {
    const r = await http.get<any, any>('/flow/dashboard')
    const v = [r.todoCount, r.startedCount, r.approvedCount, r.definitionsCount]
    tiles.value = tiles.value.map((t, i) => ({ ...t, value: Number(v[i] || 0) }))
  } catch {
    /* 拦截器已 toast，保留 0 值占位 */
  } finally {
    loading.value = false
  }
}
onMounted(load)
onActivated(load)
</script>
