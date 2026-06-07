<template>
  <div class="defs-page">
    <header class="page-header">
      <h2 class="page-title">
        流程定义
      </h2>
      <p class="page-subtitle">
        已部署到 Flowable 的流程模板 + 草稿管理（管理员）
      </p>
    </header>

    <el-tabs v-model="tab">
      <el-tab-pane
        label="已部署"
        name="deployed"
      />
      <el-tab-pane
        label="草稿"
        name="drafts"
      />
    </el-tabs>

    <!-- 已部署 -->
    <div
      v-if="tab === 'deployed'"
      v-loading="loadingDef"
      class="oa-card list"
    >
      <div class="toolbar">
        <div class="muted">
          共 <strong>{{ deployed.length }}</strong> 个已部署流程
        </div>
        <div class="grow" />
        <el-button
          :icon="Refresh"
          plain
          @click="loadDef"
        >
          刷新
        </el-button>
        <el-button
          type="primary"
          :icon="Upload"
          @click="openDeploy"
        >
          部署 BPMN XML
        </el-button>
      </div>
      <el-table
        :data="deployed"
        stripe
        empty-text="尚无已部署流程"
      >
        <el-table-column
          type="index"
          width="55"
          label="#"
        />
        <el-table-column
          label="名称"
          prop="name"
          min-width="180"
        />
        <el-table-column
          label="分类"
          width="120"
        >
          <template #default="{ row }">
            {{ categoryLabel(row.category) }}
          </template>
        </el-table-column>
        <el-table-column
          label="版本"
          prop="version"
          width="80"
        >
          <template #default="{ row }">
            v{{ row.version }}
          </template>
        </el-table-column>
        <el-table-column
          label="操作"
          width="220"
          align="center"
        >
          <template #default="{ row }">
            <el-button
              size="small"
              plain
              @click="viewXml(row)"
            >
              查看 XML
            </el-button>
            <el-button
              size="small"
              type="primary"
              plain
              @click="editInDesigner(row)"
            >
              设计器打开
            </el-button>
          </template>
        </el-table-column>
      </el-table>
    </div>

    <!-- 草稿 -->
    <div
      v-else
      v-loading="loadingDraft"
      class="oa-card list"
    >
      <div class="toolbar">
        <div class="muted">
          共 <strong>{{ drafts.length }}</strong> 份草稿
        </div>
        <div class="grow" />
        <el-button
          :icon="Refresh"
          plain
          @click="loadDrafts"
        >
          刷新
        </el-button>
        <el-button
          type="primary"
          :icon="Plus"
          @click="newFlow"
        >
          新建流程
        </el-button>
      </div>
      <el-table
        :data="drafts"
        stripe
        empty-text="暂无草稿"
      >
        <el-table-column
          type="index"
          width="55"
          label="#"
        />
        <el-table-column
          label="名称"
          prop="name"
          min-width="160"
        />
        <el-table-column
          label="分类"
          width="100"
        >
          <template #default="{ row }">
            {{ categoryLabel(row.category) }}
          </template>
        </el-table-column>
        <el-table-column
          label="状态"
          width="100"
        >
          <template #default="{ row }">
            <el-tag
              v-if="row.status === 1"
              type="success"
            >
              已发布 v{{ row.versionHint }}
            </el-tag>
            <el-tag
              v-else
              type="info"
            >
              草稿
            </el-tag>
          </template>
        </el-table-column>
        <el-table-column
          label="更新时间"
          prop="updatedAt"
          width="180"
        />
        <el-table-column
          label="操作"
          width="380"
          align="center"
          fixed="right"
        >
          <template #default="{ row }">
            <el-button
              size="small"
              plain
              @click="openEditDraft(row)"
            >
              XML 编辑
            </el-button>
            <el-button
              size="small"
              type="primary"
              plain
              @click="openDesigner(row)"
            >
              设计器
            </el-button>
            <el-button
              size="small"
              type="success"
              @click="onPublish(row)"
            >
              发布
            </el-button>
            <el-button
              size="small"
              type="danger"
              plain
              @click="onDeleteDraft(row)"
            >
              删除
            </el-button>
          </template>
        </el-table-column>
      </el-table>
    </div>

    <!-- 草稿编辑 dialog -->
    <el-dialog
      v-model="draftDialog"
      :title="editingId ? '编辑草稿' : '新增草稿'"
      width="780"
      top="4vh"
    >
      <el-form
        :model="draftForm"
        label-width="100px"
      >
        <el-form-item label="流程标识 *">
          <el-input
            v-model="draftForm.processKey"
            placeholder="流程的唯一英文标识，如 leave / expense（部署后再用同标识即生成新版本）"
            :disabled="!!editingId"
          />
        </el-form-item>
        <el-form-item label="名称 *">
          <el-input
            v-model="draftForm.name"
            placeholder="如 请假申请"
          />
        </el-form-item>
        <el-form-item label="分类">
          <el-select
            v-model="draftForm.category"
            style="width: 100%"
          >
            <el-option
              v-for="c in CATEGORY_OPTIONS"
              :key="c.value"
              :label="c.label"
              :value="c.value"
            />
          </el-select>
        </el-form-item>
        <el-form-item label="备注">
          <el-input
            v-model="draftForm.remark"
            placeholder="可选"
          />
        </el-form-item>
        <el-form-item label="BPMN XML *">
          <el-input
            v-model="draftForm.bpmnXml"
            type="textarea"
            :rows="14"
            placeholder="粘贴完整 BPMN 2.0 XML（含 &lt;definitions&gt; 根节点）"
          />
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="draftDialog = false">
          取消
        </el-button>
        <el-button
          type="primary"
          :loading="submitting"
          @click="submitDraft"
        >
          保存
        </el-button>
      </template>
    </el-dialog>

    <!-- 直接部署 dialog -->
    <el-dialog
      v-model="deployDialog"
      title="直接部署 BPMN（跳过草稿）"
      width="780"
      top="4vh"
    >
      <el-form
        :model="deployForm"
        label-width="100px"
      >
        <el-form-item label="名称">
          <el-input
            v-model="deployForm.name"
            placeholder="例如 临时审批流程"
          />
        </el-form-item>
        <el-form-item label="分类">
          <el-select
            v-model="deployForm.category"
            style="width: 100%"
          >
            <el-option
              v-for="c in CATEGORY_OPTIONS"
              :key="c.value"
              :label="c.label"
              :value="c.value"
            />
          </el-select>
        </el-form-item>
        <el-form-item label="BPMN XML *">
          <el-input
            v-model="deployForm.bpmnXml"
            type="textarea"
            :rows="14"
          />
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="deployDialog = false">
          取消
        </el-button>
        <el-button
          type="primary"
          :loading="submitting"
          @click="submitDeploy"
        >
          部署
        </el-button>
      </template>
    </el-dialog>

    <!-- XML 查看 -->
    <el-dialog
      v-model="xmlDialog"
      title="BPMN XML"
      width="900"
      top="4vh"
    >
      <el-input
        v-model="xmlText"
        type="textarea"
        :rows="22"
        readonly
      />
    </el-dialog>
  </div>
