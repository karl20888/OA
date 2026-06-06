<template>
  <CardList
    :items="items"
    :loading="loading"
    empty-text="近期无合同到期"
  />
</template>

<script setup lang="ts">
import { ref, markRaw, onMounted, onActivated } from 'vue'
import { Tickets } from '@element-plus/icons-vue'
import CardList from '../parts/CardList.vue'
import type { CardListItem } from '../parts/types'
import { hrApi, CONTRACT_TYPE } from '@/api/hr'

const items = ref<CardListItem[]>([])
const loading = ref(true)

async function load() {
  loading.value = true
  try {
    const rows = await hrApi.expiringContracts()
    items.value = (rows || []).map((c): CardListItem => ({
      key: c.id,
      icon: markRaw(Tickets),
      iconLevel: 'high',
      title: `${c.empName || '—'} · ${CONTRACT_TYPE[c.type] || c.type}`,
      sub: c.contractNo,
      extra: c.endDate || '',
      to: '/hr/employees',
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
