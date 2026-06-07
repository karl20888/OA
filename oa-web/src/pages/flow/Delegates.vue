<template>
  <div class="dele-page">
    <header class="page-header">
      <h2 class="page-title">
        委托管理
      </h2>
      <p class="page-subtitle">
        出差 / 休假期间把待办委托给同事代审；候选人解析时自动替换
      </p>
    </header>

    <div class="oa-card toolbar">
      <el-radio-group
        v-model="scope"
        @change="load"
      >
        <el-radio-button value="mine">
          我委托出去的
        </el-radio-button>
        <el-radio-button value="to-me">
          委托给我的
        </el-radio-button>
      </el-radio-group>
      <div class="grow" />
      <el-button
        type="primary"
        :icon="Plus"
        @click="openCreate"
      >
        新增委托
      </el-button>
    </div>

    <div
      v-loading="loading"
      class="oa-card list"
    >
      <el-table
        :data="rows"
        stripe
        empty-text="暂无委托规则"
      >
        <el-table-column
          type="index"
          width="55"
          label="#"
        />
        <el-table-column
          label="委托人 → 受托人"
          min-width="180"
        >
          <template #default="{ row }">
            <span>{{ nameOf(row.fromUserId) }}</span>
            <el-icon style="margin:0 6px;vertical-align:middle">
              <ArrowRight />
            </el-icon>
            <span>{{ nameOf(row.toUserId) }}</span>
          </template>
        </el-table-column>
        <el-table-column
          label="流程范围"
          width="160"
        >
          <template #default="{ row }">
            <el-tag
              v-if="row.processKey"
              size="small"
              type="primary"
              effect="plain"
            >
              {{ processName(row.processKey) }}
            </el-tag>
            <span
              v-else
              class="muted"
            >所有流程</span>
          </template>
        </el-table-column>
        <el-table-column
          label="生效时间"
          width="190"
        >
          <template #default="{ row }">
            {{ fmtTime(row.startAt) }}
          </template>
        </el-table-column>
        <el-table-column
          label="失效时间"
          width="190"
        >
          <template #default="{ row }">
            {{ fmtTime(row.endAt) }}
          </template>
        </el-table-column>
        <el-table-column
          label="状态"
          width="90"
        >
          <template #default="{ row }">
            <el-tag
              :type="effective(row) ? 'success' : 'info'"
              size="small"
            >
              {{ row.status === 1 ? (effective(row) ? '生效中' : '未到期') : '已禁用' }}
            </el-tag>
          </template>
        </el-table-column>
        <el-table-column
          label="原因"
          prop="reason"
          min-width="160"
        />
        <el-table-column
          label="操作"
          width="180"
          align="center"
          fixed="right"
        >
          <template #default="{ row }">
            <template v-if="scope === 'mine'">
              <el-button
                v-if="row.status === 1"
                size="small"
                plain
                @click="onToggle(row, 0)"
              >
                停用
              </el-button>
              <el-button
                v-else
                size="small"
                plain
                @click="onToggle(row, 1)"
              >
                启用
              </el-button>
              <el-button
                size="small"
                type="danger"
                plain
                @click="onDelete(row)"
              >
                删除
              </el-button>
            </template>
            <span
              v-else
              class="muted"
            >只读</span>
          </template>
        </el-table-column>
      </el-table>
    </div>

    <!-- 新增 dialog -->
    <el-dialog
      v-model="dialogVisible"
      title="新增委托"
      width="540"
    >
      <el-form
        :model="form"
        label-width="110px"
      >
        <el-form-item label="受托人 *">
          <UserSelect
            v-model="form.toUserId"
            placeholder="搜索并选择代审同事"
            style="width:100%"
          />
        </el-form-item>
        <el-form-item label="委托流程">
          <el-select
            v-model="form.processKey"
            placeholder="留空 = 所有流程"
            clearable
            filterable
            style="width:100%"
          >
            <el-option
              v-for="d in defs"
              :key="d.key"
              :label="d.name"
              :value="d.key"
            />
          </el-select>
        </el-form-item>
        <el-form-item label="生效区间 *">
          <el-date-picker
            v-model="dateRange"
            type="datetimerange"
            range-separator="至"
            start-placeholder="生效"
            end-placeholder="失效"
            value-format="YYYY-MM-DDTHH:mm:ss[Z]"
            style="width:100%"
          />
        </el-form-item>
        <el-form-item label="原因">
          <el-input
            v-model="form.reason"
            type="textarea"
            :rows="3"
            placeholder="例如：5/30 - 6/5 出差，期间由 XXX 代审"
          />
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="dialogVisible = false">
          取消
        </el-button>
        <el-button
          type="primary"
          :loading="submitting"
          @click="submit"
        >
          保存
        </el-button>
      </template>
    </el-dialog>
  </div>
