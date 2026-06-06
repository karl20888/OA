<template>
  <CardList
    :items="items"
    :loading="loading"
    empty-text="资产状态良好，无预警"
  />
</template>

<script setup lang="ts">
import { ref, markRaw, onMounted, onActivated } from 'vue'
import { Box } from '@element-plus/icons-vue'
import CardList from '../parts/CardList.vue'
import type { CardListItem } from '../parts/types'
import { assetApi, type Asset } from '@/api/asset'

const items = ref<CardListItem[]>([])
const loading = ref(true)

async function load() {
  loading.value = true
  try {
    const r = await assetApi.alerts()
    const rows: CardListItem[] = []
    const push = (list: Asset[] | undefined, prefix: string, level: 'high' | 'mid', subOf: (a: Asset) => string) => {
      (list || []).forEach(a => rows.push({
        key: `${prefix}${a.id}`, icon: markRaw(Box), iconLevel: level,
        title: a.name, sub: subOf(a), extra: a.assetNo, to: '/asset/ledger',
      }))
    }
    push(r?.warrantyExpiring, 'w', 'high', a => `保修到期 ${a.warrantyUntil || ''}`)
    push(r?.maintainDue, 'm', 'high', a => `保养到期 ${a.nextMaintainAt || ''}`)
    push(r?.idleOver90d, 'i', 'mid', () => '闲置超 90 天')
    items.value = rows.slice(0, 12)
  } catch {
    items.value = []
  } finally {
    loading.value = false
  }
}
onMounted(load)
onActivated(load)
</script>
