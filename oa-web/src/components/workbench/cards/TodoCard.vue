<template>
  <CardList
    :items="items"
    :loading="loading"
    empty-text="暂无待办，去发起一笔流程吧 🎉"
  />
</template>

<script setup lang="ts">
import { ref, onMounted, onActivated } from 'vue'
import CardList from '../parts/CardList.vue'
import type { CardListItem } from '../parts/types'
import { flowApi, type FlowTask } from '@/api/flow'

const items = ref<CardListItem[]>([])
const loading = ref(true)

function elapsed(t?: string): string {
  if (!t) return ''
  const ms = Date.now() - new Date(t).getTime()
  if (isNaN(ms) || ms < 0) return ''
  const h = Math.round(ms / 3_600_000)
  return h >= 24 ? `${Math.round(h / 24)} 天` : `${h} h`
}

async function load() {
  loading.value = true
  try {
    const r = await flowApi.todo({ pageSize: 8 })
    items.value = (r.items || []).map((t: FlowTask): CardListItem => ({
      key: t.id,
      tag: t.processKey,
      tagType: 'primary',
      title: `${t.processName || t.processKey} · ${t.name}`,
      sub: t.variables?.applicantUsername ? `发起人 ${t.variables.applicantUsername}` : undefined,
      extra: elapsed(t.createTime),
      to: '/flow/todo',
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
