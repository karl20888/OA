<template>
  <div
    v-loading="loading"
    class="ct-wrap"
  >
    <div class="ct-grid">
      <div
        v-for="t in tiles"
        :key="t.label"
        class="ct-tile"
        :class="{ clickable: !!t.to }"
        :style="{ '--accent': t.color || 'var(--brand-primary)' }"
        @click="onClick(t)"
      >
        <div class="ct-value">
          {{ t.value }}<span
            v-if="t.unit"
            class="ct-unit"
          >{{ t.unit }}</span>
        </div>
        <div class="ct-label">
          {{ t.label }}
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { useRouter } from 'vue-router'
import type { StatTile } from './types'

withDefaults(defineProps<{
  tiles: StatTile[]
  loading?: boolean
}>(), { loading: false })

const router = useRouter()
function onClick(t: StatTile) { if (t.to) router.push(t.to) }
</script>

<style scoped lang="scss">
@use '@/styles/variables.scss' as *;

.ct-wrap { height: 100%; padding: $sp-4; }
.ct-grid {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(96px, 1fr));
  gap: $sp-3;
  height: 100%;
}
.ct-tile {
  position: relative;
  padding: $sp-3 $sp-4;
  border: 1px solid var(--border-light);
  border-radius: $radius-md;
  background: var(--bg-page);
  display: flex; flex-direction: column; justify-content: center;
  overflow: hidden;
  &::before {
    content: ''; position: absolute; left: 0; top: 0; bottom: 0; width: 3px;
    background: var(--accent);
  }
  &.clickable {
    cursor: pointer;
    transition: transform $dur-fast $ease, box-shadow $dur-fast $ease;
    &:hover { transform: translateY(-2px); box-shadow: $shadow-md; }
  }
}
.ct-value {
  font-size: $fs-2xl; font-weight: 700; color: $text-primary; line-height: 1.1;
}
.ct-unit { font-size: $fs-sm; font-weight: 500; color: $text-secondary; margin-left: 2px; }
.ct-label { margin-top: 4px; font-size: $fs-xs; color: $text-tertiary; }
</style>
