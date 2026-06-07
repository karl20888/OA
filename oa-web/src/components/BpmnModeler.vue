<template>
  <div class="modeler-wrapper">
    <div class="toolbar">
      <el-button-group>
        <el-button
          :icon="Document"
          @click="loadTemplate"
        >
          空白模板
        </el-button>
      </el-button-group>
      <el-button-group style="margin-left:8px">
        <el-button
          :icon="Back"
          @click="undo"
        >
          撤销
        </el-button>
        <el-button
          :icon="Right"
          @click="redo"
        >
          重做
        </el-button>
      </el-button-group>
      <el-button-group style="margin-left:8px">
        <el-button
          :icon="ZoomIn"
          @click="zoomIn"
        >
          放大
        </el-button>
        <el-button
          :icon="ZoomOut"
          @click="zoomOut"
        >
          缩小
        </el-button>
        <el-button
          :icon="FullScreen"
          @click="zoomFit"
        >
          适配
        </el-button>
      </el-button-group>
      <el-dropdown
        style="margin-left:8px"
        trigger="click"
        @command="onMoreCmd"
      >
        <el-button :icon="MoreFilled">
          更多<el-icon class="el-icon--right">
            <ArrowDown />
          </el-icon>
        </el-button>
        <template #dropdown>
          <el-dropdown-menu>
            <el-dropdown-item command="import">
              <el-icon><Upload /></el-icon> 导入 BPMN 文件
            </el-dropdown-item>
            <el-dropdown-item command="export">
              <el-icon><Download /></el-icon> 导出 BPMN 文件
            </el-dropdown-item>
          </el-dropdown-menu>
        </template>
      </el-dropdown>
      <input
        ref="fileInput"
        type="file"
        accept=".xml,.bpmn,.bpmn20.xml"
        style="display:none"
        @change="onUpload"
      >
    </div>

    <div class="body">
      <div
        ref="canvasRef"
        class="canvas"
      />
      <aside
        v-if="selected"
        class="props"
      >
        <div class="props-title">
          节点属性
        </div>
        <el-form
          size="small"
          label-position="top"
        >
          <el-form-item label="类型">
            <el-input
              :model-value="bpmnTypeLabel(selected.type)"
              disabled
            />
          </el-form-item>
          <el-form-item label="节点标识">
            <el-input
              v-model="selectedId"
              @change="onIdChange"
            />
          </el-form-item>
          <el-form-item label="名称">
            <el-input
              v-model="selectedName"
              @input="onNameChange"
            />
          </el-form-item>
          <template v-if="isUserTask">
            <el-form-item label="审批人">
              <el-select
                v-model="approverType"
                style="width:100%"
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
            <el-form-item
              v-if="approverType === 'role'"
              label="选择角色"
            >
              <el-select
                v-model="approverRole"
                filterable
                style="width:100%"
                placeholder="选择审批角色"
                @change="applyApprover"
              >
                <el-option
                  v-for="r in roleOptions"
                  :key="r.value"
                  :label="r.label"
                  :value="r.value"
                />
              </el-select>
            </el-form-item>
            <el-form-item
              v-else-if="approverType === 'user'"
              label="选择人员"
            >
              <el-input
                :model-value="approverUserId ? nameOf(approverUserId) : ''"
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
            <el-form-item
              v-else-if="approverType === 'custom'"
              label="审批人表达式"
            >
              <el-input
                v-model="approverCustomExpr"
                placeholder="如 ${candidate.supervisor(applicantId)}"
                @input="applyApprover"
              />
              <div class="help">
                高级用法：直接填 Flowable 候选人表达式（仅当上方下拉无法满足时使用）
              </div>
            </el-form-item>
            <el-form-item>
              <el-button
                size="small"
                :loading="previewing"
                @click="previewAssignee"
              >
                预览实际审批人
              </el-button>
            </el-form-item>
            <el-form-item label="关联表单">
              <el-input
                v-model="selectedFormKey"
                placeholder="如 leave_v1"
                @input="onFormKeyChange"
              />
              <div class="help">
                此节点使用的表单标识；不填则继承流程默认表单
              </div>
            </el-form-item>

            <el-divider style="margin: 12px 0">
              本节点只读字段
            </el-divider>
            <el-form-item label="只读字段（审批人不可修改）">
              <el-select
                v-if="formFields && formFields.length"
                v-model="readonlyFieldsList"
                multiple
                clearable
                collapse-tags
                collapse-tags-tooltip
                placeholder="选择此节点不允许修改的表单字段"
                style="width:100%"
                @change="onFieldPermChange"
              >
                <el-option
                  v-for="f in formFields"
                  :key="f.key"
                  :label="f.label || f.key"
                  :value="f.key"
                />
              </el-select>
              <el-input
                v-else
                v-model="readonlyFieldsCsv"
                placeholder="字段名，用逗号分隔（如 days,reason）"
                @change="onFieldPermChange"
              />
              <div class="help">
                勾选的字段在本节点审批时只读、不可改动；留空表示均可修改。
              </div>
            </el-form-item>
          </template>
          <template v-if="isSequenceFlow">
            <el-divider style="margin:12px 0">
              流转条件
            </el-divider>
            <template v-if="!condParseFailed">
              <el-form-item label="字段">
                <el-select
                  v-if="formFields && formFields.length"
                  v-model="condField"
                  filterable
                  clearable
                  placeholder="选择表单字段"
                  style="width:100%"
                  @change="applyCondition"
                >
                  <el-option
                    v-for="f in formFields"
                    :key="f.key"
                    :label="f.label || f.key"
                    :value="f.key"
                  />
                </el-select>
                <el-input
                  v-else
                  v-model="condField"
                  placeholder="字段名（未绑定表单，手填，如 days）"
                  @input="applyCondition"
                />
              </el-form-item>
              <el-form-item label="比较">
                <el-select
                  v-model="condOp"
                  style="width:100%"
                  @change="applyCondition"
                >
                  <el-option
                    v-for="o in OP_OPTIONS"
                    :key="o.value"
                    :label="o.label"
                    :value="o.value"
                  />
                </el-select>
              </el-form-item>
              <el-form-item label="值">
                <el-input
                  v-model="condValue"
                  placeholder="如 3 或 已通过"
                  @input="applyCondition"
                />
                <div class="help">
                  纯数字按数值比较；其它按文本比较（自动加引号）。留空字段=无条件（默认流转）
                </div>
              </el-form-item>
            </template>
            <el-form-item
              v-else
              label="条件表达式"
            >
              <el-input
                v-model="condRawExpr"
                type="textarea"
                :rows="2"
                @input="applyRawCondition"
              />
              <div class="help">
                现有条件无法用表单解析，已退化为原始表达式编辑（不会丢失原配置）
              </div>
              <el-button
                size="small"
                style="margin-top:6px"
                @click="condParseFailed = false"
              >
                改用简单条件
              </el-button>
            </el-form-item>
          </template>
          <template v-if="isGateway">
            <el-divider style="margin:12px 0">
              分支网关
            </el-divider>
            <div class="help">
              在画布上选中本网关「向外的箭头」即可为每条分支设置流转条件。
            </div>
          </template>
        </el-form>
      </aside>
      <aside
        v-else
        class="props empty"
      >
        <div class="muted">
          单击画布中节点查看 / 编辑属性
        </div>
      </aside>
    </div>
    <UserPicker
      v-model="approverPickerModel"
      :visible="approverPickerVisible"
      title="选择审批人"
      @update:visible="approverPickerVisible = $event"
      @confirm="onApproverPicked"
    />
  </div>
