<template>
  <div
    v-loading="loading"
    class="detail-page"
  >
    <div class="page-header">
      <div>
        <h2 class="page-title">
          流程详情
        </h2>
        <p
          v-if="inst"
          class="page-subtitle"
        >
          {{ inst.processName || inst.processKey }} · 实例
          <span class="mono">{{ id.slice(0, 12) }}…</span>
        </p>
      </div>
      <el-button
        :icon="ArrowLeft"
        plain
        @click="$router.back()"
      >
        返回
      </el-button>
    </div>

    <template v-if="inst">
      <!-- 概要 -->
      <div class="oa-card overview">
        <div class="kpi">
          <div class="kpi-item">
            <div class="kpi-label">
              状态
            </div>
            <div class="kpi-value">
              <el-tag
                :type="statusType(inst.status)"
                effect="dark"
              >
                {{ statusLabel(inst.status) }}
              </el-tag>
            </div>
          </div>
          <div class="kpi-item">
            <div class="kpi-label">
              业务键
            </div>
            <div class="kpi-value mono">
              {{ inst.businessKey || '—' }}
            </div>
          </div>
          <div class="kpi-item">
            <div class="kpi-label">
              流程版本
            </div>
            <div class="kpi-value">
              v{{ inst.processVersion }}
            </div>
          </div>
          <div class="kpi-item">
            <div class="kpi-label">
              发起时间
            </div>
            <div class="kpi-value">
              {{ fmtTime(inst.startTime) }}
            </div>
          </div>
          <div
            v-if="inst.endTime"
            class="kpi-item"
          >
            <div class="kpi-label">
              完成时间
            </div>
            <div class="kpi-value">
              {{ fmtTime(inst.endTime) }}
            </div>
          </div>
          <div class="kpi-item">
            <div class="kpi-label">
              耗时
            </div>
            <div class="kpi-value">
              {{ fmtDuration(inst.durationInMillis) }}
            </div>
          </div>
        </div>
      </div>

      <!-- BPMN 流程图（高亮当前节点） -->
      <div
        v-if="bpmnXml"
        class="oa-card section"
      >
        <div class="section-title">
          🗺️ 流程图（当前节点高亮）
        </div>
        <BpmnViewer
          :xml="bpmnXml"
          :active-node-keys="inst.currentNodeKeys || []"
          :finished-node-keys="finishedNodeKeys"
        />
      </div>

      <div class="grid">
        <!-- 左：表单 + 当前任务 + 操作 -->
        <div class="col-main">
          <div class="oa-card section">
            <div class="section-title">
              📝 表单数据
            </div>
            <el-descriptions
              :column="2"
              border
            >
              <el-descriptions-item
                v-for="(v, k) in displayVars"
                :key="k"
                :label="k"
              >
                <span class="mono">{{ fmtValue(v) }}</span>
              </el-descriptions-item>
            </el-descriptions>
            <el-empty
              v-if="!displayVars || Object.keys(displayVars).length === 0"
              description="此流程无表单数据"
              :image-size="80"
            />
          </div>

          <div
            v-if="inst.currentTasks?.length"
            class="oa-card section"
          >
            <div class="section-title">
              🟢 当前进行中任务（{{ inst.currentTasks.length }}）
            </div>
            <el-table
              :data="inst.currentTasks"
              stripe
            >
              <el-table-column
                label="节点"
                prop="name"
              />
              <el-table-column
                label="nodeKey"
                prop="nodeKey"
              >
                <template #default="{ row }">
                  <code class="mono">{{ row.nodeKey }}</code>
                </template>
              </el-table-column>
              <el-table-column
                label="受理人"
                prop="assignee"
                width="120"
              >
                <template #default="{ row }">
                  <span v-if="row.assignee">{{ nameOf(row.assignee) }}</span>
                  <span
                    v-else
                    class="muted"
                  >候选</span>
                </template>
              </el-table-column>
              <el-table-column
                label="创建"
                width="170"
              >
                <template #default="{ row }">
                  {{ fmtTime(row.createTime) }}
                </template>
              </el-table-column>
              <el-table-column
                label="操作"
                width="380"
                align="center"
              >
                <template #default="{ row }">
                  <el-button
                    v-if="auth.hasPerm('flow.task.approve')"
                    size="small"
                    type="primary"
                    @click="actions.approve(row)"
                  >
                    同意
                  </el-button>
                  <el-button
                    v-if="auth.hasPerm('flow.task.reject')"
                    size="small"
                    type="danger"
                    plain
                    @click="actions.reject(row)"
                  >
                    拒绝
                  </el-button>
                  <el-button
                    v-if="auth.hasPerm('flow.task.transfer')"
                    size="small"
                    plain
                    @click="actions.transfer(row)"
                  >
                    转办
                  </el-button>
                  <el-button
                    v-if="auth.hasPerm('flow.task.approve')"
                    size="small"
                    plain
                    @click="actions.countersign(row)"
                  >
                    加签
                  </el-button>
                  <el-button
                    v-if="auth.hasPerm('flow.task.reject')"
                    size="small"
                    plain
                    @click="actions.returnTo(row, history)"
                  >
                    退回
                  </el-button>
                </template>
              </el-table-column>
            </el-table>
          </div>

          <div
            v-if="inst.status !== 'running'"
            class="oa-card section"
          >
            <el-result
              :icon="inst.status === 'completed' ? 'success' : 'warning'"
              :title="inst.status === 'completed' ? '流程已完成' : '流程已终止 / 撤回'"
              :sub-title="inst.deleteReason || ''"
            />
          </div>
        </div>

        <!-- 右：历史时间线 -->
        <div class="col-side">
          <div class="oa-card section">
            <div class="section-title">
              🕘 流转历史
            </div>
            <el-timeline>
              <el-timeline-item
                v-for="h in history"
                :key="h.activityId + (h.startTime || '')"
                :timestamp="fmtTime(h.startTime)"
                :type="timelineType(h.activityType)"
                placement="top"
                :hollow="!h.endTime"
              >
                <div class="hist-card">
                  <div class="hist-title">
                    {{ h.activityName || h.activityId }}
                    <el-tag
                      size="small"
                      effect="plain"
                    >
                      {{ shortType(h.activityType) }}
                    </el-tag>
                  </div>
                  <div class="hist-meta">
                    <span v-if="h.assignee">受理 {{ nameOf(h.assignee) }}</span>
                    <span v-if="h.endTime">·完成 {{ fmtTime(h.endTime) }}</span>
                    <span
                      v-else
                      class="muted"
                    >·进行中</span>
                  </div>
                </div>
              </el-timeline-item>
            </el-timeline>
            <el-empty
              v-if="!history.length"
              :image-size="80"
              description="暂无历史"
            />
          </div>

          <div
            v-if="inst.status === 'running' && (auth.hasPerm('flow.instance.withdraw') || auth.hasPerm('flow.task.reject'))"
            class="oa-card section"
          >
            <div class="section-title">
              ⚠️ 危险操作
            </div>
            <el-button
              v-if="auth.hasPerm('flow.instance.withdraw')"
              size="small"
              type="warning"
              plain
              @click="onWithdraw"
            >
              撤回流程
            </el-button>
            <el-button
              v-if="auth.hasPerm('flow.task.reject')"
              size="small"
              type="danger"
              plain
              @click="onTerminate"
            >
              终止流程
            </el-button>
          </div>
        </div>
      </div>
    </template>

    <el-empty
      v-else-if="!loading"
      description="实例不存在"
    />

    <!-- 转办/加签选人 -->
    <UserPicker
      :visible="actions.picker.visible"
      :multiple="actions.picker.multiple"
      :title="actions.picker.title"
      :model-value="actions.picker.multiple ? [] : ''"
      @update:visible="(v: boolean) => { if (!v) actions.onPickerCancel(); actions.picker.visible = v }"
      @confirm="actions.onPickerConfirm"
    />

    <!-- 退回选节点 -->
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
        style="width:100%"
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
  </div>
