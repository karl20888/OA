<template>
  <CardList
    :items="items"
    :loading="loading"
    empty-text="还没有发起过流程"
  />
</template>

<script setup lang="ts">
import { ref, onMounted, onActivated } from 'vue'
import dayjs from 'dayjs'
import CardList from '../parts/CardList.vue'
import type { CardListItem } from '../parts/types'
import { flowApi, type FlowInstance } from '@/api/flow'

const items = ref<CardListItem[]>([])
const loading = ref(true)

const STATUS: Record<string, { label: string; type: CardListItem['tagType'] }> = {
  running: { label: '进行中', type: 'primary' },
  completed: { label: '已完成', type: 'success' },
  terminated: { label: '已终止', type: 'info' },
}

async function load() {
  loading.value = true
  try {
    const r = await flowApi.searchInstances({ status: 'all', pageSize: 8 })
    items.value = (r.items || []).map((it: FlowInstance): CardListItem => {
      const s = STATUS[it.status] || { label: it.status, type: 'info' as const }
      return {
        key: it.id,
        tag: s.label,
        tagType: s.type,
        title: it.processName || it.processKey,
        sub: it.businessKey || undefined,
        extra: dayjs(it.startTime).isValid() ? dayjs(it.startTime).format('MM-DD HH:mm') : '',
        to: '/flow/started',
      }
    })
  } catch {
    items.value = []
  } finally {
    loading.value = false
  }
}
onMounted(load)
onActivated(load)
</script>
