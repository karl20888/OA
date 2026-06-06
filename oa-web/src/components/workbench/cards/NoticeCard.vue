<template>
  <CardList
    :items="items"
    :loading="loading"
    empty-text="暂无通知公告"
  />
</template>

<script setup lang="ts">
import { ref, onMounted, onActivated } from 'vue'
import dayjs from 'dayjs'
import CardList from '../parts/CardList.vue'
import type { CardListItem } from '../parts/types'
import { notificationApi } from '@/api/notification'

const items = ref<CardListItem[]>([])
const loading = ref(true)

const NOTICE_TAG: Record<string, { label: string; type: CardListItem['tagType'] }> = {
  flow: { label: '流程', type: 'primary' },
  announce: { label: '公告', type: 'danger' },
  system: { label: '系统', type: 'info' },
  todo: { label: '待办', type: 'warning' },
}

function noticeTime(t: string): string {
  const d = dayjs(t)
  if (!d.isValid()) return t
  if (d.isSame(dayjs(), 'day')) return `今天 ${d.format('HH:mm')}`
  if (d.isSame(dayjs().subtract(1, 'day'), 'day')) return `昨天 ${d.format('HH:mm')}`
  return d.format('MM-DD')
}

async function load() {
  loading.value = true
  try {
    const r = await notificationApi.list({ pageNo: 1, pageSize: 8 })
    items.value = (r.records || []).map((n): CardListItem => {
      const t = NOTICE_TAG[n.type] || { label: '通知', type: 'info' as const }
      return {
        key: n.id,
        tag: t.label,
        tagType: t.type,
        title: n.title,
        extra: noticeTime(n.createdAt),
        to: n.link || '/notifications',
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
