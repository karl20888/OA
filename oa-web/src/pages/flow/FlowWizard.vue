<template>
  <div
    v-loading="loading"
    class="wizard-page"
  >
    <header class="page-header">
      <div>
        <h2 class="page-title">
          流程设计器（向导）
        </h2>
        <p class="page-subtitle">
          无需懂 BPMN，逐级配置审批流
        </p>
      </div>
      <div class="hd-actions">
        <el-button
          :icon="Back"
          plain
          @click="$router.push('/flow/definitions')"
        >
          返回定义
        </el-button>
        <el-button
          type="primary"
          :icon="Document"
          :loading="saving"
          @click="saveDraft"
        >
          {{ draftId ? '保存草稿' : '另存为草稿' }}
        </el-button>
        <el-button
          type="success"
          :icon="Promotion"
          :loading="publishing"
          :disabled="!draftId"
          @click="publish"
        >
          发布
        </el-button>
        <el-button
          v-if="canAdvanced"
          :icon="MagicStick"
          plain
          @click="goAdvanced"
        >
          转高级模式
        </el-button>
      </div>
    </header>

    <div class="oa-card meta">
      <el-form
        inline
        :model="model"
      >
        <el-form-item label="名称 *">
          <el-input
            v-model="model.name"
            placeholder="如 我的流程"
            style="width: 200px"
          />
        </el-form-item>
        <el-form-item label="绑定表单 *">
          <el-select
            v-model="model.formKey"
            filterable
            placeholder="选择表单"
            style="width: 200px"
            @change="onFormKeyChange"
          >
            <el-option
              v-for="k in formKeyOptions"
              :key="k.key"
              :label="k.label"
              :value="k.key"
            />
          </el-select>
        </el-form-item>
        <el-form-item label="分类">
          <el-select
            v-model="model.category"
            style="width: 140px"
          >
            <el-option
              v-for="c in CATEGORY_OPTIONS"
              :key="c.value"
              :label="c.label"
              :value="c.value"
            />
          </el-select>
        </el-form-item>
      </el-form>
    </div>

    <div class="oa-card chain-wrap">
      <WizardChain
        :nodes="model.nodes"
        :field-label-map="fieldLabelMap"
        :role-name-map="roleNameMap"
        @add="onAdd"
        @edit="onEdit"
        @remove="onRemove"
      />
    </div>

    <WizardNodeEditor
      v-model:visible="editorVisible"
      :node="editingNode"
      :form-fields="formFields"
      @save="onEditorSave"
    />
  </div>
</template>

<script setup lang="ts">
import { ref, reactive, computed, onMounted } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { Back, Document, Promotion, MagicStick } from '@element-plus/icons-vue'
import { ElMessage, ElMessageBox } from 'element-plus'
import { draftApi, formSchemaApi } from '@/api/flow'
import { orgApi } from '@/api/org'
import { useBpmnGenerator } from '@/composables/useBpmnGenerator'
import { CATEGORY_OPTIONS } from '@/composables/useFlowLabels'
import type { FlowWizardModel, WizardNode } from '@/types/flowWizard'
import type { FormField, FormSchemaObj } from '@/components/DynamicForm.vue'
import { useAuthStore } from '@/stores/auth'
import WizardChain from '@/components/flow/wizard/WizardChain.vue'
import WizardNodeEditor from '@/components/flow/wizard/WizardNodeEditor.vue'

const route = useRoute()
const router = useRouter()
const auth = useAuthStore()
const { validateModel, generateBpmn } = useBpmnGenerator()

const loading = ref(false)
const saving = ref(false)
const publishing = ref(false)
const draftId = ref<number | null>(null)

const model = reactive<FlowWizardModel>({
  processKey: '',
  name: '',
  category: 'biz',
  formKey: '',
  nodes: [],
})

const canAdvanced = computed(() => auth.hasPerm('flow.definition.write') || auth.hasPerm('*'))

// ── 表单字段 ──
const formKeyOptions = ref<{ key: string; label: string }[]>([])
const formFields = ref<FormField[]>([])
const fieldLabelMap = computed<Record<string, string>>(() => {
  const m: Record<string, string> = {}
  for (const f of formFields.value) m[f.key] = f.label || f.key
  return m
})

// 下拉显示中文表单名（取 remark，去掉「预置」前缀）；value 仍是 formKey，回显/提交不变。
async function loadFormKeys() {
  try {
    const list = await formSchemaApi.list()
    const seen = new Set<string>()
    const opts: { key: string; label: string }[] = []
    for (const s of (list || [])) {
      if (seen.has(s.formKey)) continue
      seen.add(s.formKey)
      opts.push({ key: s.formKey, label: (s.remark || s.formKey).replace(/^预置/, '') })
    }
    formKeyOptions.value = opts
  } catch {
    formKeyOptions.value = []
  }
}

// 角色名映射：链上节点卡把 role code 显示为角色名（避免露出原始 code）。
const roleNameMap = ref<Record<string, string>>({})
async function loadRoleNames() {
  try {
    const opts = await orgApi.roleOptions()
    const m: Record<string, string> = {}
    for (const o of opts) m[o.value] = o.label
    roleNameMap.value = m
  } catch {
    /* 拦截器已提示 */
  }
}