</template>

<script setup lang="ts">
import { onMounted, onBeforeUnmount, ref, computed, watch } from 'vue'
// @ts-ignore
import BpmnJS from 'bpmn-js/lib/Modeler'
import 'bpmn-js/dist/assets/diagram-js.css'
import 'bpmn-js/dist/assets/bpmn-font/css/bpmn.css'
import { ElMessage, ElMessageBox } from 'element-plus'
import http from '@/api/client'
import {
  Document, Upload, Download, Back, Right,
  ZoomIn, ZoomOut, FullScreen, MoreFilled, ArrowDown,
} from '@element-plus/icons-vue'
import type { FormField } from '@/components/DynamicForm.vue'
import { orgApi, type RoleOption } from '@/api/org'
import { useUserNames } from '@/composables/useUserNames'
import { spelStr, OP_LABELS, OP_RAW, RAW_TO_OP } from '@/composables/useBpmnGenerator'
import type { WizardCondition } from '@/types/flowWizard'
import UserPicker from '@/components/flow/UserPicker.vue'

const props = defineProps<{
  initialXml?: string
  /** 绑定表单的字段列表（驱动条件字段下拉 / 只读字段下拉）；空数组=手填。 */
  formFields?: FormField[]
}>()

defineExpose({ getXml, setXml })

