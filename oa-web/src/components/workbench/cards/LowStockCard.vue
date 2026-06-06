<template>
  <CardList
    :items="items"
    :loading="loading"
    empty-text="库存充足，无低库存项"
  />
</template>

<script setup lang="ts">
import { ref, markRaw, onMounted, onActivated } from 'vue'
import { Goods } from '@element-plus/icons-vue'
import CardList from '../parts/CardList.vue'
import type { CardListItem } from '../parts/types'
import { officeApi } from '@/api/office'

const items = ref<CardListItem[]>([])
const loading = ref(true)

async function load() {
  loading.value = true
  try {
    const rows = await officeApi.lowSupplies()
    items.value = (rows || []).map((s): CardListItem => ({
      key: s.id,
      icon: markRaw(Goods),
      iconLevel: 'mid',
      title: s.name,
      sub: `库存 ${s.stock}${s.unit || ''} / 阈值 ${s.lowThreshold}`,
      extra: s.category || '',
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
