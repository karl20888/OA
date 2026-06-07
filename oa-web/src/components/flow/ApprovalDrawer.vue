<template>
  <el-drawer
    :model-value="visible"
    :title="drawerTitle"
    direction="rtl"
    size="58%"
    append-to-body
    @update:model-value="emitVisible"
    @open="onOpen"
  >
    <div
      v-loading="loading"
      class="ad-body"
    >
      <template v-if="instance">
        <!-- 概要 -->
        <el-descriptions
          :column="2"
          border
          size="small"
          class="ad-sec"
        >
          <el-descriptions-item label="流程">
            {{ instance.processName || processName(instance.processKey) }}
          </el-descriptions-item>
          <el-descriptions-item label="状态">
            <el-tag :type="statusType(instance.status)">
              {{ statusLabel(instance.status) }}
            </el-tag>
          </el-descriptions-item>
          <el-descriptions-item
            label="发起时间"
            :span="2"
          >
            {{ fmtTime(instance.startTime) }}
          </el-descriptions-item>
        </el-descriptions>

        <!-- 表单（只读） -->
        <div class="ad-sec">
          <div class="ad-title">
            📝 表单数据
          </div>
          <el-descriptions
            v-if="displayVars && Object.keys(displayVars).length"
            :column="2"
            border
            size="small"
          >
            <el-descriptions-item
              v-for="(v, k) in displayVars"
              :key="k"
              :label="fieldLabel(String(k))"
            >
              <span>{{ fmtValue(v) }}</span>
            </el-descriptions-item>
          </el-descriptions>
          <el-empty
            v-else
            description="无表单数据"
            :image-size="60"
          />
        </div>

        <!-- 流程图（高亮当前节点） -->
        <div
          v-if="bpmnXml"
          class="ad-sec"
        >
          <div class="ad-title">
            🗺️ 流程图（当前节点高亮）
          </div>
          <BpmnViewer
            :xml="bpmnXml"
            :active-node-keys="instance.currentNodeKeys || []"
            :finished-node-keys="finishedNodeKeys"
          />
        </div>

        <!-- 流转历史 -->
        <div class="ad-sec">
          <div class="ad-title">
            🕘 流转历史
          </div>
          <el-timeline>
            <el-timeline-item
              v-for="h in history"
              :key="h.activityId + (h.startTime || '')"
              :timestamp="fmtTime(h.startTime)"
              :type="timelineType(h.activityType)"
              :hollow="!h.endTime"
              placement="top"
            >
              <div class="hist-title">
                {{ h.activityName || h.activityId }}
              </div>
              <div class="hist-meta">
                <span v-if="h.assignee">受理 {{ nameOf(h.assignee) }}</span>
                <span v-if="h.endTime">·完成 {{ fmtTime(h.endTime) }}</span>
                <span
                  v-else
                  class="muted"
                >·进行中</span>
              </div>
            </el-timeline-item>
          </el-timeline>
          <el-empty
            v-if="!history.length"
            description="暂无历史"
            :image-size="60"
          />
        </div>

        <!-- 审批意见 -->
        <div class="ad-sec">
          <div class="ad-title">
            💬 审批意见
          </div>
          <div
            v-for="(c, i) in comments"
            :key="i"
            class="cmt"
          >
            <div class="cmt-head">
              <strong>{{ nameOf(c.userId) }}</strong>
              <el-tag
                size="small"
                effect="plain"
              >
                {{ c.type }}
              </el-tag>
              <span class="cmt-time">{{ fmtTime(c.time) }}</span>
            </div>
            <div class="cmt-msg">
              {{ c.message }}
            </div>
          </div>
          <el-empty
            v-if="!comments.length"
            description="暂无审批意见"
            :image-size="60"
          />
        </div>
      </template>
      <el-empty
        v-else-if="!loading"
        description="实例不存在"
      />
    </div>

    <!-- 底部固定操作栏（仅 act 模式 + 有可操作任务） -->
    <template
      v-if="mode === 'act' && actTask"
      #footer
    >
      <div class="ad-footer">
        <el-button
          v-if="auth.hasPerm('flow.task.approve')"
          type="primary"
          @click="actions.approve(actTask)"
        >
          同意
        </el-button>
        <el-button
          v-if="auth.hasPerm('flow.task.reject')"
          type="danger"
          plain
          @click="actions.reject(actTask)"
        >
          拒绝
        </el-button>
        <el-button
          v-if="auth.hasPerm('flow.task.transfer')"
          plain
          @click="actions.transfer(actTask)"
        >
          转办
        </el-button>
        <el-button
          v-if="auth.hasPerm('flow.task.approve')"
          plain
          @click="actions.countersign(actTask)"
        >
          加签
        </el-button>
        <el-button
          v-if="auth.hasPerm('flow.task.reject')"
          plain
          @click="actions.returnTo(actTask, history)"
        >
          退回
        </el-button>
      </div>
    </template>

    <!-- 选人弹窗（转办/加签复用） -->
    <UserPicker
      :visible="actions.picker.visible"
      :multiple="actions.picker.multiple"
      :title="actions.picker.title"
      :model-value="actions.picker.multiple ? [] : ''"
      @update:visible="(v: boolean) => { if (!v) actions.onPickerCancel(); actions.picker.visible = v }"
      @confirm="actions.onPickerConfirm"
    />

    <!-- 退回节点选择弹窗 -->
    <el-dialog
      v-model="actions.nodePick.visible"
      :title="actions.nodePick.title"
      width="420px"
      append-to-body
      @close="actions.onNodePickCancel"
    >
      <el-select
        v-model="returnTarget"
        placeholder="选择退回到的历史节点"
        style="width: 100%"
      >
        <el-option
          v-for="o in actions.nodePick.options"
          :key="o.activityId"
          :label="o.label"
          :value="o.activityId"
        />
      </el-select>
      <template #footer>
        <el-button @click="actions.nodePick.visible = false; actions.onNodePickCancel()">
          取消
        </el-button>
        <el-button
          type="primary"
          :disabled="!returnTarget"
          @click="actions.onNodePickConfirm(returnTarget)"
        >
          确定
        </el-button>
      </template>
    </el-dialog>
  </el-drawer>
