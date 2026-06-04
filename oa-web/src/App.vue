<template>
  <!-- 按需模式下无全局 app.use(ElementPlus, { locale })，故在此用 config-provider 注入中文化，
       覆盖分页/日期选择/表格空态等内置文案，避免回退英文。 -->
  <el-config-provider :locale="zhCn">
    <RouterView />
  </el-config-provider>
</template>

<script setup lang="ts">
import { onMounted } from 'vue'
import zhCn from 'element-plus/es/locale/lang/zh-cn'
import { systemApi } from '@/api/system'
import { useAppStore } from '@/stores/app'
import { useAuthStore } from '@/stores/auth'

// 启动即拉取品牌配置（公开接口 /system/branding），让系统名 / Logo / 版权全局生效（item1）。
// 失败（后端未就绪）时静默保留默认品牌，不阻断应用。
const app = useAppStore()
const auth = useAuthStore()
onMounted(async () => {
  try {
    const b = await systemApi.getBranding()
    if (b) {
      app.setBranding(b)
      document.title = app.appName
    }
  } catch {
    /* 保留默认品牌 */
  }
  // 已登录则同步用户偏好（item3 跨设备 / 刷新恢复）
  if (auth.token) app.loadFromServer()
})
</script>

<style scoped>
:global(html, body, #app) {
  height: 100%;
  margin: 0;
  padding: 0;
}
</style>
