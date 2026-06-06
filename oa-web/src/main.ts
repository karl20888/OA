import { createApp } from 'vue'
import { createPinia } from 'pinia'
// Element Plus 组件/样式经 unplugin（见 vite.config.ts ElementPlusResolver）按需自动导入，
// 此处不再全量 import 'element-plus' + 全量 CSS，以免架空按需、首屏被拉胖 ~1.2MB。

import { installPassiveEventDefaults } from './utils/passive-events'
import { whitelistIcons } from './config/icons'
import App from './App.vue'
import router from './router'

// 命令式服务（ElMessage/ElMessageBox/ElNotification/ElLoading）的样式 unplugin 的
// ElementPlusResolver 不会随调用自动注入（它只为模板组件按需注样式），须在此显式引入，
// 否则这些弹窗/提示会丢失 el-overlay 居中与 el-message-box 边框样式、错位到左上角。
import 'element-plus/theme-chalk/el-overlay.css'
import 'element-plus/theme-chalk/el-message-box.css'
import 'element-plus/theme-chalk/el-message.css'
import 'element-plus/theme-chalk/el-notification.css'
import 'element-plus/theme-chalk/el-loading.css'
// Element Plus 官方暗色 CSS 变量（item3 深色模式）：切到 html.dark 即整组件变暗
import 'element-plus/theme-chalk/dark/css-vars.css'

// 注：grid-layout-plus 1.1.x 用 css-injected-by-js 打包，样式随组件 import 自动注入，无需单独引 CSS。

import './styles/global.scss'

// 须在任何组件挂载 / echarts 初始化之前执行,消除滚轮事件的 non-passive 违规警告。
installPassiveEventDefaults()

async function bootstrap() {
  // 开发态：一次性全量引入 EP 样式（配合 vite.config.ts 在 serve 时关闭 resolver 逐组件样式注入），
  // 彻底消除懒加载页首次访问触发 Vite 依赖重优化 + 整页 reload 的卡顿；await 确保挂载前样式就位、无闪屏。
  // 生产构建时 import.meta.env.DEV 为 false，此分支被死代码消除，不引入全量 CSS，按需体积不受影响。
  if (import.meta.env.DEV) {
    await import('element-plus/dist/index.css')
  }

  const app = createApp(App)

  // 仅注册「以字符串名动态渲染」的图标（菜单/路由 meta.icon、Tab、侧边栏兜底等），
  // 替代此前全量循环注册 371 个图标。页内用 markRaw(具名 import) 的图标不依赖全局注册。
  for (const [key, component] of Object.entries(whitelistIcons)) {
    app.component(key, component)
  }

  app.use(createPinia())
  app.use(router)
  app.mount('#app')
}

void bootstrap()
