<template>
  <aside
    class="sidebar"
    :class="{ collapsed }"
  >
    <div class="logo-area">
      <img
        v-if="app.brandValue('sys.brand.logo')"
        :src="app.brandValue('sys.brand.logo')"
        class="logo-img"
        alt="logo"
      >
      <el-icon
        v-else
        :size="22"
        class="logo-icon"
      >
        <Cpu />
      </el-icon>
      <!-- 不加过渡：与栏宽一起瞬间显隐，避免折叠时文字延后淡出而错位露脸 -->
      <!-- 系统名读品牌 store（item1）：系统参数改 sys.app.name 后此处即时同步 -->
      <span
        v-if="!collapsed"
        class="logo-text"
      >{{ app.appName }}</span>
    </div>

    <el-menu
      :collapse="collapsed"
      :collapse-transition="false"
      :default-active="route.path"
      :default-openeds="defaultOpens"
      :unique-opened="true"
      router
      class="oa-menu"
      background-color="#0f172a"
      text-color="#cbd5e1"
      active-text-color="#ffffff"
    >
      <template
        v-for="m in visibleMenus"
        :key="m.path"
      >
        <!-- 一级有子菜单 -->
        <el-sub-menu
          v-if="m.children?.length"
          :index="m.path"
        >
          <template #title>
            <el-icon><component :is="m.icon || 'Folder'" /></el-icon>
            <span>{{ m.title }}</span>
            <el-tag
              v-if="m.badge"
              type="danger"
              effect="dark"
              size="small"
              class="badge"
            >
              {{ m.badge }}
            </el-tag>
          </template>
          <el-menu-item
            v-for="c in m.children"
            :key="c.path"
            :index="c.path"
          >
            <el-icon><component :is="c.icon || 'Minus'" /></el-icon>
            <template #title>
              <span>{{ c.title }}</span>
              <el-tag
                v-if="c.badge"
                type="danger"
                effect="dark"
                size="small"
                class="badge"
              >
                {{ c.badge }}
              </el-tag>
            </template>
          </el-menu-item>
        </el-sub-menu>

        <!-- 一级无子菜单 -->
        <el-menu-item
          v-else
          :index="m.path"
        >
          <el-icon><component :is="m.icon || 'Folder'" /></el-icon>
          <template #title>
            <span>{{ m.title }}</span>
            <el-tag
              v-if="m.badge"
              type="danger"
              effect="dark"
              size="small"
              class="badge"
            >
              {{ m.badge }}
            </el-tag>
          </template>
        </el-menu-item>
      </template>
    </el-menu>
  </aside>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { useRoute } from 'vue-router'
import { Cpu } from '@element-plus/icons-vue'
import { menus, filterMenusByPerm } from '@/config/menu'
import { useAuthStore } from '@/stores/auth'
import { useAppStore } from '@/stores/app'

defineProps<{ collapsed: boolean }>()
const route = useRoute()
const auth  = useAuthStore()
const app   = useAppStore()

// 按当前用户权限过滤菜单：普通用户看不到 admin 专属菜单，admin('*') 仍全开。
const visibleMenus = computed(() => filterMenusByPerm(menus, (c) => auth.hasPerm(c)))
const defaultOpens = computed(() => visibleMenus.value.filter(m => m.children?.length).map(m => m.path))
</script>

<style scoped lang="scss">
@use '@/styles/variables.scss' as *;

.sidebar {
  background: $sidebar-bg;
  display: flex; flex-direction: column;
  width: $sidebar-width;
  // 按需求关闭折叠动画：宽度直接瞬间切换，不再逐帧重排，彻底消除卡顿。
  overflow: hidden;

  &.collapsed { width: $sidebar-width-collapsed; }
}

.logo-area {
  height: $header-height;
  background: $sidebar-logo-bg;
  display: flex; align-items: center; gap: $sp-3;
  padding: 0 $sp-5;
  border-bottom: 1px solid rgba(255,255,255,0.04);
  color: #fff;
  .logo-icon { color: #67e8f9; }
  .logo-img { width: 26px; height: 26px; border-radius: 6px; object-fit: cover; flex: none; }
  .logo-text {
    font-size: $fs-lg; font-weight: 700;
    letter-spacing: 1px;
    background: linear-gradient(120deg, #67e8f9, #ffffff);
    -webkit-background-clip: text; background-clip: text;
    -webkit-text-fill-color: transparent;
  }
}

.oa-menu {
  border-right: none;
  flex: 1;
  overflow-y: auto;
  overflow-x: hidden;
  // 把二级菜单下拉引发的重排局限在菜单子树内，不再向上波及整页布局。
  contain: layout paint;
  // 按需求关闭二级菜单展开/折叠的高度过渡动画(EP 把 collapse-transition 内联在
  // .el-menu--inline 上，用 !important 覆盖内联样式)：展开/收起瞬间到位、零卡顿。
  :deep(.el-menu--inline) { transition: none !important; }

  :deep(.el-menu-item),
  :deep(.el-sub-menu__title) {
    height: 44px; line-height: 44px;
    margin: 2px $sp-2;
    border-radius: $radius-md;
    // 原 transition:all 会让折叠时每个菜单项的 width/padding 等布局属性也一起做动画，
    // 逐项触发重排，是卡顿主因之一。这里只过渡背景色/文字色(非布局属性)。
    transition: background-color $dur-fast $ease, color $dur-fast $ease;

    &:hover { background: $sidebar-bg-hover !important; }
  }
  :deep(.el-menu-item.is-active) {
    background: $sidebar-bg-active !important;
    color: #fff !important;
    box-shadow: 0 4px 12px rgba(37, 99, 235, 0.35);
  }
  :deep(.el-sub-menu .el-menu-item) {
    background: #0a1224 !important;
    padding-left: $sp-12 !important;
    &.is-active { background: $sidebar-bg-active !important; }
  }
  :deep(.el-sub-menu.is-opened > .el-sub-menu__title .el-sub-menu__icon-arrow) {
    color: #67e8f9;
  }
}

.badge {
  margin-left: auto;
  margin-right: $sp-2;
  height: 18px;
  line-height: 16px;
  padding: 0 6px;
  font-size: 11px;
}

// 折叠时隐藏 badge / logo 文字
.sidebar.collapsed .badge { display: none; }
</style>
