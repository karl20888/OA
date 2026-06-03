import { reactive } from 'vue'
import { ElMessage, ElMessageBox } from 'element-plus'
import { flowApi, type FlowTask, type HistoryEntry } from '@/api/flow'

interface PickerState {
  visible: boolean
  multiple: boolean
  title: string
  resolve: ((v: string | string[] | null) => void) | null
}
interface NodePickState {
  visible: boolean
  title: string
  options: { activityId: string; label: string }[]
  resolve: ((v: string | null) => void) | null
}

export function useTaskActions(onDone: () => void) {
  // 选人状态：调用方需挂 <UserPicker :visible="picker.visible" :multiple="picker.multiple"
  //   :title="picker.title" @update:visible="picker.visible=$event" @confirm="onPickerConfirm" />
  const picker = reactive<PickerState>({ visible: false, multiple: false, title: '', resolve: null })
  // 选节点状态：调用方需挂一个 el-dialog + el-select 绑定 nodePick（或用下方提供的渲染建议）
  const nodePick = reactive<NodePickState>({ visible: false, title: '退回到节点', options: [], resolve: null })

  function openPicker(multiple: boolean, title: string): Promise<string | string[] | null> {
    return new Promise((resolve) => {
      picker.multiple = multiple
      picker.title = title
      picker.resolve = resolve
      picker.visible = true
    })
  }
  function onPickerConfirm(v: string | string[]) {
    picker.resolve?.(v)
    picker.resolve = null
    picker.visible = false
  }
  function onPickerCancel() {
    picker.resolve?.(null)
    picker.resolve = null
  }

  function openNodePick(options: { activityId: string; label: string }[]): Promise<string | null> {
    return new Promise((resolve) => {
      nodePick.options = options
      nodePick.resolve = resolve
      nodePick.visible = true
    })
  }
  function onNodePickConfirm(activityId: string) {
    nodePick.resolve?.(activityId || null)
    nodePick.resolve = null
    nodePick.visible = false
  }
  function onNodePickCancel() {
    nodePick.resolve?.(null)
    nodePick.resolve = null
  }

  async function approve(task: FlowTask) {
    try {
      const { value: comment } = await ElMessageBox.prompt('审批意见（可选）', '同意', {
        confirmButtonText: '同意',
        cancelButtonText: '取消',
        inputType: 'textarea',
        // 不预填“同意”——按契约要求空着，让审批人主动填写
      })
      await flowApi.approve(task.id, comment || '同意')
      ElMessage.success('已同意')
      onDone()
    } catch (e: any) {
      if (e !== 'cancel' && e?.message !== 'cancel') { /* 拦截器已 toast */ }
    }
  }

  async function reject(task: FlowTask) {
    try {
      const { value: comment } = await ElMessageBox.prompt('拒绝原因（必填）', '拒绝', {
        confirmButtonText: '拒绝',
        cancelButtonText: '取消',
        inputType: 'textarea',
        inputValidator: (v) => (!!v && v.trim().length > 0) || '拒绝必须填写原因',
      })
      await flowApi.reject(task.id, comment)
      ElMessage.success('已拒绝')
      onDone()
    } catch (e: any) {
      if (e !== 'cancel' && e?.message !== 'cancel') { /* */ }
    }
  }

  async function transfer(task: FlowTask) {
    const picked = await openPicker(false, '转办给')
    if (!picked) { onPickerCancel(); return }
    const toUserId = Array.isArray(picked) ? picked[0] : picked
    if (!toUserId) return
    await flowApi.transfer(task.id, toUserId)
    ElMessage.success('已转办')
    onDone()
  }

  async function countersign(task: FlowTask) {
    const picked = await openPicker(true, '加签（可多选）')
    if (!picked) { onPickerCancel(); return }
    const userIds = Array.isArray(picked) ? picked : [picked]
    if (!userIds.length) return
    await flowApi.countersign(task.id, userIds, '加签')
    ElMessage.success('已加签')
    onDone()
  }

  async function returnTo(task: FlowTask, history: HistoryEntry[]) {
    // 候选 = 走过的 userTask（去重，排除当前节点）
    const seen = new Set<string>()
    const options = (history || [])
      .filter(h => h.activityType === 'userTask' && h.activityId && h.activityId !== task.nodeKey)
      .filter(h => (seen.has(h.activityId) ? false : (seen.add(h.activityId), true)))
      .map(h => ({ activityId: h.activityId, label: `${h.activityName || h.activityId}（${h.activityId}）` }))
    if (!options.length) {
      ElMessage.warning('无可退回的历史用户节点')
      return
    }
    const target = await openNodePick(options)
    if (!target) { onNodePickCancel(); return }
    await flowApi.returnTo(task.id, target, '退回')
    ElMessage.success('已退回')
    onDone()
  }

  return {
    approve, reject, transfer, countersign, returnTo,
    picker, onPickerConfirm, onPickerCancel,
    nodePick, onNodePickConfirm, onNodePickCancel,
  }
}
