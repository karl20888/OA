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

// 跨域全量计数（GET /admin/reports/overview，仅管理员）。键→中文标签映射，取常用 12 项。
const FIELDS: [string, string][] = [
  ['flowStarted', '流程发起'],
  ['flowApproved', '流程通过'],
  ['employees', '员工'],
  ['contracts', '合同'],
  ['assets', '资产'],
  ['docsIncoming', '收文'],
  ['docsOutgoing', '发文'],
  ['meetings', '会议'],
  ['vehicles', '车辆'],
  ['tasks', '任务'],
  ['integApps', '集成应用'],
  ['attendance', '考勤'],
]

const loading = ref(true)
const tiles = ref<StatTile[]>(FIELDS.map(([, label]) => ({ label, value: 0 })))

async function load() {
  loading.value = true
  try {
    const r = await http.get<any, any>('/admin/reports/overview')
    tiles.value = FIELDS.map(([key, label]) => ({ label, value: Number(r?.[key] || 0) }))
  } catch {
    /* 拦截器已 toast，保留 0 值占位 */
  } finally {
    loading.value = false
  }
}
onMounted(load)
onActivated(load)
</script>