</template>

<script setup lang="ts">
import { ref, computed, onActivated, watch } from 'vue'
import { useRoute } from 'vue-router'
import { ArrowLeft } from '@element-plus/icons-vue'
import { ElMessage, ElMessageBox } from 'element-plus'
import { flowApi, type FlowInstanceDetail, type HistoryEntry } from '@/api/flow'
import BpmnViewer from '@/components/BpmnViewer.vue'
import UserPicker from '@/components/flow/UserPicker.vue'
import { useAuthStore } from '@/stores/auth'
import { useTaskActions } from '@/composables/useTaskActions'
import { useUserNames } from '@/composables/useUserNames'

const auth   = useAuthStore()
const route  = useRoute()
const id = computed(() => String(route.params.id || ''))

const loading = ref(false)
const inst    = ref<FlowInstanceDetail | null>(null)
const history = ref<HistoryEntry[]>([])
const bpmnXml = ref<string>('')

const { nameOf, preload } = useUserNames()

// 行内审批动作（收敛裸 prompt 到公共 composable：转办/加签弹 UserPicker、退回用节点下拉）
const actions = useTaskActions(load)
const returnTarget = ref('')

async function load() {
  if (!id.value) return
  loading.value = true
  try {
    const [d, h] = await Promise.all([
      flowApi.getInstance(id.value),
      flowApi.instanceHistory(id.value),
    ])
    inst.value    = d
    history.value = h
    // 预取展示用到的受理人姓名（当前任务 + 历史）
    preload([
      ...(d?.currentTasks || []).map((t) => t.assignee),
      ...h.map((x) => x.assignee),
    ])
    // 拉取 BPMN XML 用于流程图渲染
    if (d?.processKey) {
      try {
        const def = await flowApi.getDefinition(d.processKey)
        bpmnXml.value = def?.bpmnXml || ''
      } catch {
        bpmnXml.value = ''
      }
    }
  } finally {
    loading.value = false
  }
}