</template>

<script setup lang="ts">
import { ref, computed, toRef } from 'vue'
import BpmnViewer from '@/components/BpmnViewer.vue'
import UserPicker from '@/components/flow/UserPicker.vue'
import { useAuthStore } from '@/stores/auth'
import { useInstanceDetail } from '@/composables/useInstanceDetail'
import { useTaskActions } from '@/composables/useTaskActions'
import { useUserNames } from '@/composables/useUserNames'
import { processName, fieldLabel } from '@/composables/useFlowLabels'
import type { FlowTask } from '@/api/flow'

const props = withDefaults(defineProps<{
  visible: boolean
  instanceId?: string
  taskId?: string
  mode: 'act' | 'view'
}>(), {})

const emit = defineEmits<{
  (e: 'update:visible', v: boolean): void
  (e: 'done'): void
}>()

const auth = useAuthStore()
const { nameOf, preload } = useUserNames()

const idRef = toRef(props, 'instanceId')
const { instance, history, comments, definition, loading, reload } =
  useInstanceDetail(computed(() => idRef.value || ''))

const returnTarget = ref('')

const actions = useTaskActions(async () => {
  await reload()
  emit('done')
  emit('update:visible', false)
})

function emitVisible(v: boolean) {
  emit('update:visible', v)
}

async function onOpen() {
  returnTarget.value = ''
  await reload()
  // 预加载历史受理人 + 意见作者姓名
  const ids: (string | undefined)[] = [
    ...history.value.map(h => h.assignee),
    ...comments.value.map(c => c.userId),
  ]
  preload(ids.filter(Boolean) as string[])
}

// act 模式下当前可操作的 task：优先按 taskId 精确匹配，否则取第一条 running
const actTask = computed<FlowTask | null>(() => {
  if (props.mode !== 'act') return null
  const tasks = instance.value?.currentTasks || []
  if (!tasks.length) return null
  if (props.taskId) {
    const hit = tasks.find(t => t.id === props.taskId)
    if (hit) return hit
  }
  return tasks[0] || null
})

const bpmnXml = computed(() => definition.value?.bpmnXml || '')

const finishedNodeKeys = computed(() => {
  const cur = new Set(instance.value?.currentNodeKeys || [])
  return history.value
    .filter(h => h.endTime && !cur.has(h.activityId))
    .map(h => h.activityId)
})

const drawerTitle = computed(() => {
  const base = instance.value ? (instance.value.processName || processName(instance.value.processKey)) : '流程详情'
  return props.mode === 'act' ? `审批 · ${base}` : `查看 · ${base}`
})

const displayVars = computed(() => {
  const v = instance.value?.variables || {}
  const skip = new Set(['lastOutcome', 'lastApprover', 'applicantId', 'applicantUsername', 'rawVars'])
  const out: Record<string, any> = {}
  for (const [k, val] of Object.entries(v)) if (!skip.has(k)) out[k] = val
  return out
})

// ── helpers（与 Detail.vue 对齐）──
function statusType(s: string): any {
  return s === 'completed' ? 'success' : s === 'terminated' ? 'danger' : 'primary'
}
function statusLabel(s: string): string {
  return ({ running: '进行中', completed: '已完成', terminated: '已终止' } as any)[s] || s
}
function timelineType(t: string): any {
  if (t === 'startEvent') return 'primary'
  if (t === 'endEvent') return 'success'
  if (t === 'userTask') return 'warning'
  return 'info'
}
function fmtTime(t?: string): string {
  if (!t) return '—'
  const d = new Date(t)
  if (isNaN(d.getTime())) return t
  const pad = (n: number) => n.toString().padStart(2, '0')
  return `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())} ${pad(d.getHours())}:${pad(d.getMinutes())}`
}
function fmtValue(v: any): string {
  if (v == null) return '—'
  if (typeof v === 'object') return JSON.stringify(v)
  return String(v)
}
</script>

<style scoped lang="scss">
@use '@/styles/variables.scss' as *;

.ad-body { display: flex; flex-direction: column; gap: $sp-5; padding-bottom: $sp-4; }
.ad-sec { }
.ad-title { font-weight: 600; font-size: $fs-md; margin-bottom: $sp-3; }
.mono { font-family: ui-monospace, monospace; font-size: 13px; }
.muted { color: $text-tertiary; }

.hist-title { font-weight: 500; }
.hist-meta { font-size: $fs-xs; color: $text-tertiary; margin-top: 2px; }

.cmt { padding: $sp-3 0; border-bottom: 1px solid $border-light; &:last-child { border-bottom: none; } }
.cmt-head { display: flex; align-items: center; gap: $sp-2; }
.cmt-time { color: $text-tertiary; font-size: $fs-xs; margin-left: auto; }
.cmt-msg { margin-top: 4px; color: $text-primary; font-size: $fs-sm; white-space: pre-wrap; }

.ad-footer { display: flex; gap: $sp-2; justify-content: flex-end; }
</style>