const canvasRef = ref<HTMLDivElement | null>(null)
const fileInput = ref<HTMLInputElement | null>(null)
let modeler: any = null

const selected = ref<any>(null)
const selectedId            = ref('')
const selectedName          = ref('')
const selectedFormKey       = ref('')
const readonlyFieldsCsv     = ref('')
const readonlyFieldsList    = ref<string[]>([])
const previewing            = ref(false)

const { nameOf } = useUserNames()
const roleOptions = ref<RoleOption[]>([])
orgApi.roleOptions().then(rs => { roleOptions.value = rs }).catch(() => { roleOptions.value = [] })

// 审批人选择器状态（反解 flowable:assignee/candidateUsers → 选择器）
type ApproverType = 'supervisor' | 'deptLeader' | 'topLeader' | 'role' | 'user' | 'custom'
const approverType = ref<ApproverType>('supervisor')
const approverRole = ref('')          // role code
const approverUserId = ref('')        // user id
const approverPickerVisible = ref(false)
const approverPickerModel = ref<string | string[] | null>(null)
const approverCustomExpr = ref('')    // 反解失败时的高级表达式兜底（不丢数据）

const APPROVER_OPTIONS: { label: string; value: ApproverType }[] = [
  { label: '直接主管', value: 'supervisor' },
  { label: '部门负责人', value: 'deptLeader' },
  { label: '顶级负责人', value: 'topLeader' },
  { label: '指定角色', value: 'role' },
  { label: '指定人员', value: 'user' },
  { label: '高级表达式', value: 'custom' },
]

// 流转条件编辑器状态（反解 sequenceFlow conditionExpression → 字段/比较/值）
const condField = ref('')
const condOp = ref<WizardCondition['op']>('gt')
const condValue = ref('')
const condRawExpr = ref('')     // 反解失败兜底：原始 ${...} 文本
const condParseFailed = ref(false)
const OP_OPTIONS: { label: string; value: WizardCondition['op'] }[] =
  (Object.keys(OP_LABELS) as WizardCondition['op'][]).map(k => ({ label: OP_LABELS[k], value: k }))

const isUserTask = computed(() => selected.value?.type === 'bpmn:UserTask')

const BPMN_TYPE_LABELS: Record<string, string> = {
  'bpmn:StartEvent': '开始',
  'bpmn:EndEvent': '结束',
  'bpmn:UserTask': '审批节点',
  'bpmn:ServiceTask': '系统任务',
  'bpmn:ScriptTask': '脚本任务',
  'bpmn:ExclusiveGateway': '分支网关',
  'bpmn:ParallelGateway': '并行网关',
  'bpmn:InclusiveGateway': '包容网关',
  'bpmn:SequenceFlow': '流转线',
  'bpmn:Process': '流程',
  'bpmn:SubProcess': '子流程',
  'bpmn:IntermediateCatchEvent': '中间事件',
  'bpmn:BoundaryEvent': '边界事件',
}
function bpmnTypeLabel(t: string | undefined): string {
  return (t && BPMN_TYPE_LABELS[t]) || t || '—'
}
const isGateway = computed(() => selected.value?.type === 'bpmn:ExclusiveGateway')
const isSequenceFlow = computed(() => selected.value?.type === 'bpmn:SequenceFlow')