</template>

<script setup lang="ts">
import { ref, reactive, onActivated, watch } from 'vue'
import { useRouter } from 'vue-router'
import { Refresh, Upload, Plus } from '@element-plus/icons-vue'
import { ElMessage, ElMessageBox } from 'element-plus'
import { flowApi, draftApi, type FlowDefinition, type FlowDraftSummary, type FlowDraft } from '@/api/flow'
import { categoryLabel, CATEGORY_OPTIONS } from '@/composables/useFlowLabels'

const router = useRouter()

function editInDesigner(row: FlowDefinition) {
  router.push({ path: '/flow/designer', query: { key: row.key } })
}
function openDesigner(row: FlowDraftSummary) {
  router.push(`/flow/designer/${row.id}`)
}

const tab = ref<'deployed' | 'drafts'>('deployed')

// ─── 已部署 ───
const deployed   = ref<FlowDefinition[]>([])
const loadingDef = ref(false)
async function loadDef() {
  loadingDef.value = true
  try { deployed.value = await flowApi.listDefinitions() }
  finally { loadingDef.value = false }
}

const xmlDialog = ref(false)
const xmlText   = ref('')
async function viewXml(row: FlowDefinition) {
  try {
    const d = await flowApi.getDefinition(row.key)
    xmlText.value = d.bpmnXml || '(空)'
    xmlDialog.value = true
  } catch { /* 已提示 */ }
}

// ─── 草稿 ───
const drafts       = ref<FlowDraftSummary[]>([])
const loadingDraft = ref(false)
async function loadDrafts() {
  loadingDraft.value = true
  try { drafts.value = await draftApi.list() }
  finally { loadingDraft.value = false }
}

const draftDialog = ref(false)
const editingId   = ref<number | null>(null)
const submitting  = ref(false)
const draftForm   = reactive<{ processKey: string; name: string; category: string; remark: string; bpmnXml: string }>({
  processKey: '', name: '', category: 'biz', remark: '', bpmnXml: '',
})

// 「新建流程」走友好向导（无需懂 BPMN，processKey 后台自动生成）。
// 手贴 XML 的草稿对话框仅保留给「XML 编辑」已有草稿这一高级场景。
function newFlow() {
  router.push('/flow/designer')
}

async function openEditDraft(row: FlowDraftSummary) {
  try {
    const full: FlowDraft = await draftApi.get(row.id)
    editingId.value = row.id
    draftForm.processKey = full.processKey
    draftForm.name = full.name
    draftForm.category = full.category
    draftForm.remark = full.remark || ''
    draftForm.bpmnXml = full.bpmnXml
    draftDialog.value = true
  } catch { /* */ }
}

