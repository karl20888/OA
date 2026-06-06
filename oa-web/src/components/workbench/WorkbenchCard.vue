<template>
  <div
    class="wb-card oa-card"
    :class="{ editing }"
  >
    <div class="wb-card-hd">
      <span class="wb-hd-icon">
        <el-icon :size="15"><component :is="meta.icon" /></el-icon>
      </span>
      <span class="wb-hd-title">{{ meta.title }}</span>
      <span class="wb-hd-actions">
        <template v-if="editing">
          <el-icon
            class="wb-grip"
            title="拖动调整位置"
          ><Rank /></el-icon>
          <button
            class="wb-remove"
            title="移除卡片"
            @mousedown.stop
            @pointerdown.stop
            @touchstart.stop
            @click.stop="emit('remove')"
          >
            <el-icon :size="14"><Close /></el-icon>
          </button>
        </template>
        <a
          v-else-if="meta.to"
          class="wb-more"
          @click.stop="go"
        >查看 <el-icon :size="11"><ArrowRight /></el-icon></a>
      </span>
    </div>
    <div class="wb-card-bd">
      <component :is="meta.component" />
    </div>
  </div>
</template>

<script setup lang="ts">
import { useRouter } from 'vue-router'
import { Rank, Close, ArrowRight } from '@element-plus/icons-vue'
import type { CardMeta } from './cardRegistry'

const props = defineProps<{ meta: CardMeta; editing?: boolean }>()
const emit = defineEmits<{ remove: [] }>()
const router = useRouter()

function go() { if (props.meta.to) router.push(props.meta.to) }
</script>

<style scoped lang="scss">
@use '@/styles/variables.scss' as *;

.wb-card { height: 100%; display: flex; flex-direction: column; }
.wb-card-hd {
  display: flex; align-items: center; gap: $sp-2;
  padding: $sp-3 $sp-4;
  border-bottom: 1px solid var(--border-light);
  flex-shrink: 0;
}
.editing .wb-card-hd { cursor: move; }
.wb-hd-icon { color: var(--brand-primary); display: grid; place-items: center; flex-shrink: 0; }
.wb-hd-title {
  flex: 1; min-width: 0;
  font-size: $fs-sm; font-weight: 600; color: var(--text-primary);
  overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
}
.wb-hd-actions { display: flex; align-items: center; gap: $sp-2; flex-shrink: 0; }
.wb-more {
  font-size: $fs-xs; color: var(--brand-primary); cursor: pointer;
  display: inline-flex; align-items: center; gap: 2px;
}
.wb-grip { color: var(--text-tertiary); cursor: move; }
.wb-remove {
  border: none; background: transparent; cursor: pointer;
  color: var(--text-tertiary);
  display: grid; place-items: center; padding: 2px;
  border-radius: $radius-sm;
  transition: color $dur-fast $ease, background $dur-fast $ease;
  &:hover { color: $color-danger; background: color-mix(in srgb, $color-danger 12%, transparent); }
}
.wb-card-bd { flex: 1; min-height: 0; overflow: auto; }
// 编辑态：body 不响应指针，既防误触卡内链接跳转，又让整卡可从任意处拖动。
.editing .wb-card-bd { pointer-events: none; }
</style>