const BLANK_TEMPLATE = `<?xml version="1.0" encoding="UTF-8"?>
<definitions xmlns="http://www.omg.org/spec/BPMN/20100524/MODEL"
             xmlns:bpmndi="http://www.omg.org/spec/BPMN/20100524/DI"
             xmlns:dc="http://www.omg.org/spec/DD/20100524/DC"
             xmlns:di="http://www.omg.org/spec/DD/20100524/DI"
             xmlns:flowable="http://flowable.org/bpmn"
             targetNamespace="http://tianxing-oa.com/processes">
  <process id="new-process" name="新流程" isExecutable="true">
    <startEvent id="start" name="开始"/>
  </process>
  <bpmndi:BPMNDiagram id="d">
    <bpmndi:BPMNPlane id="p" bpmnElement="new-process">
      <bpmndi:BPMNShape id="start_di" bpmnElement="start">
        <dc:Bounds x="170" y="120" width="36" height="36"/>
      </bpmndi:BPMNShape>
    </bpmndi:BPMNPlane>
  </bpmndi:BPMNDiagram>
</definitions>`

onMounted(async () => {
  if (!canvasRef.value) return
  modeler = new BpmnJS({ container: canvasRef.value })

  modeler.on('selection.changed', (e: any) => {
    const el = e.newSelection?.[0]
    syncSelection(el)
  })
  modeler.on('element.changed', (e: any) => {
    if (selected.value && e.element?.id === selected.value.id) {
      syncSelection(e.element)
    }
  })

  await setXml(props.initialXml || BLANK_TEMPLATE)
})

onBeforeUnmount(() => {
  try { modeler?.destroy() } catch { /* */ }
  modeler = null
})

watch(() => props.initialXml, async (v) => {
  if (v && modeler) await setXml(v)
})

async function setXml(xml: string) {
  if (!modeler) return
  try {
    await modeler.importXML(xml)
    modeler.get('canvas').zoom('fit-viewport', 'auto')
  } catch (e: any) {
    console.warn('[BpmnModeler] importXML 失败:', e)
    ElMessage.error('BPMN XML 解析失败：' + (e?.message || String(e)))
  }
}

async function getXml(): Promise<string> {
  if (!modeler) return ''
  const { xml } = await modeler.saveXML({ format: true })
  return xml
}

function syncSelection(el: any) {
  if (!el) {
    selected.value = null
    return
  }
  selected.value = el
  const bo = el.businessObject || {}
  selectedId   .value = bo.id   || ''
  selectedName .value = bo.name || ''
  selectedFormKey       .value = bo.get?.('flowable:formKey') || bo['flowable:formKey'] || ''
  // 反解审批人表达式 → 选择器状态
  parseApprover(
    bo.get?.('flowable:assignee') || bo['flowable:assignee'] || '',
    bo.get?.('flowable:candidateUsers') || bo['flowable:candidateUsers'] || '',
  )
  // 反解流转条件（仅 sequenceFlow）
  if (el.type === 'bpmn:SequenceFlow') parseCondition(bo)
  // 读取 readonly 字段（从 extensionElements/oa:fieldPerm）
  readonlyFieldsCsv.value = collectReadonlyFields(bo).join(',')
  readonlyFieldsList.value = collectReadonlyFields(bo)
}

