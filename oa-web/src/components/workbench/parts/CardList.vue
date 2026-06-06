<template>
  <div
    v-loading="loading"
    class="cl-wrap"
  >
    <ul
      v-if="items.length"
      class="cl-list"
      :class="{ dense }"
    >
      <li
        v-for="it in items"
        :key="it.key"
        class="cl-row"
        @click="onClick(it)"
      >
        <span
          v-if="it.icon"
          class="cl-icon"
          :class="it.iconLevel ? `lv-${it.iconLevel}` : ''"
        >
          <el-icon :size="15"><component :is="it.icon" /></el-icon>
        </span>
        <el-tag
          v-if="it.tag"
          class="cl-tag"
          size="small"
          :type="it.tagType || 'info'"
          effect="plain"
        >
          {{ it.tag }}
        </el-tag>
        <div class="cl-main">
          <div class="cl-title">
            {{ it.title }}
          </div>
          <div
            v-if="it.sub"
            class="cl-sub"
          >
            {{ it.sub }}
          </div>
        </div>
        <span
          v-if="it.extra"
          class="cl-extra"
        >{{ it.extra }}</span>
      </li>
    </ul>
    <div
      v-else-if="!loading"
      class="cl-empty"
    >
      {{ emptyText }}
    </div>
  </div>
</template>

<script setup lang="ts">
import { useRouter } from 'vue-router'
import type { CardListItem } from './types'

withDefaults(defineProps<{
  items: CardListItem[]
  loading?: boolean
  emptyText?: string
  dense?: boolean
}>(), {
  loading: false,
  emptyText: '暂无数据',
  dense: false,
})

const emit = defineEmits<{ select: [item: CardListItem] }>()
const router = useRouter()

function onClick(it: CardListItem) {
  if (it.to) router.push(it.to)
  else emit('select', it)
}
</script>

<style scoped lang="scss">
@use '@/styles/variables.scss' as *;

.cl-wrap { height: 100%; min-height: 60px; }
.cl-list { list-style: none; padding: 0; margin: 0; }
.cl-row {
  display: flex; align-items: center; gap: $sp-3;
  padding: $sp-3 $sp-4;
  border-bottom: 1px solid $border-light;
  cursor: pointer;
  transition: background $dur-fast $ease;
  &:hover { background: $bg-hover; }
  &:last-child { border-bottom: none; }
}
.dense .cl-row { padding: $sp-2 $sp-4; }
.cl-icon {
  width: 30px; height: 30px; flex-shrink: 0;
  border-radius: $radius-md;
  display: grid; place-items: center;
  background: color-mix(in srgb, var(--brand-primary) 12%, transparent);
  color: var(--brand-primary);
  &.lv-high { background: color-mix(in srgb, $color-danger 14%, transparent); color: $color-danger; }
  &.lv-mid  { background: color-mix(in srgb, $color-warning 16%, transparent); color: $color-warning; }
  &.lv-info { background: color-mix(in srgb, var(--brand-primary) 14%, transparent); color: var(--brand-primary); }
}
.cl-tag { flex-shrink: 0; }
.cl-main { flex: 1; min-width: 0; }
.cl-title {
  font-size: $fs-sm; color: $text-primary;
  overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
}
.cl-sub {
  margin-top: 2px; font-size: $fs-xs; color: $text-tertiary;
  overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
}
.cl-extra { flex-shrink: 0; font-size: $fs-xs; color: $text-tertiary; }
.cl-empty {
  padding: $sp-6 $sp-5; text-align: center;
  color: $text-tertiary; font-size: $fs-sm;
}
</style>
