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
          <el-form-item label="ID">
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
            <el-form-item label="assignee 预设">
              <el-select
                v-model="assigneePreset"
                placeholder="选预设或直接编辑下方"
                clearable
                style="width:100%"
                @change="onAssigneePreset"
              >
                <el-option
                  label="直接主管 supervisor"
                  value="${candidate.supervisor(applicantId)}"
                />
                <el-option
                  label="部门负责人 deptLeader"
                  value="${candidate.deptLeader(applicantId)}"
                />
                <el-option
                  label="顶级负责人 topLeader"
                  value="${candidate.topLeader(applicantId)}"
                />
              </el-select>
            </el-form-item>
            <el-form-item label="assignee (单人)">
              <el-input
                v-model="selectedAssignee"
                placeholder="${candidate.supervisor(applicantId)}"
                @input="onAssigneeChange"
              >
                <template #append>
                  <el-button
                    size="small"
                    :loading="previewing"
                    @click="previewAssignee"
                  >
                    预览
                  </el-button>
                </template>
              </el-input>
            </el-form-item>
            <el-form-item label="candidateUsers 角色">
              <el-select
                v-model="candidateRolePreset"
                placeholder="按角色快速生成"
                clearable
                style="width:100%"
                @change="onCandidateRolePreset"
              >
                <el-option
                  label="hr 人力"
                  value="hr"
                />
                <el-option
                  label="finance 财务"
                  value="finance"
                />
                <el-option
                  label="legal 法务"
                  value="legal"
                />
                <el-option
                  label="admin 行政"
                  value="admin"
                />
                <el-option
                  label="it IT"
                  value="it"
                />
                <el-option
                  label="manager 经理"
                  value="manager"
                />
                <el-option
                  label="employee 普通员工"
                  value="employee"
                />
              </el-select>
            </el-form-item>
            <el-form-item label="candidateUsers (多人)">
              <el-input
                v-model="selectedCandidateUsers"
                placeholder="${candidate.role('hr')}"
                @input="onCandidateChange"
              />
            </el-form-item>
            <el-form-item label="formKey">
              <el-input
                v-model="selectedFormKey"
                placeholder="如 leave_v1"
                @input="onFormKeyChange"
              />
            </el-form-item>

            <el-divider style="margin: 12px 0">
              字段权限 (oa:fieldPerm)
            </el-divider>
            <el-form-item label="readonly 字段（用,分隔）">
              <el-input
                v-model="readonlyFieldsCsv"
                placeholder="如 days,reason（节点不允许改的字段）"
                @change="onFieldPermChange"
              />
              <div class="help">
                complete 任务时传入这些字段会被拒（4xx）。要可改时清空
              </div>
            </el-form-item>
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
const selectedAssignee      = ref('')
const selectedCandidateUsers = ref('')
const selectedFormKey       = ref('')
const assigneePreset        = ref('')
const candidateRolePreset   = ref('')
const readonlyFieldsCsv     = ref('')
const previewing            = ref(false)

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
  selectedAssignee      .value = bo.get?.('flowable:assignee') || bo['flowable:assignee'] || ''
  selectedCandidateUsers.value = bo.get?.('flowable:candidateUsers') || bo['flowable:candidateUsers'] || ''
  selectedFormKey       .value = bo.get?.('flowable:formKey') || bo['flowable:formKey'] || ''
  assigneePreset.value      = ''
  candidateRolePreset.value = ''
  // 读取 readonly 字段（从 extensionElements/oa:fieldPerm）
  readonlyFieldsCsv.value = collectReadonlyFields(bo).join(',')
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

function onAssigneeChange() {
  if (!selected.value) return
  modeling()?.updateProperties(selected.value, { 'flowable:assignee': selectedAssignee.value || undefined })
}
function onCandidateChange() {
  if (!selected.value) return
  modeling()?.updateProperties(selected.value, { 'flowable:candidateUsers': selectedCandidateUsers.value || undefined })
}
function onFormKeyChange() {
  if (!selected.value) return
  modeling()?.updateProperties(selected.value, { 'flowable:formKey': selectedFormKey.value || undefined })
}

function onAssigneePreset(val: string) {
  if (!val || !selected.value) return
  selectedAssignee.value = val
  onAssigneeChange()
}

function onCandidateRolePreset(role: string) {
  if (!role || !selected.value) return
  selectedCandidateUsers.value = `\${candidate.role('${role}')}`
  onCandidateChange()
}

/**
 * 候选人预览：解析 ${candidate.xxx(...)} 调 /internal/org/resolve 看实际命中谁。
 * applicantId 用当前登录用户做占位。
 */
async function previewAssignee() {
  const expr = selectedAssignee.value || selectedCandidateUsers.value
  if (!expr) { ElMessage.warning('请先填 assignee 或 candidateUsers'); return }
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
  const fields = readonlyFieldsCsv.value.split(',').map(s => s.trim()).filter(Boolean)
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
</style>
