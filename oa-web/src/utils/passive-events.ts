/**
 * 滚轮事件 passive 默认补丁。
 *
 * 解决浏览器控制台里的:
 *   [Violation] Added non-passive event listener to a scroll-blocking
 *   'wheel'/'mousewheel' event. Consider marking event handler as 'passive'...
 *
 * ── 根因 ──
 *  1. echarts / zrender 给图表容器注册 wheel/mousewheel 监听器时不传 options
 *     (即 options === undefined),浏览器按非 passive 处理 → 触发违规警告。
 *     工作台、数据大屏、流程统计页里的 <v-chart> 都会中招。
 *  2. Element Plus 的 el-tabs(tab-nav) 经 Vue 模板 `@wheel` 绑定,Vue 对无修饰符
 *     的事件同样以 options === undefined 注册 → 同类违规。工作台"我的待办"用了 el-tabs。
 *
 * ── 为什么"只在 options === undefined 时"才介入 ──
 *  - 这样能精准命中上面两类"忘了声明 passive"的监听器;
 *  - diagram-js(bpmn-js 流程设计器)的滚轮缩放注册形如
 *      addEventListener('wheel', handleWheel, false)   // 第三参是布尔 capture
 *    且其 handler 依赖 preventDefault。布尔型 options 一律原样放行,
 *    故 BPMN 滚轮缩放完全不受影响;
 *  - Element Plus 表格的 mousewheel 指令本就显式传 { passive: true },也不在改写范围内。
 *
 * ── 安全性 ──
 *  本项目所有 <v-chart> 均为静态展示(无 dataZoom / roam),不依赖在 wheel 中 preventDefault,
 *  因此强制 passive 不会破坏交互,也不会产生 "Unable to preventDefault" 的二次警告。
 *
 * 必须在任何组件挂载 / echarts 初始化之前执行,故在 main.ts 最顶部调用本函数。
 */

/** 默认补 passive 的滚轮类事件(仅这几类会触发"scroll-blocking"违规)。 */
const PASSIVE_BY_DEFAULT = new Set(['wheel', 'mousewheel'])

/** 幂等标记挂在 globalThis 上,跨 Vite HMR 也不会重复包裹原方法。 */
const PATCH_FLAG = '__oaPassiveDefaultsPatched__'

export function installPassiveEventDefaults(): void {
  const flags = globalThis as unknown as Record<string, boolean>
  if (flags[PATCH_FLAG]) return

  const original = EventTarget.prototype.addEventListener

  EventTarget.prototype.addEventListener = function patchedAddEventListener(
    this: EventTarget,
    type: string,
    listener: EventListenerOrEventListenerObject | null,
    options?: boolean | AddEventListenerOptions,
  ): void {
    // 仅当调用方完全未传 options(undefined)且是滚轮类事件时,默认补上 passive: true。
    // 布尔(capture)与对象型 options 均原样透传,避免误伤 diagram-js 等依赖 preventDefault 的库。
    const finalOptions =
      options === undefined && PASSIVE_BY_DEFAULT.has(type)
        ? { passive: true, capture: false }
        : options
    original.call(this, type, listener, finalOptions)
  }

  flags[PATCH_FLAG] = true
}