</template>

<script setup lang="ts">
import { reactive, ref, onActivated, onMounted } from 'vue'
import { Plus, ArrowRight } from '@element-plus/icons-vue'
import { ElMessage, ElMessageBox } from 'element-plus'
import { delegateApi, flowApi, type Delegate, type FlowDefinition } from '@/api/flow'
import UserSelect from '@/components/common/UserSelect.vue'
import { useUserNames } from '@/composables/useUserNames'
import { processName } from '@/composables/useFlowLabels'

const { nameOf, preload } = useUserNames()
const loading = ref(false)
const submitting = ref(false)
const rows = ref<Delegate[]>([])
const scope = ref<'mine' | 'to-me'>('mine')

// 委托流程下拉候选（替代手敲 processKey）
const defs = ref<FlowDefinition[]>([])
async function loadDefs() {
  try { defs.value = await flowApi.listDefinitions() } catch { /* 拦截器已提示 */ }
}

const dialogVisible = ref(false)
const dateRange     = ref<[string, string] | null>(null)
const form          = reactive({
  toUserId:   null as number | null,
  processKey: '',
  reason:     '',
})

async function load() {
  loading.value = true
  try {
    rows.value = await delegateApi.list(scope.value)
    preload(rows.value.flatMap(r => [r.fromUserId, r.toUserId]).filter((x): x is number => x != null))
  } finally {
    loading.value = false
  }
}

function openCreate() {
  form.toUserId = null
  form.processKey = ''
  form.reason = ''
  dateRange.value = null
  dialogVisible.value = true
}

async function submit() {
  if (!form.toUserId) { ElMessage.error('请选择受托人'); return }
  if (!dateRange.value || !dateRange.value[0] || !dateRange.value[1]) {
    ElMessage.error('生效区间必填'); return
  }
  submitting.value = true
  try {
    await delegateApi.create({
      toUserId:   Number(form.toUserId),
      processKey: form.processKey || undefined,
      startAt:    dateRange.value[0],
      endAt:      dateRange.value[1],
      reason:     form.reason || undefined,
    })
    ElMessage.success('委托已创建')
    dialogVisible.value = false
    load()
  } finally {
    submitting.value = false
  }
}

async function onToggle(row: Delegate, status: number) {
  await delegateApi.update(row.id, { status })
  ElMessage.success(status === 1 ? '已启用' : '已停用')
  load()
}

async function onDelete(row: Delegate) {
  try {
    await ElMessageBox.confirm(`删除委托 ${nameOf(row.fromUserId)} → ${nameOf(row.toUserId)}？`, '删除', { type: 'warning' })
    await delegateApi.remove(row.id)
    ElMessage.success('已删除')
    load()
  } catch { /* */ }
}

onMounted(loadDefs)

function effective(row: Delegate): boolean {
  if (row.status !== 1) return false
  const now = Date.now()
  return new Date(row.startAt).getTime() <= now && now <= new Date(row.endAt).getTime()
}

function fmtTime(t: string): string {
  if (!t) return '—'
  const d = new Date(t)
  if (isNaN(d.getTime())) return t
  const pad = (n: number) => n.toString().padStart(2, '0')
  return `${d.getFullYear()}-${pad(d.getMonth()+1)}-${pad(d.getDate())} ${pad(d.getHours())}:${pad(d.getMinutes())}`
}

onActivated(load)
</script>

<style scoped lang="scss">
@use '@/styles/variables.scss' as *;
.dele-page { display: flex; flex-direction: column; gap: $sp-5; }
.toolbar { padding: $sp-4 $sp-5; display: flex; align-items: center; gap: $sp-3; }
.toolbar .grow { flex: 1; }
.muted { color: $text-tertiary; }
</style>