async function submitDraft() {
  if (!draftForm.processKey || !draftForm.name || !draftForm.bpmnXml) {
    ElMessage.error('processKey / 名称 / BPMN XML 都必填'); return
  }
  submitting.value = true
  try {
    if (editingId.value) {
      await draftApi.update(editingId.value, {
        name: draftForm.name, category: draftForm.category,
        bpmnXml: draftForm.bpmnXml, remark: draftForm.remark,
      })
      ElMessage.success('草稿已更新')
    } else {
      await draftApi.create({
        processKey: draftForm.processKey, name: draftForm.name,
        category: draftForm.category, bpmnXml: draftForm.bpmnXml,
        remark: draftForm.remark || undefined,
      })
      ElMessage.success('草稿已保存')
    }
    draftDialog.value = false
    loadDrafts()
  } finally { submitting.value = false }
}

async function onPublish(row: FlowDraftSummary) {
  try {
    await ElMessageBox.confirm(`将 [${row.processKey}] 草稿部署到 Flowable，生成新版本？`, '发布', { type: 'warning' })
    const r = await draftApi.publish(row.id)
    ElMessage.success(`已部署 v${r?.deploy?.version || '?'}`)
    loadDrafts()
    loadDef()
  } catch { /* */ }
}

async function onDeleteDraft(row: FlowDraftSummary) {
  try {
    await ElMessageBox.confirm(`确认删除草稿 [${row.processKey}] ${row.name}？`, '删除', { type: 'warning' })
    await draftApi.remove(row.id)
    ElMessage.success('已删除')
    loadDrafts()
  } catch { /* */ }
}

// ─── 直接部署 ───
const deployDialog = ref(false)
const deployForm   = reactive({ name: 'ad-hoc', category: 'biz', bpmnXml: '' })
function openDeploy() {
  deployForm.bpmnXml = bpmnTemplate('ad-hoc', 'Ad-hoc 流程')
  deployDialog.value = true
}
async function submitDeploy() {
  if (!deployForm.bpmnXml) { ElMessage.error('BPMN XML 必填'); return }
  submitting.value = true
  try {
    const r = await flowApi.deploy(deployForm.name, deployForm.category, deployForm.bpmnXml)
    ElMessage.success(`已部署 ${r?.processKey || ''} v${r?.version || '?'}`)
    deployDialog.value = false
    loadDef()
  } finally { submitting.value = false }
}

// 注意：必须带 <bpmndi:BPMNDiagram> 图形坐标，否则 bpmn-js 画布报 "no diagram to display" 白板。
function bpmnTemplate(key: string, name: string): string {
  return `<?xml version="1.0" encoding="UTF-8"?>
<definitions xmlns="http://www.omg.org/spec/BPMN/20100524/MODEL"
             xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"
             xmlns:flowable="http://flowable.org/bpmn"
             xmlns:bpmndi="http://www.omg.org/spec/BPMN/20100524/DI"
             xmlns:dc="http://www.omg.org/spec/DD/20100524/DC"
             xmlns:di="http://www.omg.org/spec/DD/20100524/DI"
             targetNamespace="http://tianxing-oa.com/processes">
  <process id="${key}" name="${name}" isExecutable="true">
    <startEvent id="start" name="开始"/>
    <sequenceFlow id="f1" sourceRef="start" targetRef="task1"/>
    <userTask id="task1" name="直接主管审批"
              flowable:assignee="\${candidate.supervisor(applicantId)}"/>
    <sequenceFlow id="f2" sourceRef="task1" targetRef="end"/>
    <endEvent id="end" name="结束"/>
  </process>
  <bpmndi:BPMNDiagram id="diagram">
    <bpmndi:BPMNPlane id="plane" bpmnElement="${key}">
      <bpmndi:BPMNShape id="start_di" bpmnElement="start">
        <dc:Bounds x="150" y="120" width="36" height="36"/>
      </bpmndi:BPMNShape>
      <bpmndi:BPMNShape id="task1_di" bpmnElement="task1">
        <dc:Bounds x="240" y="103" width="110" height="70"/>
      </bpmndi:BPMNShape>
      <bpmndi:BPMNShape id="end_di" bpmnElement="end">
        <dc:Bounds x="410" y="120" width="36" height="36"/>
      </bpmndi:BPMNShape>
      <bpmndi:BPMNEdge id="f1_di" bpmnElement="f1">
        <di:waypoint x="186" y="138"/>
        <di:waypoint x="240" y="138"/>
      </bpmndi:BPMNEdge>
      <bpmndi:BPMNEdge id="f2_di" bpmnElement="f2">
        <di:waypoint x="350" y="138"/>
        <di:waypoint x="410" y="138"/>
      </bpmndi:BPMNEdge>
    </bpmndi:BPMNPlane>
  </bpmndi:BPMNDiagram>
</definitions>`
}

watch(tab, (v) => { if (v === 'drafts') loadDrafts(); else loadDef() })
onActivated(loadDef)
</script>

<style scoped lang="scss">
@use '@/styles/variables.scss' as *;

.defs-page { display: flex; flex-direction: column; gap: $sp-4; }
.toolbar { display: flex; align-items: center; gap: $sp-3; padding: $sp-3 $sp-5; border-bottom: 1px solid $border-light; }
.toolbar .grow { flex: 1; }
.muted { color: $text-tertiary; font-size: $fs-sm; }
.mono  { font-family: ui-monospace, monospace; font-size: 13px; }
</style>
