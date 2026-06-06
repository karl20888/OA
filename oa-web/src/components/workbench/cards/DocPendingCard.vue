<template>
  <CardList
    :items="items"
    :loading="loading"
    empty-text="暂无待办公文"
  />
</template>

<script setup lang="ts">
import { ref, markRaw, onMounted, onActivated } from 'vue'
import { Document } from '@element-plus/icons-vue'
import CardList from '../parts/CardList.vue'
import type { CardListItem } from '../parts/types'
import { docApi } from '@/api/doc'

const items = ref<CardListItem[]>([])
const loading = ref(true)

async function load() {
  loading.value = true
  try {
    const rows = await docApi.pendingIncoming()
    items.value = (rows || []).map((d): CardListItem => ({
      key: d.id,
      icon: markRaw(Document),
      iconLevel: 'mid',
      title: d.title,
      sub: d.source ? `来文单位：${d.source}` : undefined,
      extra: d.dueDate || '',
      to: '/doc/documents',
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
