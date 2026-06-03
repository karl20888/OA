<template>
  <div class="todo-page">
    <header class="page-header">
      <h2 class="page-title">
        我的待办
      </h2>
      <p class="page-subtitle">
        所有需要您审批 / 处理的事项（Flowable 真实数据）
      </p>
    </header>

    <!-- 筛选 -->
    <div class="oa-card filter">
      <el-form
        inline
        :model="filter"
        size="default"
      >
        <el-form-item label="关键词">
          <el-input
            v-model="filter.keyword"
            placeholder="任务标题模糊匹配"
            clearable
            style="width:220px"
          />
        </el-form-item>
        <el-form-item label="流程">
          <el-select
            v-model="filter.processKey"
            placeholder="全部流程"
            clearable
            filterable
            style="width: 200px"
            @change="load"
          >
            <el-option
              v-for="d in defs"
              :key="d.key"
              :label="d.name"
              :value="d.key"
            />
          </el-select>
        </el-form-item>
        <el-form-item label="范围">
          <el-radio-group
            v-model="filter.includeFinished"
            @change="load"
          >
            <el-radio-button :value="false">
              待办
            </el-radio-button>
            <el-radio-button :value="true">
              已办
            </el-radio-button>
          </el-radio-group>
        </el-form-item>
        <el-form-item>
          <el-button
            type="primary"
            :icon="Search"
            @click="load"
          >
            查询
          </el-button>
          <el-button
            :icon="Refresh"
            @click="resetFilter"
          >
            重置
          </el-button>
        </el-form-item>
      </el-form>
    </div>

    <!-- 工具栏 + 列表 -->
    <div
      v-loading="loading"
      class="oa-card list"
    >
      <div class="toolbar">
        <div class="tb-left">
          <span class="muted">合计 <strong>{{ total }}</strong> 项</span>
          <span class="muted">已选 <strong>{{ selected.length }}</strong> 项</span>
          <el-button
            size="small"
            type="primary"
            :disabled="!selected.length || filter.includeFinished"
            @click="batchApprove"
          >
            <el-icon><Check /></el-icon>批量同意
          </el-button>
          <el-button
            size="small"
            type="danger"
            plain
            :disabled="!selected.length || filter.includeFinished"
            @click="batchReject"
          >
            <el-icon><Close /></el-icon>批量拒绝
          </el-button>
        </div>
        <div class="tb-right">
          <el-button
            size="small"
            :icon="Refresh"
            plain
            @click="load"
          >
            刷新
          </el-button>
        </div>
      </div>

      <el-table
        :data="rows"
        stripe
        style="width: 100%"
        empty-text="暂无待办任务（可去 流程目录 发起一笔流程）"
        @selection-change="(rs: any[]) => selected = rs"
      >
        <el-table-column
          type="selection"
          width="48"
          :selectable="() => !filter.includeFinished"
        />
        <el-table-column
          type="index"
          width="55"
          label="#"
        />
        <el-table-column
          label="标题"
          min-width="280"
        >
          <template #default="{ row }">
            <div class="cell-title">
              <a
                class="link"
                @click="openDrawer(row)"
              >{{ row.processName || row.processKey }} · {{ row.name }}</a>
              <div class="cell-meta">
                <el-tag
                  size="small"
                  type="primary"
                >
                  {{ row.processKey }}
                </el-tag>
                <span class="muted">实例 {{ shortId(row.processInstanceId) }}</span>
                <span
                  v-if="row.businessKey"
                  class="muted"
                >业务键 {{ row.businessKey }}</span>
              </div>
            </div>
          </template>
        </el-table-column>
        <el-table-column
          label="申请人 / 当前节点"
          width="220"
        >
          <template #default="{ row }">
            <div class="cell-user">
              <el-avatar :size="28">
                {{ avatarChar(row) }}
              </el-avatar>
              <div>
                <div class="cu-name">
                  {{ applicant(row) }}
                </div>
                <div class="cu-dept">
                  节点 {{ row.nodeKey }}
                </div>
              </div>
            </div>
          </template>
        </el-table-column>
        <el-table-column
          prop="assignee"
          label="受理人"
          width="120"
        >
          <template #default="{ row }">
            <span v-if="row.assignee">{{ nameOf(row.assignee) }}</span>
            <span
              v-else
              class="muted"
            >候选未领取</span>
          </template>
        </el-table-column>
        <el-table-column
          prop="createTime"
          label="创建时间"
          width="180"
        >
          <template #default="{ row }">
            {{ fmtTime(row.createTime) }}
          </template>
        </el-table-column>
        <el-table-column
          label="耗时"
          width="100"
        >
          <template #default="{ row }">
            <el-tag
              size="small"
              :type="elapsedHours(row) > 24 ? 'danger' : 'success'"
              effect="plain"
            >
              {{ elapsedHours(row) }} h
            </el-tag>
          </template>
        </el-table-column>
        <el-table-column
          label="操作"
          width="240"
          align="center"
          fixed="right"
        >
          <template #default="{ row }">
            <template v-if="!filter.includeFinished">
              <el-button
                size="small"
                type="primary"
                @click="actions.approve(row)"
              >
                同意
              </el-button>
              <el-button
                size="small"
                type="danger"
                plain
                @click="actions.reject(row)"
              >
                拒绝
              </el-button>
              <el-button
                size="small"
                plain
                @click="actions.transfer(row)"
              >
                转办
              </el-button>
            </template>
            <el-button
              size="small"
              plain
              @click="openDrawer(row)"
            >
              查看
            </el-button>
          </template>
        </el-table-column>
      </el-table>

      <div class="pagination">
        <el-pagination
          v-model:current-page="page.current"
          v-model:page-size="page.size"
          background
          layout="total, sizes, prev, pager, next, jumper"
          :total="total"
          :page-sizes="[10, 20, 50, 100]"
          @current-change="load"
          @size-change="load"
        />
      </div>
    </div>

    <!-- 审批抽屉 -->
    <ApprovalDrawer
      v-model:visible="drawerVisible"
      :instance-id="drawerInstanceId"
      :task-id="drawerTaskId"
      :mode="drawerMode"
      @done="load"
    />

    <!-- 行内转办/加签选人 -->
    <UserPicker
      :visible="actions.picker.visible"
      :multiple="actions.picker.multiple"
      :title="actions.picker.title"
      :model-value="actions.picker.multiple ? [] : ''"
      @update:visible="(v: boolean) => { if (!v) actions.onPickerCancel(); actions.picker.visible = v }"
      @confirm="actions.onPickerConfirm"
    />

    <!-- 行内退回选节点 -->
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
import { reactive, ref, onActivated, onMounted } from 'vue'
import { Search, Refresh, Check, Close } from '@element-plus/icons-vue'
import { ElMessage, ElMessageBox } from 'element-plus'
import { flowApi, type FlowTask, type FlowDefinition } from '@/api/flow'
import ApprovalDrawer from '@/components/flow/ApprovalDrawer.vue'
import UserPicker from '@/components/flow/UserPicker.vue'
import { useTaskActions } from '@/composables/useTaskActions'
import { useUserNames } from '@/composables/useUserNames'

