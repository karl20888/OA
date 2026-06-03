import { defineConfig } from 'vite'
import vue from '@vitejs/plugin-vue'
import AutoImport from 'unplugin-auto-import/vite'
import Components from 'unplugin-vue-components/vite'
import { ElementPlusResolver } from 'unplugin-vue-components/resolvers'
import path from 'node:path'

export default defineConfig({
  plugins: [
    vue(),
    AutoImport({ resolvers: [ElementPlusResolver()] }),
    Components({ resolvers: [ElementPlusResolver()] }),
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
})
