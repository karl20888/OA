<template>
  <!-- 自研固定侧栏（非 el-drawer）：只占自身宽度、不蒙全屏，
       故编辑态下左侧栅格全程可拖拽/缩放/移除，且可从本栏拖卡入栅格。 -->
  <transition name="wb-lib">
    <aside
      v-if="open"
      class="wb-lib-panel"
    >
      <header class="wb-lib-hd">
        <div class="lib-hd-text">
          <div class="lib-hd-title">
            卡片素材库
          </div>
          <div class="lib-hd-sub">
            拖拽卡片到左侧栅格，或点击添加
          </div>
        </div>
        <button
          class="wb-lib-close"
          title="结束编辑"
          @click="emit('close')"
        >
          <el-icon :size="18">
            <Close />
          </el-icon>
        </button>
      </header>

      <div class="wb-lib-search">
        <el-input
          v-model="kw"
          placeholder="搜索卡片…"
          :prefix-icon="Search"
          clearable
          size="small"
        />
      </div>

      <div class="wb-lib-body">
        <template
          v-for="cat in groups"
          :key="cat.key"
        >
          <div
            v-if="cat.cards.length"
            class="lib-group"
          >
            <div class="lib-group-title">
              {{ cat.label }}
            </div>
            <div class="lib-cards">
              <div
                v-for="c in cat.cards"
                :key="c.type"
                class="lib-card"
                :class="{ added: isAdded(c.type) }"
                :draggable="!isAdded(c.type)"
                :title="isAdded(c.type) ? '已在工作台' : `添加「${c.title}」`"
                @dragstart="onDragStart(c.type, $event)"
                @drag="emit('item-drag')"
                @dragend="emit('item-dragend')"
                @click="onAdd(c.type)"
              >
                <span class="lib-card-icon">
                  <el-icon :size="17"><component :is="c.icon" /></el-icon>
                </span>
                <span class="lib-card-title">{{ c.title }}</span>
                <el-icon
                  class="lib-mark"
                  :size="14"
                >
                  <Select v-if="isAdded(c.type)" />
                  <Plus v-else />
                </el-icon>
              </div>
            </div>
          </div>
        </template>
        <div
          v-if="!hasAny"
          class="lib-empty"
        >
          没有匹配的卡片
        </div>
      </div>

      <footer class="wb-lib-footer">
        <el-button
          :icon="RefreshLeft"
          @click="emit('reset')"
        >
          恢复默认
        </el-button>
        <div class="lib-footer-right">
          <el-button @click="emit('close')">
            取消
          </el-button>
          <el-button
            type="primary"
            :icon="Check"
            :loading="saving"
            @click="emit('save')"
          >
            完成
          </el-button>
        </div>
      </footer>
    </aside>
  </transition>
</template>

<script setup lang="ts">
import { ref, computed } from 'vue'
import { Search, Plus, Select, Close, RefreshLeft, Check } from '@element-plus/icons-vue'
import { useAuthStore } from '@/stores/auth'
import { visibleCards, CATEGORY_ORDER, CATEGORY_LABEL } from './cardRegistry'

const props = defineProps<{ open: boolean; addedTypes: string[]; saving?: boolean }>()
const emit = defineEmits<{
  close: []
  add: [type: string]
  save: []
  reset: []
  'item-dragstart': [type: string]
  'item-drag': []
  'item-dragend': []
}>()

const auth = useAuthStore()
const kw = ref('')

const groups = computed(() => {
  const k = kw.value.trim().toLowerCase()
  const all = visibleCards(auth)
  return CATEGORY_ORDER.map(cat => ({
    key: cat,
    label: CATEGORY_LABEL[cat],
    cards: all.filter(c => c.category === cat && (!k || c.title.toLowerCase().includes(k))),
  }))
})
const hasAny = computed(() => groups.value.some(g => g.cards.length))

function isAdded(type: string) { return props.addedTypes.includes(type) }

function onAdd(type: string) {
  if (!isAdded(type)) emit('add', type)
}
function onDragStart(type: string, e: DragEvent) {
  if (isAdded(type)) { e.preventDefault(); return }
  e.dataTransfer?.setData('text/plain', type)
  if (e.dataTransfer) e.dataTransfer.effectAllowed = 'copy'
  emit('item-dragstart', type)
}
</script>

<style scoped lang="scss">
@use '@/styles/variables.scss' as *;

.wb-lib-panel {
  position: fixed; top: 0; right: 0; bottom: 0;
  width: 320px; z-index: 1500;
  display: flex; flex-direction: column;
  background: var(--bg-card);
  border-left: 1px solid var(--border-light);
  box-shadow: $shadow-lg;
}

// 滑入/滑出
.wb-lib-enter-active, .wb-lib-leave-active { transition: transform $dur-base $ease; }
.wb-lib-enter-from, .wb-lib-leave-to { transform: translateX(100%); }

.wb-lib-hd {
  display: flex; align-items: flex-start; justify-content: space-between;
  padding: $sp-4;
  border-bottom: 1px solid var(--border-light);
}
.lib-hd-title { font-size: $fs-md; font-weight: 600; color: var(--text-primary); }
.lib-hd-sub { margin-top: 2px; font-size: $fs-xs; color: var(--text-tertiary); }
.wb-lib-close {
  border: none; background: transparent; cursor: pointer;
  color: var(--text-tertiary); padding: 2px; border-radius: $radius-sm;
  display: grid; place-items: center;
  &:hover { color: var(--text-primary); background: var(--bg-hover); }
}

.wb-lib-search { padding: $sp-3 $sp-4; }
.wb-lib-body { flex: 1; min-height: 0; overflow-y: auto; padding: 0 $sp-4 $sp-4; }

.lib-group { margin-bottom: $sp-4; }
.lib-group-title {
  font-size: $fs-xs; font-weight: 600; color: var(--text-tertiary);
  margin-bottom: $sp-2; letter-spacing: 0.04em;
}
.lib-cards { display: grid; grid-template-columns: 1fr 1fr; gap: $sp-2; }
.lib-card {
  position: relative;
  display: flex; align-items: center; gap: $sp-2;
  padding: $sp-3;
  border: 1px solid var(--border-light);
  border-radius: $radius-md;
  background: var(--bg-card);
  cursor: grab;
  user-select: none;
  transition: border-color $dur-fast $ease, box-shadow $dur-fast $ease, transform $dur-fast $ease;
  &:hover { border-color: var(--brand-primary); box-shadow: $shadow-sm; transform: translateY(-1px); }
  &:active { cursor: grabbing; }
  &.added {
    cursor: default; opacity: 0.55; background: var(--bg-page);
    &:hover { border-color: var(--border-light); box-shadow: none; transform: none; }
  }
}
.lib-card-icon { color: var(--brand-primary); display: grid; place-items: center; flex-shrink: 0; }
.lib-card-title {
  flex: 1; min-width: 0; font-size: $fs-sm; color: var(--text-primary);
  overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
}
.lib-mark { color: var(--text-tertiary); flex-shrink: 0; }
.added .lib-mark { color: $color-success; }
.lib-empty { padding: $sp-8 $sp-4; text-align: center; color: var(--text-tertiary); font-size: $fs-sm; }

.wb-lib-footer {
  display: flex; align-items: center; justify-content: space-between; gap: $sp-2;
  padding: $sp-3 $sp-4;
  border-top: 1px solid var(--border-light);
}
.lib-footer-right { display: flex; gap: $sp-2; }
</style>
