<template>
  <div class="sc-grid">
    <div
      v-for="m in shortcuts"
      :key="m.path"
      class="sc-item"
      @click="go(m.path)"
    >
      <el-icon :size="20">
        <component :is="m.icon || 'Menu'" />
      </el-icon>
      <span class="sc-label">{{ m.title }}</span>
    </div>
    <div
      v-if="!shortcuts.length"
      class="sc-empty"
    >
      暂无可用入口
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { useRouter } from 'vue-router'
import { useAuthStore } from '@/stores/auth'
import { menus, filterMenusByPerm, flatLeaves } from '@/config/menu'

const auth = useAuthStore()
const router = useRouter()

// 常用入口：按权限过滤后的可路由叶子，剔除工作台自身与隐藏项，取前 10。
const shortcuts = computed(() =>
  flatLeaves(filterMenusByPerm(menus, auth.hasPerm))
    .filter(m => !m.hidden && m.path !== '/portal')
    .slice(0, 10),
)

function go(p: string) { router.push(p) }
</script>

<style scoped lang="scss">
@use '@/styles/variables.scss' as *;
.sc-grid {
  height: 100%;
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(76px, 1fr));
  gap: $sp-2;
  padding: $sp-4;
  align-content: start;
}
.sc-item {
  display: flex; flex-direction: column; align-items: center; gap: $sp-2;
  padding: $sp-3 $sp-2;
  border-radius: $radius-md;
  cursor: pointer;
  color: var(--brand-primary);
  transition: background $dur-fast $ease, transform $dur-fast $ease;
  &:hover { background: $bg-hover; transform: translateY(-2px); }
}
.sc-label {
  font-size: $fs-xs; color: $text-secondary;
  max-width: 100%; overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
}
.sc-empty { grid-column: 1 / -1; text-align: center; color: $text-tertiary; font-size: $fs-sm; padding: $sp-5; }
</style>
