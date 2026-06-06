<template>
  <div class="cal-card">
    <div class="cal-today">
      <div class="cal-date">
        {{ todayNum }}
      </div>
      <div class="cal-meta">
        <div>{{ todayMonth }}</div>
        <div>{{ todayWeek }}</div>
      </div>
    </div>
    <CardList
      :items="items"
      :loading="loading"
      empty-text="近期无节假日安排"
      dense
    />
  </div>
</template>

<script setup lang="ts">
import { ref, markRaw, onMounted, onActivated } from 'vue'
import dayjs from 'dayjs'
import { Calendar } from '@element-plus/icons-vue'
import CardList from '../parts/CardList.vue'
import type { CardListItem } from '../parts/types'
import { systemApi } from '@/api/system'

const now = dayjs()
const todayNum = now.format('DD')
const todayMonth = now.format('YYYY 年 M 月')
const todayWeek = now.format('dddd')

const items = ref<CardListItem[]>([])
const loading = ref(true)

async function load() {
  loading.value = true
  try {
    const rows = await systemApi.listHolidays()
    const today = dayjs().startOf('day')
    items.value = (rows || [])
      .filter(h => dayjs(h.holidayDate).isValid() && !dayjs(h.holidayDate).isBefore(today))
      .sort((a, b) => dayjs(a.holidayDate).valueOf() - dayjs(b.holidayDate).valueOf())
      .slice(0, 8)
      .map((h): CardListItem => {
        const diff = dayjs(h.holidayDate).startOf('day').diff(today, 'day')
        return {
          key: h.id,
          icon: markRaw(Calendar),
          iconLevel: 'info',
          title: h.name,
          sub: diff === 0 ? '就是今天' : `还有 ${diff} 天`,
          extra: dayjs(h.holidayDate).format('MM-DD'),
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

<style scoped lang="scss">
@use '@/styles/variables.scss' as *;
.cal-card { height: 100%; display: flex; flex-direction: column; }
.cal-today {
  display: flex; align-items: center; gap: $sp-4;
  padding: $sp-4 $sp-4 $sp-3;
  border-bottom: 1px solid $border-light;
}
.cal-date { font-size: 40px; font-weight: 700; line-height: 1; color: var(--brand-primary); }
.cal-meta { font-size: $fs-sm; color: $text-secondary; line-height: 1.5; }
</style>
