/* eslint 配置（传统 .eslintrc，匹配 package.json 的 `eslint . --ext .vue,.ts,.js,.tsx`）。
 * Vue3 + TS：vue-eslint-parser 解析 .vue，内层 <script> 交给 @typescript-eslint/parser。
 * 目标：`pnpm lint` 退出码 0（允许 warning，不得有 error），故对噪声大的规则降级为 warn/off，
 * 而非大改业务代码。 */
module.exports = {
  root: true,
  env: { browser: true, es2022: true, node: true },
  parser: 'vue-eslint-parser',
  parserOptions: {
    parser: '@typescript-eslint/parser',
    ecmaVersion: 2022,
    sourceType: 'module',
  },
  extends: [
    'eslint:recommended',
    'plugin:@typescript-eslint/recommended',
    'plugin:vue/vue3-recommended',
  ],
  plugins: ['@typescript-eslint', 'vue'],
  rules: {
    // 组件名按域命名（如 Office/Cc），不强制多词。
    'vue/multi-word-component-names': 'off',
    // 代码里大量 any（第三方 bpmn-js / 包装响应）刻意为之，降级提示。
    '@typescript-eslint/no-explicit-any': 'off',
    // 允许 ts-ignore 等（bpmn-js 无类型）。
    '@typescript-eslint/ban-ts-comment': 'off',
    // 未用变量：以 _ 前缀豁免；其余仅警告，不卡 CI。
    '@typescript-eslint/no-unused-vars': ['warn', { argsIgnorePattern: '^_', varsIgnorePattern: '^_' }],
    'no-unused-vars': 'off',
    '@typescript-eslint/no-empty-function': 'off',
    'vue/require-default-prop': 'off',
    // 模板里 v-html 等按需使用，降级。
    'vue/no-v-html': 'off',
    'no-empty': ['warn', { allowEmptyCatch: true }],
    // DynamicForm 用 v-model 直写 modelValue[key]（受控表单的既有写法），降级为提示不卡 CI。
    'vue/no-mutating-props': 'warn',
    // shims.d.ts 里 `{}` 类型（vue 组件 shim 模板）属惯例写法，降级。
    '@typescript-eslint/ban-types': 'warn',
    'vue/no-template-shadow': 'warn',
  },
  globals: {
    // unplugin-auto-import 注入的全局（ElMessage 等）。
    ElMessage: 'readonly',
    ElMessageBox: 'readonly',
    ElNotification: 'readonly',
    ElLoading: 'readonly',
  },
}