/** 反解 flowable:assignee / candidateUsers 表达式 → 选择器状态；失败退化 custom 兜底不丢数据。 */
function parseApprover(assignee: string, candidate: string) {
  approverRole.value = ''
  approverUserId.value = ''
  approverCustomExpr.value = ''
  approverPickerModel.value = null
  const a = (assignee || '').trim()
  const c = (candidate || '').trim()
  // role：candidateUsers="${candidate.role('code')}"
  const role = c.match(/candidate\.role\s*\(\s*'((?:[^']|'')*)'\s*\)/)
  if (c && role) { approverType.value = 'role'; approverRole.value = role[1].replace(/''/g, "'"); return }
  // 三类主管
  if (/candidate\.supervisor\s*\(/.test(a)) { approverType.value = 'supervisor'; return }
  if (/candidate\.deptLeader\s*\(/.test(a)) { approverType.value = 'deptLeader'; return }
  if (/candidate\.topLeader\s*\(/.test(a)) { approverType.value = 'topLeader'; return }
  // user：assignee="${candidate.user(123)}"
  const user = a.match(/candidate\.user\s*\(\s*(\d+)\s*\)/)
  if (a && user) { approverType.value = 'user'; approverUserId.value = user[1]; return }
  // 无值=默认直接主管；有值但无法解析=高级表达式兜底
  if (!a && !c) { approverType.value = 'supervisor'; return }
  approverType.value = 'custom'
  approverCustomExpr.value = a || c
}

/** 反解 sequenceFlow conditionExpression → 字段/比较/值；失败退化为原始表达式文本框。 */
function parseCondition(bo: any) {
  condField.value = ''
  condOp.value = 'gt'
  condValue.value = ''
  condRawExpr.value = ''
  condParseFailed.value = false
  const body: string = (bo?.conditionExpression?.body || bo?.conditionExpression?.get?.('body') || '').trim()
  if (!body) return
  // 仅识别「单字段 op 字面量」这类简单条件：value 只接受 数字 或 '单引号字符串'。
  // 复合式(如 ${days != null and days >= 3})/变量比较一律不匹配 → 落原始表达式兜底框,
  // 避免把合法复合条件误解析后编辑时损坏(踩 leave.bpmn20.xml 的真实条件)。
  const m = body.match(/^\$\{\s*([A-Za-z_]\w*)\s*(>=|<=|==|!=|>|<)\s*('(?:[^']|'')*'|-?\d+(?:\.\d+)?)\s*\}$/)
  if (!m) { condParseFailed.value = true; condRawExpr.value = body; return }
  condField.value = m[1]
  condOp.value = RAW_TO_OP[m[2]] || 'gt'
  const raw = m[3].trim()
  const str = raw.match(/^'((?:[^']|'')*)'$/)   // 字符串字面量去引号 + 反 SpEL 转义
  condValue.value = str ? str[1].replace(/''/g, "'") : raw
}

function collectReadonlyFields(bo: any): string[] {
  const ext = bo?.extensionElements?.values || []
  const out: string[] = []
  for (const v of ext) {
    const isFieldPerm = (v.$type || '').toLowerCase().endsWith(':fieldperm') ||
                        (v.$type || '').endsWith('fieldPerm')
    if (!isFieldPerm) continue
    const field = v.field || v.$attrs?.['field']
    const mode  = v.mode  || v.$attrs?.['mode']
    if (field && String(mode).toLowerCase() === 'readonly') out.push(field)
  }
  return out
}

function modeling() { return modeler?.get('modeling') }

function onIdChange() {
  if (!selected.value || !selectedId.value) return
  try {
    modeling()?.updateProperties(selected.value, { id: selectedId.value })
  } catch (e: any) { ElMessage.error('ID 修改失败：' + (e?.message || String(e))) }
}

function onNameChange() {
  if (!selected.value) return
  modeling()?.updateProperties(selected.value, { name: selectedName.value })
}

function onFormKeyChange() {
  if (!selected.value) return
  modeling()?.updateProperties(selected.value, { 'flowable:formKey': selectedFormKey.value || undefined })
}

// ── 审批人写回 ──
function onApproverTypeChange() {
  approverRole.value = ''
  approverUserId.value = ''
  approverCustomExpr.value = ''
  applyApprover()
}
/** 选择器状态 → flowable:assignee / candidateUsers（互斥写：role 写 candidateUsers 并清 assignee，反之亦然）。 */
function applyApprover() {
  if (!selected.value) return
  let assignee: string | undefined
  let candidate: string | undefined
  switch (approverType.value) {
    case 'supervisor': assignee = '${candidate.supervisor(applicantId)}'; break
    case 'deptLeader': assignee = '${candidate.deptLeader(applicantId)}'; break
    case 'topLeader':  assignee = '${candidate.topLeader(applicantId)}'; break
    case 'user':       assignee = approverUserId.value ? `\${candidate.user(${approverUserId.value})}` : undefined; break
    case 'role':       candidate = approverRole.value ? `\${candidate.role('${spelStr(approverRole.value)}')}` : undefined; break
    case 'custom':     {
      const e = approverCustomExpr.value.trim()
      // custom 落到 assignee（多数候选人表达式都是单人指派）；为空则清两者
      assignee = e || undefined
      break
    }
  }
  modeling()?.updateProperties(selected.value, {
    'flowable:assignee': assignee,
    'flowable:candidateUsers': candidate,
  })
}
function onApproverPicked(v: string | string[]) {
  approverUserId.value = Array.isArray(v) ? (v[0] || '') : v
  applyApprover()
}

// ── 流转条件写回 ──
/** 字段/比较/值 → conditionExpression ${field op value}；字段空=清空条件（默认流转线）。 */
function applyCondition() {
  if (!selected.value || !modeler) return
  const f = condField.value.trim()
  if (!f) { clearCondition(); return }
  const v = condValue.value
  const isNum = /^-?\d+(\.\d+)?$/.test(String(v).trim())
  // 数值不加引号；其它加单引号 + SpEL 转义；裸运算符由 moddle 序列化时做 XML 转义（勿双重转义）
  const valExpr = v === '' ? "''" : (isNum ? String(v).trim() : `'${spelStr(String(v))}'`)
  const body = `\${${f} ${OP_RAW[condOp.value]} ${valExpr}}`
  writeConditionBody(body)
}
/** 兜底原始表达式直接写入（不解析）。 */
function applyRawCondition() {
  if (!condRawExpr.value.trim()) { clearCondition(); return }
  writeConditionBody(condRawExpr.value.trim())
}
function writeConditionBody(body: string) {
  const moddle = modeler.get('moddle')
  const expr = moddle.create('bpmn:FormalExpression', { body })
  modeling()?.updateProperties(selected.value, { conditionExpression: expr })
}
function clearCondition() {
  modeling()?.updateProperties(selected.value, { conditionExpression: undefined })
}

/**
 * 候选人预览：解析 ${candidate.xxx(...)} 调 /internal/org/resolve 看实际命中谁。
 * applicantId 用当前登录用户做占位。
 */
async function previewAssignee() {
  const bo = selected.value?.businessObject || {}
  const expr = (bo.get?.('flowable:assignee') || bo['flowable:assignee'] || bo.get?.('flowable:candidateUsers') || bo['flowable:candidateUsers'] || '')
  if (!expr) { ElMessage.warning('请先选择审批人'); return }
  previewing.value = true
  try {
    let body: any = null
    const supMatch  = expr.match(/candidate\.supervisor\s*\(/)
    const depMatch  = expr.match(/candidate\.deptLeader\s*\(/)
    const topMatch  = expr.match(/candidate\.topLeader\s*\(/)
    const roleMatch = expr.match(/candidate\.role\s*\(\s*['"]([^'"]+)['"]\s*\)/)
    let userInfo: any = null
    try { userInfo = JSON.parse(localStorage.getItem('oa.user') || 'null') } catch { userInfo = null }
    const me        = userInfo?.id ? Number(userInfo.id) : null
    if (supMatch)  body = { kind: 'supervisor',  applicantId: me }
    else if (depMatch) body = { kind: 'dept_leader', applicantId: me }
    else if (topMatch) body = { kind: 'top_leader',  applicantId: me }
    else if (roleMatch) body = { kind: 'role', ref: roleMatch[1] }
    else { ElMessage.warning('无法解析表达式（仅支持 candidate.supervisor/deptLeader/topLeader/role(...)）'); return }

    const resp = await http.post<any, any>('/internal/org/resolve', body)
    const ids: number[] = resp?.userIds || []
    ElMessageBox.alert(
      ids.length ? `命中 ${ids.length} 个用户：user-${ids.join(', user-')}` : '未命中任何用户（兜底会返回 super_admin）',
      '候选人预览',
      { type: ids.length ? 'success' : 'warning' },
    )
  } catch (e: any) {
    ElMessage.error('预览失败：' + (e?.message || String(e)))
  } finally { previewing.value = false }
}

/**
 * fieldPerm 编辑：用 bpmn-js moddle 重建 extensionElements，
 * 把 readonlyFieldsCsv 拆出来生成 <oa:fieldPerm field=X mode="readonly"/>。
 */
function onFieldPermChange() {
  if (!selected.value || !modeler) return
  const src = (props.formFields && props.formFields.length)
    ? readonlyFieldsList.value
    : readonlyFieldsCsv.value.split(',').map(s => s.trim()).filter(Boolean)
  const fields = src
  const moddle = modeler.get('moddle')
  const bo = selected.value.businessObject
  let ext = bo.extensionElements
  // 移除已有 fieldPerm
  const remaining: any[] = (ext?.values || []).filter((v: any) => {
    const t = (v.$type || '').toLowerCase()
    return !t.endsWith(':fieldperm') && !t.endsWith('fieldperm')
  })
  // 新增 fieldPerm
  for (const f of fields) {
    const fp = moddle.create('oa:FieldPerm', { field: f, mode: 'readonly' })
    remaining.push(fp)
  }
  if (remaining.length === 0) {
    modeling()?.updateProperties(selected.value, { extensionElements: undefined })
  } else {
    if (!ext) ext = moddle.create('bpmn:ExtensionElements', { values: [] })
    ext.values = remaining
    modeling()?.updateProperties(selected.value, { extensionElements: ext })
  }
}

function undo()    { modeler?.get('commandStack').undo() }
function redo()    { modeler?.get('commandStack').redo() }
function zoomIn()  { modeler?.get('zoomScroll').stepZoom(1) }
function zoomOut() { modeler?.get('zoomScroll').stepZoom(-1) }
function zoomFit() { modeler?.get('canvas').zoom('fit-viewport', 'auto') }

function onMoreCmd(cmd: string) {
  if (cmd === 'import') fileInput.value?.click()
  else if (cmd === 'export') downloadXml()
}

async function loadTemplate() {
  try {
    await ElMessageBox.confirm('将清空当前画布并载入空白模板，未保存内容会丢失。继续？', '新建空白流程', { type: 'warning' })
  } catch { return }
  await setXml(BLANK_TEMPLATE)
}

async function downloadXml() {
  const xml = await getXml()
  const blob = new Blob([xml], { type: 'application/xml' })
  const url = URL.createObjectURL(blob)
  const a = document.createElement('a')
  a.href = url
  a.download = 'process.bpmn20.xml'
  a.click()
  URL.revokeObjectURL(url)
}

function onUpload(e: Event) {
  const file = (e.target as HTMLInputElement).files?.[0]
  if (!file) return
  const reader = new FileReader()
  reader.onload = async () => { await setXml(String(reader.result)) }
  reader.readAsText(file)
}
</script>

<style scoped lang="scss">
.modeler-wrapper { display: flex; flex-direction: column; gap: 8px; height: 100%; }
.toolbar { padding: 8px; background: #fff; border: 1px solid #e5e7eb; border-radius: 8px; display: flex; flex-wrap: wrap; }
.body { display: grid; grid-template-columns: 1fr 280px; gap: 8px; min-height: 540px; }
.canvas {
  height: 540px; border: 1px solid #e5e7eb; border-radius: 8px; background: #fafafa;
}
.props {
  border: 1px solid #e5e7eb; border-radius: 8px; padding: 12px; background: #fff;
  &.empty { display: grid; place-items: center; }
}
.props-title { font-weight: 600; margin-bottom: 8px; padding-bottom: 8px; border-bottom: 1px dashed #e5e7eb; }
.muted { color: #94a3b8; font-size: 12px; }
.help { color: #94a3b8; font-size: 12px; line-height: 1.5; margin-top: 4px; }
</style>
