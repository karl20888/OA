<template>
  <el-drawer
    :model-value="visible"
    title="节点属性"
    size="480px"
    append-to-body
    @update:model-value="emit('update:visible', $event)"
  >
    <el-form
      v-if="draft"
      label-width="100px"
      label-position="right"
    >
      <el-form-item
        label="节点名称"
        required
      >
        <el-input
          v-model="draft.name"
          placeholder="如 总经理审批"
        />
      </el-form-item>

      <el-form-item
        label="审批人类型"
        required
      >
        <el-select
          v-model="draft.approverType"
          style="width: 100%"
          @change="onApproverTypeChange"
        >
          <el-option
            v-for="o in APPROVER_OPTIONS"
            :key="o.value"
            :label="o.label"
            :value="o.value"
          />
        </el-select>
      </el-form-item>

      <!-- role：角色下拉 -->
      <el-form-item
        v-if="draft.approverType === 'role'"
        label="审批角色"
        required
      >
        <el-select
          v-model="draft.approverValue"
          filterable
          style="width: 100%"
          placeholder="选择角色"
        >
          <el-option
            v-for="r in roleOptions"
            :key="r.value"
            :label="r.label"
            :value="r.value"
          />
        </el-select>
      </el-form-item>

      <!-- user：选人 -->
      <el-form-item
        v-else-if="draft.approverType === 'user'"
        label="审批人"
        required
      >
        <el-input
          :model-value="nameOf(draft.approverValue)"
          readonly
          placeholder="未选择"
        >
          <template #append>
            <el-button @click="approverPickerVisible = true">
              选择
            </el-button>
          </template>
        </el-input>
      </el-form-item>

      <el-form-item label="审批方式">
        <el-radio-group v-model="draft.mode">
          <el-radio-button value="single">
            单人
          </el-radio-button>
          <el-radio-button value="and">
            会签
          </el-radio-button>
          <el-radio-button value="or">
            或签
          </el-radio-button>
        </el-radio-group>
      </el-form-item>

      <el-form-item label="跳过条件">
        <el-checkbox
          :model-value="!!draft.condition"
          @change="toggleCondition"
        >
          设置跳过条件（不满足时跳过该节点）
        </el-checkbox>
      </el-form-item>
      <el-form-item
        v-if="draft.condition"
        label=" "
      >
        <div class="cond-row">
          <el-select
            v-model="draft.condition.field"
            placeholder="字段"
            style="width: 140px"
          >
            <el-option
              v-for="f in formFields"
              :key="f.key"
              :label="f.label || f.key"
              :value="f.key"
            />
          </el-select>
          <el-select
            v-model="draft.condition.op"
            placeholder="比较"
            style="width: 96px"
          >
            <el-option
              v-for="o in OP_OPTIONS"
              :key="o.value"
              :label="o.label"
              :value="o.value"
            />
          </el-select>
          <el-input
            v-model="draft.condition.value"
            placeholder="值"
            style="width: 120px"
          />
        </div>
      </el-form-item>

      <el-form-item label="办结抄送">
        <div class="cc-block">
          <div class="cc-add">
            <el-select
              v-model="ccRolePick"
              filterable
              clearable
              placeholder="选角色加入抄送"
              style="width: 180px"
            >
              <el-option
                v-for="r in roleOptions"
                :key="r.value"
                :label="r.label"
                :value="r.value"
              />
            </el-select>
            <el-button
              :disabled="!ccRolePick"
              @click="addCcRole"
            >
              加角色
            </el-button>
            <el-button @click="ccUserPickerVisible = true">
              加人员
            </el-button>
          </div>
          <div
            v-if="draft.cc && draft.cc.length"
            class="cc-tags"
          >
            <el-tag
              v-for="(c, i) in draft.cc"
              :key="c.type + ':' + c.value + ':' + i"
              closable
              :type="c.type === 'role' ? 'warning' : 'info'"
              effect="plain"
              @close="removeCc(i)"
            >
              {{ ccLabel(c) }}
            </el-tag>
          </div>
          <span
            v-else
            class="muted"
          >未设置抄送</span>
        </div>
      </el-form-item>

      <el-form-item label="只读字段">
        <el-select
          v-model="draft.readonlyFields"
          multiple
          clearable
          collapse-tags
          collapse-tags-tooltip
          placeholder="该节点不可编辑的表单字段"
          style="width: 100%"
        >
          <el-option
            v-for="f in formFields"
            :key="f.key"
            :label="f.label || f.key"
            :value="f.key"
          />
        </el-select>
      </el-form-item>
    </el-form>

    <template #footer>
      <el-button @click="emit('update:visible', false)">
        取消
      </el-button>
      <el-button
        type="primary"
        @click="onSave"
      >
        确定
      </el-button>
    </template>

    <!-- 审批人选择（单选） -->
    <UserPicker
      v-model="approverPickerModel"
      :visible="approverPickerVisible"
      title="选择审批人"
      @update:visible="approverPickerVisible = $event"
      @confirm="onApproverPicked"
    />
    <!-- 抄送人选择（多选） -->
    <UserPicker
      v-model="ccUserPickerModel"
      :visible="ccUserPickerVisible"
      :multiple="true"
      title="选择抄送人"
      @update:visible="ccUserPickerVisible = $event"
      @confirm="onCcUsersPicked"
    />
  </el-drawer>
</template>

<script setup lang="ts">
import { ref, watch } from 'vue'
import { ElMessage } from 'element-plus'
import type { WizardNode, WizardCc, WizardCondition } from '@/types/flowWizard'
import type { FormField } from '@/components/DynamicForm.vue'
import { orgApi, type RoleOption } from '@/api/org'
import { useUserNames } from '@/composables/useUserNames'
import UserPicker from '@/components/flow/UserPicker.vue'

