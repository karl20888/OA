<template>
  <div
    v-loading="loading"
    class="weather-card"
  >
    <template v-if="w">
      <div class="w-emoji">
        {{ emoji }}
      </div>
      <div class="w-temp">
        {{ Math.round(w.temperature) }}°
      </div>
      <div class="w-text">
        {{ w.text }}
      </div>
      <div class="w-city">
        {{ w.city }}
      </div>
    </template>
    <div
      v-else-if="!loading"
      class="w-empty"
    >
      天气暂不可用
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, onMounted, onActivated } from 'vue'
import { weatherApi, PRESET_CITIES, type Weather } from '@/api/weather'

const w = ref<Weather | null>(null)
const loading = ref(true)

// WMO weather_code → emoji
function weatherEmoji(code: number): string {
  if (code === 0) return '☀️'
  if (code <= 3) return '⛅'
  if (code <= 48) return '🌫️'
  if (code <= 67) return '🌧️'
  if (code <= 77) return '❄️'
  if (code <= 82) return '🌦️'
  if (code <= 86) return '🌨️'
  return '⛈️'
}
const emoji = computed(() => (w.value ? weatherEmoji(w.value.code) : ''))

async function load() {
  loading.value = true
  try {
    const c = PRESET_CITIES[0]
    w.value = await weatherApi.current({ lat: c.lat, lon: c.lon, city: c.name })
  } catch {
    w.value = null
  } finally {
    loading.value = false
  }
}
onMounted(load)
onActivated(load)
</script>

<style scoped lang="scss">
@use '@/styles/variables.scss' as *;
.weather-card {
  height: 100%; min-height: 80px;
  display: flex; flex-direction: column; align-items: center; justify-content: center;
  gap: 2px; padding: $sp-3;
}
.w-emoji { font-size: 38px; line-height: 1; }
.w-temp { font-size: $fs-3xl; font-weight: 700; color: $text-primary; line-height: 1.1; }
.w-text { font-size: $fs-sm; color: $text-secondary; }
.w-city { font-size: $fs-xs; color: $text-tertiary; }
.w-empty { color: $text-tertiary; font-size: $fs-sm; }
</style>
