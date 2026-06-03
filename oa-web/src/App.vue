<template>
  <!-- 按需模式下无全局 app.use(ElementPlus, { locale })，故在此用 config-provider 注入中文化，
       覆盖分页/日期选择/表格空态等内置文案，避免回退英文。 -->
  <el-config-provider :locale="zhCn">
    <RouterView />
  </el-config-provider>
</template>

<script setup lang="ts">
import zhCn from 'element-plus/es/locale/lang/zh-cn'
// 路由顶层容器
</script>

<style scoped>
:global(html, body, #app) {
  height: 100%;
  margin: 0;
  padding: 0;
}
</style>
