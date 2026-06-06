<template>
  <CardList
    :items="items"
    :loading="loading"
    empty-text="没有逾期任务，节奏不错 👍"
  />
</template>

<script setup lang="ts">
import { ref, markRaw, onMounted, onActivated } from 'vue'
import { AlarmClock } from '@element-plus/icons-vue'
import CardList from '../parts/CardList.vue'
import type { CardListItem } from '../parts/types'
import { officeApi } from '@/api/office'

const items = ref<CardListItem[]>([])
const loading = ref(true)

async function load() {
  loading.value = true
  try {
    const r = await officeApi.overdueTasks()
    items.value = (r?.items || []).map((t): CardListItem => ({
      key: t.id,
      icon: markRaw(AlarmClock),
      iconLevel: 'high',
      title: t.title,
      sub: t.assigneeName ? `负责人 ${t.assigneeName}` : undefined,
      extra: t.dueDate || '',
      to: '/office',
    }))
  } catch {
    items.value = []
  } finally {
    loading.value = false
  }
}
onMounted(load)
onActivated(load)
</script>
