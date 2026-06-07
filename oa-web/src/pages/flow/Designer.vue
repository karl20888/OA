<template>
  <div
    v-loading="loading"
    class="designer-page"
  >
    <header class="page-header">
      <div>
        <h2 class="page-title">
          流程设计器
        </h2>
        <p class="page-subtitle">
          高级模式：自由编排审批流程图，可保存草稿或发布启用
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
          发布/启用流程
        </el-button>
      </div>
    </header>

    <div class="oa-card meta">
      <el-form
        inline
        :model="meta"
      >
        <el-form-item label="流程标识">
          <el-input
            v-model="meta.processKey"
            placeholder="留空将自动生成"
            :disabled="!!draftId"
            style="width:200px"
          >
            <template
              v-if="draftId"
              #suffix
            >
              <el-tooltip content="草稿已建，流程标识不可再改">
                <el-icon><Lock /></el-icon>
              </el-tooltip>
            </template>
          </el-input>
        </el-form-item>
        <el-form-item label="名称">
          <el-input
            v-model="meta.name"
            placeholder="如 我的流程"
            style="width:200px"
          />
        </el-form-item>
        <el-form-item label="绑定表单(可选)">
          <el-select
            v-model="meta.formKey"
            filterable
            clearable
            placeholder="不绑定则条件字段手填"
            style="width:200px"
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
            v-model="meta.category"
            style="width:140px"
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
            v-model="meta.remark"
            placeholder="可选"
            style="width:240px"
          />
        </el-form-item>
      </el-form>
    </div>

    <div class="oa-card modeler">
      <BpmnModeler
        ref="modelerRef"
        :initial-xml="initialXml"
        :form-fields="formFields"
      />
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, reactive, onMounted } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { Document, Promotion, Back, Lock } from '@element-plus/icons-vue'
import { ElMessage, ElMessageBox } from 'element-plus'
import BpmnModeler from '@/components/BpmnModeler.vue'
import { draftApi, flowApi, formSchemaApi } from '@/api/flow'
import { CATEGORY_OPTIONS } from '@/composables/useFlowLabels'
import type { FormField, FormSchemaObj } from '@/components/DynamicForm.vue'

const PROCESS_KEY_RE = /^[a-zA-Z][a-zA-Z0-9_-]*$/

const route  = useRoute()
const router = useRouter()
const modelerRef = ref<any>(null)

const loading    = ref(false)
const saving     = ref(false)
const publishing = ref(false)
const draftId    = ref<number | null>(null)
const initialXml = ref<string>('')

const meta = reactive({
  processKey: '',
  name:       '',
  category:   'biz',
  remark:     '',
  formKey:    '',
})

const formKeyOptions = ref<{ key: string; label: string }[]>([])
const formFields = ref<FormField[]>([])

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

async function loadDraft(id: number) {
  loading.value = true
  try {
    const d = await draftApi.get(id)
    draftId.value      = d.id
    meta.processKey    = d.processKey
    meta.name          = d.name
    meta.category      = d.category
    meta.remark        = d.remark || ''
    initialXml.value   = d.bpmnXml
  } finally {
    loading.value = false
  }
}

async function loadDeployed(key: string) {
  loading.value = true
  try {
    const def = await flowApi.getDefinition(key)
    meta.processKey  = def.key
    meta.name        = def.name
    meta.category    = def.category || 'biz'
    initialXml.value = def.bpmnXml || ''
  } finally {
    loading.value = false
  }
}

/** 自动生成 processKey（对用户隐藏）：wf + 36进制毫秒 + 3位随机，字母开头、唯一、合法。 */
function genProcessKey(): string {
  const rnd = Math.floor(Math.random() * 46656).toString(36).padStart(3, '0')
  return 'wf' + Date.now().toString(36) + rnd
}

async function saveDraft() {
  if (!meta.name) { ElMessage.error('流程名称必填'); return }
  // processKey 对用户隐藏/可选：新建留空则自动生成；用户填了才校验格式
  if (!draftId.value) {
    if (!meta.processKey) meta.processKey = genProcessKey()
    else if (!PROCESS_KEY_RE.test(meta.processKey)) {
      ElMessage.error('流程标识须字母开头，仅含字母/数字/下划线/连字符（不能有中文或空格）'); return
    }
  }
  saving.value = true
  try {
    const xml = await modelerRef.value.getXml()
    if (draftId.value) {
      await draftApi.update(draftId.value, {
        name: meta.name, category: meta.category, remark: meta.remark, bpmnXml: xml,
      })
      ElMessage.success('草稿已保存')
    } else {
      const id = await draftApi.create({
        processKey: meta.processKey, name: meta.name, category: meta.category,
        remark: meta.remark || undefined, bpmnXml: xml,
      })
      draftId.value = id
      ElMessage.success(`草稿已新建 (id=${id})`)
      // 修正路由
      router.replace(`/flow/designer/${id}`)
    }
  } finally { saving.value = false }
}

async function publish() {
  if (!draftId.value) { ElMessage.warning('请先保存草稿'); return }
  try {
    await ElMessageBox.confirm(
      `将发布并启用流程 [${meta.name || meta.processKey}]，会生成新版本并对发起人开放。继续？`, '发布/启用流程', { type: 'warning' },
    )
    publishing.value = true
    const r = await draftApi.publish(draftId.value)
    ElMessage.success(`已部署 ${r?.deploy?.processKey || meta.processKey} v${r?.deploy?.version || '?'}`)
  } catch (e: any) {
    if (e !== 'cancel' && e?.message !== 'cancel') { /* 已 toast */ }
  } finally { publishing.value = false }
}

onMounted(async () => {
  await loadFormKeys()
  const id  = route.params.id
  const key = route.query.key as string | undefined
  if (id && id !== 'new') {
    await loadDraft(Number(id))
  } else if (key) {
    await loadDeployed(key)
  }
  if (meta.formKey) await loadFormFields(meta.formKey)
})
</script>

<style scoped lang="scss">
@use '@/styles/variables.scss' as *;

.designer-page { display: flex; flex-direction: column; gap: $sp-4; }
.page-header { display: flex; justify-content: space-between; align-items: center; }
.hd-actions { display: flex; gap: $sp-2; }
.meta { padding: $sp-3 $sp-5; }
.modeler { padding: $sp-3; min-height: 640px; }
</style>
