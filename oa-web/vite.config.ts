import { defineConfig } from 'vite'
import vue from '@vitejs/plugin-vue'
import AutoImport from 'unplugin-auto-import/vite'
import Components from 'unplugin-vue-components/vite'
import { ElementPlusResolver } from 'unplugin-vue-components/resolvers'
import path from 'node:path'

export default defineConfig(({ command }) => {
  // 开发态(serve)关闭 ElementPlusResolver 的「逐组件样式注入」，改由 main.ts 一次性全量引入 EP 样式：
  // 懒加载路由下，每个页面首次访问才让 Vite 发现新的 element-plus/es/components/*/style/css，
  // 触发依赖重优化 + 整页 reload，表现为「点进去卡一下→页面闪刷」。dev 全量后此触发源被根除。
  // 生产构建(build)仍走逐组件按需样式，产物体积与 tree-shaking 不受影响。
  const importStyle = command === 'serve' ? false : 'css'
  return {
    plugins: [
      vue(),
      AutoImport({ resolvers: [ElementPlusResolver({ importStyle })] }),
      Components({ resolvers: [ElementPlusResolver({ importStyle })] }),
    ],
    resolve: {
      alias: {
        '@': path.resolve(__dirname, 'src'),
      },
    },
    server: {
      port: 5180,
      proxy: {
        '/api': {
          target: 'http://127.0.0.1:8080',
          changeOrigin: true,
        },
      },
    },
    build: {
      chunkSizeWarningLimit: 700,
      rollupOptions: {
        output: {
          // 仅把「实际被引用到」的大依赖归并成独立缓存 chunk，避免全压进 index 拖慢首屏。
          // 注意：element-plus 走按需自动导入，这里用函数式归并「被打进包的那部分」，
          // 而非整库强制入 chunk（否则会把未用组件也拉进来，架空 tree-shaking）。
          manualChunks(id) {
            if (id.includes('node_modules')) {
              if (id.includes('element-plus') || id.includes('@element-plus/icons-vue')) return 'element-plus'
              if (id.includes('echarts') || id.includes('vue-echarts') || id.includes('zrender')) return 'echarts'
              if (id.includes('bpmn-js') || id.includes('diagram-js')) return 'bpmn'
            }
            return undefined
          },
        },
      },
    },
  }
})
