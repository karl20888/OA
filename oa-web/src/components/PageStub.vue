<template>
  <div class="page-stub">
    <header class="page-header">
      <h2 class="page-title">
        {{ title }}
      </h2>
      <p class="page-subtitle">
        {{ subtitle }}
      </p>
    </header>

    <div class="oa-card stub-card">
      <el-icon
        class="stub-icon"
        :size="48"
      >
        <component :is="icon" />
      </el-icon>
      <div class="stub-title">
        {{ stubTitle }}
      </div>
      <div class="stub-desc">
        {{ stubDesc }}
      </div>

      <div class="stub-roadmap">
        <div class="rm-label">
          完整版交付计划：
        </div>
        <ul>
          <li
            v-for="item in roadmap"
            :key="item.week"
          >
            <el-tag
              size="small"
              type="info"
              effect="plain"
            >
              {{ item.week }}
            </el-tag>
            {{ item.task }}
          </li>
        </ul>
      </div>

      <el-button
        type="primary"
        plain
        @click="$router.push('/portal')"
      >
        <el-icon><HomeFilled /></el-icon>
        返回工作台
      </el-button>
    </div>
  </div>
</template>

<script setup lang="ts">
import { HomeFilled } from '@element-plus/icons-vue'

defineProps<{
  title: string
  subtitle?: string
  icon: any
  stubTitle?: string
  stubDesc?: string
  roadmap?: { week: string; task: string }[]
}>()
</script>

<style scoped lang="scss">
@use '@/styles/variables.scss' as *;

.stub-card {
  padding: $sp-12 $sp-8;
  text-align: center;
  display: flex; flex-direction: column; align-items: center; gap: $sp-3;
  min-height: 460px;
}
.stub-icon {
  color: var(--brand-primary);
  background: var(--bg-page);
  border-radius: $radius-full;
  padding: $sp-4;
  margin-bottom: $sp-3;
}
.stub-title {
  font-size: $fs-xl; font-weight: 600; color: $text-primary;
}
.stub-desc {
  color: $text-tertiary; font-size: $fs-sm; max-width: 480px; line-height: 1.7;
}
.stub-roadmap {
  text-align: left;
  background: $bg-page;
  padding: $sp-4 $sp-5;
  border-radius: $radius-md;
  margin-top: $sp-3;
  width: 100%;
  max-width: 520px;
  .rm-label {
    font-size: $fs-xs; color: $text-tertiary;
    margin-bottom: $sp-2;
  }
  ul {
    list-style: none; padding: 0; margin: 0;
    li {
      display: flex; align-items: center; gap: $sp-3;
      padding: $sp-2 0;
      font-size: $fs-sm; color: $text-secondary;
    }
  }
}
</style>
