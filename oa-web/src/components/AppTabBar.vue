<template>
  <div class="tab-bar">
    <div class="tabs-scroll">
      <div
        v-for="t in tabs.tabs"
        :key="t.path"
        class="tab"
        :class="{ active: t.path === tabs.activePath }"
        @click="navigate(t.fullPath)"
        @contextmenu.prevent="openMenu($event, t.path)"
      >
        <el-icon
          v-if="t.icon"
          :size="14"
        >
          <component :is="t.icon" />
        </el-icon>
        <span class="t-title">{{ t.title }}</span>
        <el-icon
          v-if="t.closable"
          class="close"
          @click.stop="closeTab(t.path)"
        >
          <Close />
        </el-icon>
      </div>
    </div>

    <div class="tab-actions">
      <el-dropdown
        trigger="click"
        @command="onAction"
      >
        <button class="action-btn">
          <el-icon><MoreFilled /></el-icon>
        </button>
        <template #dropdown>
          <el-dropdown-menu>
            <el-dropdown-item command="refresh">
              <el-icon><Refresh /></el-icon>刷新当前
            </el-dropdown-item>
            <el-dropdown-item command="closeCurrent">
              <el-icon><Close /></el-icon>关闭当前
            </el-dropdown-item>
            <el-dropdown-item command="closeOthers">
              <el-icon><Remove /></el-icon>关闭其他
            </el-dropdown-item>
            <el-dropdown-item command="closeAll">
              <el-icon><CircleClose /></el-icon>关闭所有
            </el-dropdown-item>
          </el-dropdown-menu>
        </template>
      </el-dropdown>
    </div>

    <!-- 右键菜单 -->
    <ul
      v-show="ctx.show"
      class="ctx-menu"
      :style="ctx.style"
      @click.stop
    >
      <li
        :class="{ disabled: !ctxTabClosable }"
        @click="doCtx('close')"
      >
        <el-icon><Close /></el-icon>关闭标签
      </li>
      <li @click="doCtx('others')">
        <el-icon><Remove /></el-icon>关闭其他
      </li>
      <li @click="doCtx('all')">
        <el-icon><CircleClose /></el-icon>关闭所有
      </li>
    </ul>
  </div>
</template>

<script setup lang="ts">
import { reactive, computed, onMounted, onBeforeUnmount } from 'vue'
import { useRouter } from 'vue-router'
import {
  Close, MoreFilled, Refresh, Remove, CircleClose,
} from '@element-plus/icons-vue'
import { useTabsStore } from '@/stores/tabs'

const tabs = useTabsStore()
const router = useRouter()

const ctx = reactive({ show: false, x: 0, y: 0, path: '', style: '' })

const ctxTabClosable = computed(() =>
  tabs.tabs.find(t => t.path === ctx.path)?.closable ?? false,
)

function navigate(fullPath: string) {
  router.push(fullPath)
}

function closeTab(path: string) {
  const next = tabs.close(path)
  if (next) router.push(next)
}

function onAction(cmd: string) {
  switch (cmd) {
    case 'refresh':      window.location.reload(); break
    case 'closeCurrent': closeTab(tabs.activePath); break
    case 'closeOthers':  tabs.closeOthers(tabs.activePath); break
    case 'closeAll':     router.push(tabs.closeAll()); break
  }
}

function openMenu(e: MouseEvent, path: string) {
  ctx.show = true
  ctx.path = path
  ctx.style = `left:${e.clientX}px;top:${e.clientY}px`
}

function closeMenu() {
  ctx.show = false
}

function doCtx(kind: 'close' | 'others' | 'all') {
  if (kind === 'close' && ctxTabClosable.value) closeTab(ctx.path)
  else if (kind === 'others') tabs.closeOthers(ctx.path)
  else if (kind === 'all') router.push(tabs.closeAll())
  closeMenu()
}

onMounted(() => document.addEventListener('click', closeMenu))
onBeforeUnmount(() => document.removeEventListener('click', closeMenu))
</script>

<style scoped lang="scss">
@use '@/styles/variables.scss' as *;

.tab-bar {
  position: relative;
  height: $tabs-height;
  background: $bg-card;
  border-bottom: 1px solid $border-light;
  display: flex; align-items: center;
  padding: 0 $sp-3 0 $sp-2;
  user-select: none;
}

.tabs-scroll {
  flex: 1; min-width: 0;
  display: flex; align-items: center; gap: 2px;
  overflow-x: auto;
  scrollbar-width: none;
  &::-webkit-scrollbar { display: none; }
}

.tab {
  flex-shrink: 0;
  display: inline-flex; align-items: center; gap: 6px;
  height: 28px; padding: 0 10px 0 12px;
  border-radius: $radius-sm;
  background: transparent;
  color: $text-secondary;
  font-size: $fs-sm;
  cursor: pointer;
  transition: all $dur-fast $ease;
  position: relative;

  &:hover { background: $bg-hover; color: $text-primary; }

  &.active {
    background: rgba(37, 99, 235, 0.08);
    color: var(--brand-primary);
    font-weight: 500;
    &::before {
      content: '';
      position: absolute; left: 0; right: 0; bottom: -4px;
      height: 2px;
      background: var(--brand-primary);
      border-radius: $radius-full;
    }
  }

  .close {
    width: 16px; height: 16px;
    border-radius: $radius-full;
    display: grid; place-items: center;
    margin-left: 2px;
    &:hover { background: rgba(0,0,0,0.08); color: $color-danger; }
  }
}

.action-btn {
  width: 28px; height: 28px;
  border: none; background: transparent;
  border-radius: $radius-sm;
  cursor: pointer;
  color: $text-secondary;
  &:hover { background: $bg-hover; color: $text-primary; }
}

.ctx-menu {
  position: fixed;
  z-index: $z-modal;
  background: $bg-card;
  border: 1px solid $border-light;
  box-shadow: $shadow-lg;
  border-radius: $radius-md;
  padding: 4px 0;
  list-style: none;
  margin: 0;
  min-width: 140px;
  font-size: $fs-sm;
  li {
    display: flex; align-items: center; gap: $sp-2;
    padding: 8px $sp-3;
    cursor: pointer;
    color: $text-primary;
    &:hover { background: $bg-hover; }
    &.disabled { color: $text-disabled; cursor: not-allowed; pointer-events: none; }
  }
}
</style>