async function loadFormFields(formKey: string) {
  formFields.value = []
  if (!formKey) return
  try {
    const row = await formSchemaApi.active(formKey, { silent: true })
    const schema = JSON.parse(row.schemaJson) as FormSchemaObj
    formFields.value = schema.fields || []
  } catch {
    formFields.value = []
  }
}

function onFormKeyChange(k: string) {
  loadFormFields(k)
}

// ── 节点编辑 ──
const editorVisible = ref(false)
const editingNode = ref<WizardNode | null>(null)
const editIndex = ref<number>(-1)         // -1 = 新建
const pendingInsertAt = ref<number>(0)

function blankNode(): WizardNode {
  return {
    id: 'node_' + Date.now(),
    name: '审批节点',
    approverType: 'supervisor',
    mode: 'single',
  }
}

function onAdd(insertAt: number) {
  editIndex.value = -1
  pendingInsertAt.value = insertAt
  editingNode.value = blankNode()
  editorVisible.value = true
}

function onEdit(index: number) {
  editIndex.value = index
  editingNode.value = model.nodes[index]
  editorVisible.value = true
}

function onRemove(index: number) {
  model.nodes.splice(index, 1)
}

function onEditorSave(node: WizardNode) {
  if (editIndex.value < 0) {
    model.nodes.splice(pendingInsertAt.value, 0, node)
  } else {
    model.nodes[editIndex.value] = node
  }
}

// ── 生成 / 校验 ──
async function validateAndGen(): Promise<string | null> {
  const errs = validateModel(model)
  if (errs.length) { ElMessage.error(errs[0]); return null }
  try {
    return await generateBpmn(model)
  } catch (e: unknown) {
    ElMessage.error(e instanceof Error ? e.message : '生成 BPMN 失败')
    return null
  }
}

/** 自动生成 processKey（对用户隐藏）：wf + 36进制毫秒 + 3位随机，字母开头、唯一、合法。 */
function genProcessKey(): string {
  const rnd = Math.floor(Math.random() * 46656).toString(36).padStart(3, '0')
  return 'wf' + Date.now().toString(36) + rnd
}

async function saveDraft() {
  saving.value = true
  try {
    if (!draftId.value && !model.processKey) model.processKey = genProcessKey()
    const xml = await validateAndGen()
    if (!xml) return
    const wizardModel = JSON.stringify(model)
    if (draftId.value) {
      await draftApi.update(draftId.value, {
        name: model.name, category: model.category, bpmnXml: xml, wizardModel,
      })
      ElMessage.success('草稿已保存')
    } else {
      const id = await draftApi.create({
        processKey: model.processKey, name: model.name, category: model.category,
        bpmnXml: xml, wizardModel,
      })
      draftId.value = id
      ElMessage.success(`草稿已新建 (id=${id})`)
      router.replace(`/flow/designer/${id}`)
    }
  } finally {
    saving.value = false
  }
}

async function publish() {
  if (!draftId.value) { ElMessage.warning('请先保存草稿'); return }
  try {
    await ElMessageBox.confirm(
      `把 [${model.processKey}] 部署到 Flowable，将生成新版本。继续？`, '发布', { type: 'warning' },
    )
    publishing.value = true
    const r = await draftApi.publish(draftId.value)
    ElMessage.success(`已部署 ${r?.deploy?.processKey || model.processKey} v${r?.deploy?.version || '?'}`)
  } catch (e: any) {
    if (e !== 'cancel' && e?.message !== 'cancel') { /* 已 toast */ }
  } finally {
    publishing.value = false
  }
}

async function goAdvanced() {
  if (!draftId.value) { ElMessage.warning('请先保存草稿再转高级模式'); return }
  try {
    await ElMessageBox.confirm(
      '转高级模式后将无法用向导继续编辑此流程（单向不可逆），确定？',
      '转高级模式', { type: 'warning', confirmButtonText: '确定转高级' },
    )
    router.push(`/flow/designer/${draftId.value}?mode=advanced`)
  } catch {
    /* 取消 */
  }
}

onMounted(async () => {
  await loadFormKeys()
  loadRoleNames()
  const id = route.params.id
  if (id && id !== 'new') {
    loading.value = true
    try {
      const d = await draftApi.get(Number(id))
      draftId.value = d.id
      model.processKey = d.processKey
      model.name = d.name
      model.category = d.category
      if (d.wizardModel) {
        try {
          const wm = JSON.parse(d.wizardModel) as FlowWizardModel
          model.formKey = wm.formKey || ''
          model.nodes = Array.isArray(wm.nodes) ? wm.nodes : []
          if (wm.category) model.category = wm.category
          if (model.formKey) await loadFormFields(model.formKey)
        } catch {
          ElMessage.warning('草稿向导数据损坏，无法还原节点')
        }
      } else {
        // 无 wizardModel = 已转高级编辑，不能再用向导
        ElMessage.warning('该流程已转高级模式编辑，无法用向导')
        router.replace(`/flow/designer/${d.id}?mode=advanced`)
      }
    } finally {
      loading.value = false
    }
  }
})
</script>

<style scoped lang="scss">
@use '@/styles/variables.scss' as *;

.wizard-page { display: flex; flex-direction: column; gap: $sp-4; }
.page-header { display: flex; justify-content: space-between; align-items: center; }
.hd-actions { display: flex; gap: $sp-2; }
.meta { padding: $sp-3 $sp-5; }
.chain-wrap { padding: $sp-5; min-height: 480px; }
</style>
