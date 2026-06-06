<template>
  <CardList
    :items="items"
    :loading="loading"
    empty-text="近期无会议安排"
  />
</template>

<script setup lang="ts">
import { ref, markRaw, onMounted, onActivated } from 'vue'
import dayjs from 'dayjs'
import { Calendar } from '@element-plus/icons-vue'
import CardList from '../parts/CardList.vue'
import type { CardListItem } from '../parts/types'
import { officeApi, type Meeting } from '@/api/office'

const items = ref<CardListItem[]>([])
const loading = ref(true)

async function load() {
  loading.value = true
  try {
    const rows = await officeApi.meetings()
    const now = Date.now()
    const upcoming = (rows || [])
      .filter(m => dayjs(m.endTime).isValid() && dayjs(m.endTime).valueOf() >= now)
      .sort((a, b) => dayjs(a.startTime).valueOf() - dayjs(b.startTime).valueOf())
    const list: Meeting[] = upcoming.length ? upcoming : (rows || [])
    items.value = list.slice(0, 8).map((m): CardListItem => ({
      key: m.id,
      icon: markRaw(Calendar),
      iconLevel: 'info',
      title: m.title,
      sub: m.roomName || undefined,
      extra: dayjs(m.startTime).isValid() ? dayjs(m.startTime).format('MM-DD HH:mm') : '',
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
