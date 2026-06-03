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
          可视化编辑 BPMN 2.0 + 保存为草稿 + 一键发布到 Flowable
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
          发布到 Flowable
        </el-button>
      </div>
    </header>

    <div class="oa-card meta">
      <el-form
        inline
        :model="meta"
      >
        <el-form-item label="processKey *">
          <el-input
            v-model="meta.processKey"
            placeholder="如 my-flow"
            :disabled="!!draftId"
            style="width:200px"
          />
        </el-form-item>
        <el-form-item label="名称 *">
          <el-input
            v-model="meta.name"
            placeholder="如 我的流程"
            style="width:200px"
          />
        </el-form-item>
        <el-form-item label="分类">
          <el-input
            v-model="meta.category"
            style="width:120px"
          />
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
      />
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, reactive, onMounted } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { Document, Promotion, Back } from '@element-plus/icons-vue'
import { ElMessage, ElMessageBox } from 'element-plus'
import BpmnModeler from '@/components/BpmnModeler.vue'
import { draftApi, flowApi } from '@/api/flow'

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
})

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

async function saveDraft() {
  if (!meta.processKey || !meta.name) {
    ElMessage.error('processKey 与名称必填'); return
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
      `把 [${meta.processKey}] 部署到 Flowable，将生成新版本。继续？`, '发布', { type: 'warning' },
    )
    publishing.value = true
    const r = await draftApi.publish(draftId.value)
    ElMessage.success(`已部署 ${r?.deploy?.processKey || meta.processKey} v${r?.deploy?.version || '?'}`)
  } catch (e: any) {
    if (e !== 'cancel' && e?.message !== 'cancel') { /* 已 toast */ }
  } finally { publishing.value = false }
}

onMounted(async () => {
  const id  = route.params.id
  const key = route.query.key as string | undefined
  if (id && id !== 'new') {
    await loadDraft(Number(id))
  } else if (key) {
    await loadDeployed(key)
  }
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