const loading = ref(false)
const rows = ref<FlowTask[]>([])
const total = ref(0)
const selected = ref<FlowTask[]>([])

const defs = ref<FlowDefinition[]>([])
async function loadDefs() {
  try { defs.value = await flowApi.listDefinitions() } catch { /* 拦截器已提示 */ }
}
onMounted(loadDefs)

const { nameOf, preload } = useUserNames()

const page = reactive({ current: 1, size: 20 })

// 抽屉状态
const drawerVisible    = ref(false)
const drawerInstanceId = ref<string>('')
const drawerTaskId     = ref<string>('')
const drawerMode       = ref<'act' | 'view'>('act')
const returnTarget     = ref('')

function openDrawer(row: FlowTask) {
  drawerInstanceId.value = row.processInstanceId
  drawerTaskId.value     = row.id
  drawerMode.value       = filter.includeFinished ? 'view' : 'act'
  drawerVisible.value    = true
}

// 行内单条动作（收敛裸 prompt 到公共 composable）
const actions = useTaskActions(load)

const filter = reactive({
  keyword:    '',
  processKey: '',
  includeFinished: false as boolean,
})

async function load() {
  loading.value = true
  try {
    const resp = await flowApi.todo({
      keyword:         filter.keyword || undefined,
      processKey:      filter.processKey || undefined,
      includeFinished: filter.includeFinished,
      page:            page.current,
      pageSize:        page.size,
    })
    rows.value  = resp.items || []
    total.value = resp.total || 0
    preload(rows.value.map((t) => t.assignee).filter((x): x is string => !!x))
  } catch (e: any) {
    rows.value  = []
    total.value = 0
    // axios 拦截器已 toast 错误
  } finally {
    loading.value = false
  }
}

