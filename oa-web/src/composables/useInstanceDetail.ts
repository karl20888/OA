import { ref, unref, watch, type Ref } from 'vue'
import {
  flowApi,
  type FlowInstanceDetail,
  type HistoryEntry,
  type FlowComment,
  type FlowDefinitionDetail,
} from '@/api/flow'

export function useInstanceDetail(id: Ref<string> | string) {
  const instance   = ref<FlowInstanceDetail | null>(null)
  const history    = ref<HistoryEntry[]>([])
  const comments   = ref<FlowComment[]>([])
  const definition = ref<FlowDefinitionDetail | null>(null)
  const loading    = ref(false)

  async function reload(): Promise<void> {
    const theId = unref(id)
    if (!theId) {
      instance.value = null; history.value = []; comments.value = []; definition.value = null
      return
    }
    loading.value = true
    try {
      const [inst, hist, cmts] = await Promise.all([
        flowApi.getInstance(theId),
        flowApi.instanceHistory(theId),
        flowApi.instanceComments(theId).catch(() => [] as FlowComment[]),
      ])
      instance.value = inst
      history.value  = hist || []
      comments.value = cmts || []
      // 拿到 processKey 后再并发拉定义（用于 BPMN 图）
      if (inst?.processKey) {
        try {
          definition.value = await flowApi.getDefinition(inst.processKey, { silent: true })
        } catch {
          definition.value = null
        }
      } else {
        definition.value = null
      }
    } finally {
      loading.value = false
    }
  }

  // 当传入 Ref 且 id 变化时自动重载（传入裸 string 则 watch 不触发，由调用方手动 reload）
  if (typeof id !== 'string') {
    watch(id as Ref<string>, reload)
  }

  return { instance, history, comments, definition, loading, reload }
}
