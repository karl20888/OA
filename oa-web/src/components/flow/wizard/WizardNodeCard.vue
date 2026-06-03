<template>
  <div
    class="node-card"
    @click="emit('edit')"
  >
    <div class="nc-badge">
      {{ index + 1 }}
    </div>
    <div class="nc-body">
      <div class="nc-head">
        <span class="nc-name">{{ node.name || '未命名节点' }}</span>
        <el-tag
          size="small"
          :type="modeTagType"
          effect="plain"
        >
          {{ modeText }}
        </el-tag>
      </div>
      <div class="nc-line">
        <span class="nc-label">审批人</span>
        <span class="nc-val">{{ approverSummary }}</span>
      </div>
      <div class="nc-tags">
        <el-tag
          v-if="node.condition"
          size="small"
          type="warning"
          effect="plain"
        >
          {{ conditionText }}
        </el-tag>
        <el-tag
          v-if="ccCount"
          size="small"
          type="info"
          effect="plain"
        >
          抄送 {{ ccCount }} 个
        </el-tag>
        <el-tag
          v-if="readonlyCount"
          size="small"
          effect="plain"
        >
          只读 {{ readonlyCount }} 字段
        </el-tag>
      </div>
    </div>
    <div
      class="nc-actions"
      @click.stop
    >
      <el-button
        :icon="EditPen"
        circle
        size="small"
        @click="emit('edit')"
      />
      <el-button
        :icon="Delete"
        circle
        size="small"
        type="danger"
        plain
        @click="onRemove"
      />
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { EditPen, Delete } from '@element-plus/icons-vue'
import { ElMessageBox } from 'element-plus'
import type { WizardNode } from '@/types/flowWizard'
import { useUserNames } from '@/composables/useUserNames'

const props = defineProps<{
  node: WizardNode
  index: number
  /** 表单字段 key→label 映射（用于跳过条件展示字段名）。 */
  fieldLabelMap: Record<string, string>
  /** 角色 code→名称 映射（审批人/抄送为角色时展示名称）。 */
  roleNameMap?: Record<string, string>
}>()

const emit = defineEmits<{
  (e: 'edit'): void
  (e: 'remove'): void
}>()

const { nameOf } = useUserNames()

const APPROVER_TEXT: Record<WizardNode['approverType'], string> = {
  supervisor: '直接主管',
  deptLeader: '部门负责人',
  topLeader: '顶级负责人',
  role: '角色',
  user: '指定人',
}

const MODE_TEXT: Record<WizardNode['mode'], string> = {
  single: '单人',
  and: '会签',
  or: '或签',
}

const OP_TEXT: Record<string, string> = {
  gt: '大于', ge: '不小于', lt: '小于', le: '不大于', eq: '等于', ne: '不等于',
}

function roleName(code: string): string {
  return props.roleNameMap?.[code] || code
}

const approverSummary = computed(() => {
  const t = props.node.approverType
  const base = APPROVER_TEXT[t] || t
  if (t === 'role') return `${base}：${roleName(props.node.approverValue || '')}`
  if (t === 'user') return `${base}：${nameOf(props.node.approverValue)}`
  return base
})

const modeText = computed(() => MODE_TEXT[props.node.mode] || props.node.mode)
const modeTagType = computed(() => {
  switch (props.node.mode) {
    case 'and': return 'warning'
    case 'or': return 'success'
    default: return 'info'
  }
})

const conditionText = computed(() => {
  const c = props.node.condition
  if (!c) return ''
  const fieldLabel = props.fieldLabelMap[c.field] || c.field
  return `仅当 ${fieldLabel} ${OP_TEXT[c.op] || c.op} ${c.value}`
})

const ccCount = computed(() => props.node.cc?.length || 0)
const readonlyCount = computed(() => props.node.readonlyFields?.length || 0)

async function onRemove() {
  try {
    await ElMessageBox.confirm(`确定删除节点「${props.node.name || '未命名'}」?`, '删除节点', { type: 'warning' })
    emit('remove')
  } catch {
    /* 取消 */
  }
}
</script>

<style scoped lang="scss">
@use '@/styles/variables.scss' as *;

.node-card {
  position: relative;
  display: flex;
  align-items: flex-start;
  gap: $sp-3;
  width: 420px;
  max-width: 100%;
  padding: $sp-4 $sp-4 $sp-4 $sp-5;
  background: $bg-card;
  border: 1px solid $border-base;
  border-radius: $radius-lg;
  box-shadow: $shadow-sm;
  cursor: pointer;
  transition: all $dur-base $ease;
  &:hover {
    border-color: $brand-primary;
    box-shadow: $shadow-md;
  }
}
.nc-badge {
  flex: none;
  width: 24px; height: 24px;
  border-radius: $radius-full;
  background: $brand-primary;
  color: $text-inverse;
  font-size: $fs-xs; font-weight: 600;
  display: grid; place-items: center;
  margin-top: 2px;
}
.nc-body { flex: 1; min-width: 0; display: flex; flex-direction: column; gap: $sp-2; }
.nc-head { display: flex; align-items: center; gap: $sp-2; }
.nc-name { font-weight: 600; color: $text-primary; font-size: $fs-base; }
.nc-line { display: flex; gap: $sp-2; font-size: $fs-sm; }
.nc-label { color: $text-tertiary; flex: none; }
.nc-val { color: $text-secondary; word-break: break-all; }
.nc-tags { display: flex; flex-wrap: wrap; gap: $sp-1; }
.nc-actions { flex: none; display: flex; flex-direction: column; gap: $sp-2; }
</style>
