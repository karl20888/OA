<template>
  <div class="not-found">
    <div class="nf-content">
      <div class="code">
        404
      </div>
      <h1>页面走丢了</h1>
      <p>您访问的页面不存在或已被删除</p>
      <el-button
        type="primary"
        size="large"
        @click="$router.replace('/portal')"
      >
        <el-icon><HomeFilled /></el-icon>返回工作台
      </el-button>
    </div>
  </div>
</template>

<script setup lang="ts">
import { HomeFilled } from '@element-plus/icons-vue'
</script>

<style scoped lang="scss">
@use '@/styles/variables.scss' as *;
.not-found {
  height: 100vh;
  display: grid; place-items: center;
  background: $gradient-ocean;
  color: #fff;
}
.nf-content { text-align: center; padding: $sp-8; }
.code {
  font-size: 144px; font-weight: 800; line-height: 1;
  background: linear-gradient(120deg, #67e8f9, #fef3c7);
  -webkit-background-clip: text; background-clip: text;
  -webkit-text-fill-color: transparent;
  margin-bottom: $sp-4;
}
h1 { font-size: $fs-2xl; font-weight: 600; margin: 0 0 $sp-2; }
p { opacity: 0.7; margin-bottom: $sp-6; }
</style>