const props = defineProps<{
  visible: boolean
  node: WizardNode | null
  formFields: FormField[]
}>()

const emit = defineEmits<{
  (e: 'update:visible', v: boolean): void
  (e: 'save', node: WizardNode): void
}>()

const { nameOf } = useUserNames()

const APPROVER_OPTIONS: { label: string; value: WizardNode['approverType'] }[] = [
  { label: '直接主管', value: 'supervisor' },
  { label: '部门负责人', value: 'deptLeader' },
  { label: '顶级负责人', value: 'topLeader' },
  { label: '角色', value: 'role' },
  { label: '指定人', value: 'user' },
]

const OP_OPTIONS: { label: string; value: WizardCondition['op'] }[] = [
  { label: '大于', value: 'gt' },
  { label: '不小于', value: 'ge' },
  { label: '小于', value: 'lt' },
  { label: '不大于', value: 'le' },
  { label: '等于', value: 'eq' },
  { label: '不等于', value: 'ne' },
]

// 节点草稿（深拷贝，确认前不影响父）。
const draft = ref<WizardNode | null>(null)

// 临时选择器状态（须在 syncDraft 之前声明：immediate watch 会同步调用 syncDraft）。
const approverPickerVisible = ref(false)
const approverPickerModel = ref<string | string[] | null>(null)
const ccRolePick = ref('')
const ccUserPickerVisible = ref(false)
const ccUserPickerModel = ref<string | string[] | null>([])

function syncDraft() {
  const n = props.node
  if (n) {
    draft.value = JSON.parse(JSON.stringify(n)) as WizardNode
    if (!draft.value.cc) draft.value.cc = []
    if (!draft.value.readonlyFields) draft.value.readonlyFields = []
  } else {
    draft.value = null
  }
  // 复位临时选择器状态
  ccRolePick.value = ''
  ccUserPickerModel.value = []
  approverPickerModel.value = null
}

// 监听 node 变化做同步；同时监听打开（visible）——避免连续编辑「同一引用」节点时
// watch(node) 不触发导致残留上次草稿。
watch(() => props.node, syncDraft, { immediate: true })
watch(() => props.visible, (v) => { if (v) syncDraft() })

// 角色下拉
const roleOptions = ref<RoleOption[]>([])
orgApi.roleOptions().then((rs) => { roleOptions.value = rs }).catch(() => { roleOptions.value = [] })
function roleName(code: string): string {
  return roleOptions.value.find(r => r.value === code)?.label || code
}

function onApproverTypeChange() {
  if (draft.value) draft.value.approverValue = undefined
}

function toggleCondition(checked: boolean | string | number) {
  if (!draft.value) return
  if (checked) {
    draft.value.condition = { field: '', op: 'gt', value: '' }
  } else {
    draft.value.condition = undefined
  }
}

// ── 审批人选择（单选）──
function onApproverPicked(v: string | string[]) {
  if (draft.value) draft.value.approverValue = Array.isArray(v) ? v[0] : v
}

// ── 抄送 ──
function addCcRole() {
  if (!draft.value || !ccRolePick.value) return
  if (!draft.value.cc) draft.value.cc = []
  if (!draft.value.cc.some(c => c.type === 'role' && c.value === ccRolePick.value)) {
    draft.value.cc.push({ type: 'role', value: ccRolePick.value })
  }
  ccRolePick.value = ''
}
function onCcUsersPicked(v: string | string[]) {
  if (!draft.value) return
  if (!draft.value.cc) draft.value.cc = []
  const ids = Array.isArray(v) ? v : [v]
  for (const id of ids) {
    if (id && !draft.value.cc.some(c => c.type === 'user' && c.value === id)) {
      draft.value.cc.push({ type: 'user', value: id })
    }
  }
  ccUserPickerModel.value = []
}
function removeCc(i: number) {
  draft.value?.cc?.splice(i, 1)
}
function ccLabel(c: WizardCc): string {
  return c.type === 'role' ? `角色：${roleName(c.value)}` : `${nameOf(c.value)}`
}

function onSave() {
  const d = draft.value
  if (!d) return
  if (!d.name?.trim()) { ElMessage.error('请填写节点名称'); return }
  if ((d.approverType === 'role' || d.approverType === 'user') && !d.approverValue?.trim()) {
    ElMessage.error(d.approverType === 'role' ? '请选择审批角色' : '请指定审批人'); return
  }
  if (d.condition) {
    const c = d.condition
    if (!c.field?.trim() || !c.op || c.value === '' || c.value === undefined || c.value === null) {
      ElMessage.error('跳过条件需填写完整（字段 / 比较 / 值）'); return
    }
  }
  // 清掉空数组，保持模型干净
  const out: WizardNode = JSON.parse(JSON.stringify(d))
  if (out.cc && !out.cc.length) delete out.cc
  if (out.readonlyFields && !out.readonlyFields.length) delete out.readonlyFields
  emit('save', out)
  emit('update:visible', false)
}
</script>

<style scoped lang="scss">
@use '@/styles/variables.scss' as *;

.cond-row { display: flex; gap: $sp-2; flex-wrap: wrap; }
.cc-block { display: flex; flex-direction: column; gap: $sp-2; width: 100%; }
.cc-add { display: flex; gap: $sp-2; flex-wrap: wrap; }
.cc-tags { display: flex; flex-wrap: wrap; gap: $sp-1; }
.muted { color: $text-tertiary; font-size: $fs-sm; }
</style>
