// Vue 单文件组件
declare module '*.vue' {
  import type { DefineComponent } from 'vue'
  const component: DefineComponent<{}, {}, any>
  export default component
}

// element-plus 中文语言包未自带 d.ts
declare module 'element-plus/dist/locale/zh-cn.mjs' {
  const locale: any
  export default locale
}