function resetFilter() {
  filter.keyword = ''
  filter.processKey = ''
  filter.includeFinished = false
  page.current = 1
  load()
}

async function batchApprove() {
  if (!selected.value.length) return
  try {
    await ElMessageBox.confirm(`确定批量同意已选的 ${selected.value.length} 项？`, '批量同意', {
      confirmButtonText: '同意',
      cancelButtonText:  '取消',
      type: 'warning',
    })
    let ok = 0, fail = 0
    for (const r of selected.value) {
      try { await flowApi.approve(r.id, '批量同意'); ok++ } catch { fail++ }
    }
    ElMessage.success(`成功 ${ok} 条，失败 ${fail} 条`)
    await load()
  } catch {/* cancel */}
}

async function batchReject() {
  if (!selected.value.length) return
  try {
    const { value: reason } = await ElMessageBox.prompt(`请填写批量拒绝原因（应用于 ${selected.value.length} 项）`, '批量拒绝', {
      confirmButtonText: '拒绝',
      cancelButtonText:  '取消',
      inputType: 'textarea',
      inputValidator: (v) => !!v && v.trim().length > 0 || '拒绝必须填写原因',
    })
    let ok = 0, fail = 0
    for (const r of selected.value) {
      try { await flowApi.reject(r.id, reason); ok++ } catch { fail++ }
    }
    ElMessage.success(`成功 ${ok} 条，失败 ${fail} 条`)
    await load()
  } catch {/* cancel */}
}

// ─── helpers ───

function applicant(row: FlowTask): string {
  const v = row.variables || {}
  return v.applicantUsername || (v.applicantId != null ? `user-${v.applicantId}` : '—')
}

function avatarChar(row: FlowTask): string {
  const a = applicant(row)
  return a.charAt(0).toUpperCase()
}

function shortId(id: string): string {
  return id ? id.slice(0, 8) : '—'
}

function fmtTime(t: string): string {
  if (!t) return '—'
  const d = new Date(t)
  if (isNaN(d.getTime())) return t
  const pad = (n: number) => n.toString().padStart(2, '0')
  return `${d.getFullYear()}-${pad(d.getMonth()+1)}-${pad(d.getDate())} ${pad(d.getHours())}:${pad(d.getMinutes())}`
}

function elapsedHours(row: FlowTask): number {
  if (!row.createTime) return 0
  const t = new Date(row.createTime).getTime()
  if (isNaN(t)) return 0
  return Math.max(0, Math.round((Date.now() - t) / 3600_000))
}

onActivated(load)
</script>

<style scoped lang="scss">
@use '@/styles/variables.scss' as *;

.todo-page { display: flex; flex-direction: column; gap: $sp-5; }

.filter { padding: $sp-4 $sp-5 0; }

.toolbar {
  display: flex; justify-content: space-between; align-items: center;
  padding: $sp-3 $sp-5;
  border-bottom: 1px solid $border-light;
}
.tb-left, .tb-right { display: flex; align-items: center; gap: $sp-3; }
.muted { color: $text-tertiary; font-size: $fs-sm; }

.cell-title .link { color: $text-primary; font-weight: 500; cursor: pointer; &:hover { color: var(--brand-primary); } }
.cell-meta { display: flex; gap: $sp-2; align-items: center; margin-top: 4px; font-size: $fs-xs; color: $text-tertiary; }

.cell-user {
  display: flex; gap: $sp-2; align-items: center;
  .el-avatar { background: $gradient-primary; color: #fff; font-weight: 600; }
  .cu-name { font-weight: 500; color: $text-primary; font-size: $fs-sm; }
  .cu-dept { font-size: $fs-xs; color: $text-tertiary; }
}

.pagination { padding: $sp-4 $sp-5; display: flex; justify-content: flex-end; }
</style>
