<template>
  <div class="layout">
    <AppSidebar :collapsed="app.sidebarCollapsed" />
    <main class="main">
      <AppHeader />
      <AppTabBar />
      <div class="content">
        <RouterView v-slot="{ Component, route }">
          <transition
            name="fade-slide"
            mode="out-in"
          >
            <!-- 按 route.path 缓存已访问页面（最多 20 个，LRU 淘汰）。
                 注意：keep-alive 的 include/exclude 按「组件 name」匹配，
                 之前误传路由 path 导致永不命中、形同没缓存，故改用 :max。 -->
            <keep-alive :max="20">
              <component
                :is="Component"
                :key="route.path"
              />
            </keep-alive>
          </transition>
        </RouterView>
      </div>
    </main>
  </div>
</template>

<script setup lang="ts">
import { watch } from 'vue'
import { useRoute } from 'vue-router'
import AppSidebar from '@/components/AppSidebar.vue'
import AppHeader from '@/components/AppHeader.vue'
import AppTabBar from '@/components/AppTabBar.vue'
import { useAppStore } from '@/stores/app'
import { useTabsStore } from '@/stores/tabs'

const app   = useAppStore()
const tabs  = useTabsStore()
const route = useRoute()

// 路由进来即注册 tab
watch(
  () => route.path,
  () => tabs.open(route),
  { immediate: true },
)
</script>

<style scoped lang="scss">
@use '@/styles/variables.scss' as *;

.layout {
  display: flex;
  height: 100vh;
  overflow: hidden;
}

.main {
  flex: 1; min-width: 0;
  display: flex; flex-direction: column;
  background: $bg-page;
}

.content {
  flex: 1;
  overflow: auto;
  padding: $sp-5;
  // 把主内容区设为独立的「布局 + 绘制」边界：侧边栏折叠/展开时(width 变化)，
  // 浏览器不再让整页 DOM 树参与重排、也不重绘本区域以外的内容——
  // 折叠动画的逐帧成本被圈死在这个盒子内，是消除卡顿的关键一招。
  contain: layout paint;
}

.fade-slide-enter-active,
.fade-slide-leave-active {
  transition: opacity $dur-base $ease, transform $dur-base $ease;
}
.fade-slide-enter-from {
  opacity: 0; transform: translateY(8px);
}
.fade-slide-leave-to {
  opacity: 0; transform: translateY(-4px);
}
</style>