const finishedNodeKeys = computed(() => {
  const cur = new Set(inst.value?.currentNodeKeys || [])
  return history.value
    .filter(h => h.endTime && !cur.has(h.activityId))
    .map(h => h.activityId)
})

watch(id, load, { immediate: false })
onActivated(load)

// ─── computed ───

const displayVars = computed(() => {
  const v = inst.value?.variables || {}
  // 不显示内部跟踪字段
  const skip = new Set(['lastOutcome', 'lastApprover'])
  const out: Record<string, any> = {}
  for (const [k, val] of Object.entries(v)) {
    if (!skip.has(k)) out[k] = val
  }
  return out
})

// ─── actions ───
// 同意/拒绝/转办/加签/退回 已收敛到 useTaskActions（见上方 actions），
// 转办/加签弹 UserPicker、退回用节点下拉（模板已挂 UserPicker + 退回 dialog）。

async function onWithdraw() {
  try {
    await ElMessageBox.confirm('确认撤回此流程？所有进行中的任务将被取消。', '撤回', { type: 'warning' })
    await flowApi.withdraw(id.value, 'withdrawn by user')
    ElMessage.success('已撤回'); await load()
  } catch { /* */ }
}

async function onTerminate() {
  try {
    await ElMessageBox.confirm('确认终止此流程？该操作不可恢复。', '终止', { type: 'error' })
    await flowApi.terminate(id.value, 'terminated by user')
    ElMessage.success('已终止'); await load()
  } catch { /* */ }
}

// ─── helpers ───

function statusType(s: string): any {
  return s === 'completed' ? 'success' : s === 'terminated' ? 'danger' : 'primary'
}
function statusLabel(s: string): string {
  return ({ running: '进行中', completed: '已完成', terminated: '已终止' } as any)[s] || s
}
function timelineType(t: string): any {
  if (t === 'startEvent') return 'primary'
  if (t === 'endEvent')   return 'success'
  if (t === 'userTask')   return 'warning'
  return 'info'
}
function shortType(t: string): string {
  return ({
    startEvent: '开始',
    endEvent:   '结束',
    userTask:   '用户任务',
    exclusiveGateway: '排他网关',
    serviceTask: '系统任务',
    sequenceFlow: '流转',
  } as any)[t] || t
}
function fmtTime(t?: string): string {
  if (!t) return '—'
  const d = new Date(t)
  if (isNaN(d.getTime())) return t
  const pad = (n: number) => n.toString().padStart(2, '0')
  return `${d.getFullYear()}-${pad(d.getMonth()+1)}-${pad(d.getDate())} ${pad(d.getHours())}:${pad(d.getMinutes())}:${pad(d.getSeconds())}`
}
function fmtDuration(ms?: number): string {
  if (!ms) return '—'
  if (ms < 60_000) return `${Math.round(ms/1000)} 秒`
  if (ms < 3600_000) return `${Math.round(ms/60_000)} 分`
  return `${(ms/3600_000).toFixed(1)} 小时`
}
function fmtValue(v: any): string {
  if (v == null) return '—'
  if (typeof v === 'object') return JSON.stringify(v)
  return String(v)
}
</script>

<style scoped lang="scss">
@use '@/styles/variables.scss' as *;

.detail-page { display: flex; flex-direction: column; gap: $sp-5; }
.page-header { display: flex; justify-content: space-between; align-items: center; }

.mono { font-family: ui-monospace, 'JetBrains Mono', Menlo, Consolas, monospace; font-size: 13px; }
.muted { color: $text-tertiary; }

.overview { padding: $sp-5; }
.kpi { display: grid; grid-template-columns: repeat(auto-fit, minmax(160px, 1fr)); gap: $sp-4; }
.kpi-item .kpi-label { font-size: $fs-xs; color: $text-tertiary; }
.kpi-item .kpi-value { margin-top: 4px; font-size: $fs-md; font-weight: 600; }

.grid { display: grid; grid-template-columns: 2fr 1fr; gap: $sp-4; }
@media (max-width: 1100px) { .grid { grid-template-columns: 1fr; } }

.section { padding: $sp-5; }
.section + .section { margin-top: $sp-4; }
.section-title { font-weight: 600; font-size: $fs-md; margin-bottom: $sp-3; }

.hist-card .hist-title { font-weight: 500; display: flex; gap: $sp-2; align-items: center; }
.hist-card .hist-meta  { font-size: $fs-xs; color: $text-tertiary; margin-top: 4px; }
</style>
