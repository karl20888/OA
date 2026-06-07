<template>
  <div class="kb-page">
    <!-- 左：分类树 -->
    <el-card
      shadow="never"
      class="kb-aside"
    >
      <div class="oa-card-header kb-aside-head">
        <span>知识分类</span>
        <el-button
          link
          type="primary"
          :icon="Plus"
          @click="openCatCreate(null)"
        >
          新建
        </el-button>
      </div>
      <el-tree
        ref="treeRef"
        :data="catTree"
        node-key="id"
        :props="{ label: 'name', children: 'children' }"
        :expand-on-click-node="false"
        highlight-current
        default-expand-all
        @node-click="onCatClick"
      >
        <template #default="{ data }">
          <span class="kb-node">
            <span class="kb-node-label">
              <el-icon><Folder /></el-icon>
              {{ data.name }}
            </span>
            <span class="kb-node-ops">
              <el-button
                link
                :icon="Plus"
                @click.stop="openCatCreate(data)"
              />
              <el-button
                link
                :icon="Edit"
                @click.stop="openCatEdit(data)"
              />
              <el-button
                link
                type="danger"
                :icon="Delete"
                @click.stop="removeCat(data)"
              />
            </span>
          </span>
        </template>
      </el-tree>
    </el-card>

    <!-- 右：文档列表 -->
    <el-card
      shadow="never"
      class="kb-main"
    >
      <div class="bar">
        <el-tag
          v-if="curCat"
          closable
          type="info"
          @close="clearCat"
        >
          分类：{{ curCat.name }}
        </el-tag>
        <el-input
          v-model="keyword"
          placeholder="标题 / 摘要"
          clearable
          style="width: 240px"
          :prefix-icon="Search"
          @keyup.enter="loadDocs"
          @clear="loadDocs"
        />
        <el-button
          type="primary"
          @click="loadDocs"
        >
          查询
        </el-button>
        <el-button
          type="success"
          :icon="Upload"
          @click="openUpload"
        >
          上传文档
        </el-button>
      </div>

      <el-table
        v-loading="loading"
        :data="docs"
        stripe
      >
        <el-table-column
          prop="title"
          label="标题"
          min-width="200"
        >
          <template #default="{ row }">
            <span class="kb-title">{{ row.title }}</span>
            <div
              v-if="row.summary"
              class="kb-summary"
            >
              {{ row.summary }}
            </div>
          </template>
        </el-table-column>
        <el-table-column
          label="分类"
          width="130"
        >
          <template #default="{ row }">
            {{ catName(row.categoryId) || '—' }}
          </template>
        </el-table-column>
        <el-table-column
          prop="uploaderName"
          label="上传人"
          width="110"
        />
        <el-table-column
          prop="createdAt"
          label="上传时间"
          width="170"
        />
        <el-table-column
          label="操作"
          width="200"
          fixed="right"
        >
          <template #default="{ row }">
            <el-button
              link
              type="primary"
              :disabled="!row.fileId"
              @click="preview(row)"
            >
              预览
            </el-button>
            <el-button
              link
              type="primary"
              :disabled="!row.fileId"
              @click="download(row)"
            >
              下载
            </el-button>
            <el-button
              link
              type="danger"
              @click="removeDoc(row)"
            >
              删除
            </el-button>
          </template>
        </el-table-column>
        <template #empty>
          <el-empty description="暂无文档" />
        </template>
      </el-table>
    </el-card>

    <!-- 分类 新建/编辑 对话框 -->
    <el-dialog
      v-model="catDlg"
      :title="catForm.id ? '编辑分类' : '新建分类'"
      width="420px"
    >
      <el-form
        label-width="80px"
        @submit.prevent
      >
        <el-form-item label="名称">
          <el-input
            v-model="catForm.name"
            placeholder="分类名称"
          />
        </el-form-item>
        <el-form-item label="上级">
          <el-tree-select
            v-model="catForm.parentId"
            :data="catTree"
            node-key="id"
            :props="{ label: 'name', children: 'children' }"
            check-strictly
            clearable
            placeholder="顶级分类"
            style="width: 100%"
          />
        </el-form-item>
        <el-form-item label="排序">
          <el-input-number
            v-model="catForm.sortNo"
            :min="0"
          />
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="catDlg = false">
          取消
        </el-button>
        <el-button
          type="primary"
          @click="saveCat"
        >
          保存
        </el-button>
      </template>
    </el-dialog>

    <!-- 上传文档 对话框 -->
    <el-dialog
      v-model="upDlg"
      title="上传文档"
      width="540px"
    >
      <el-form
        :model="upForm"
        label-width="90px"
        @submit.prevent
      >
        <el-form-item label="所属分类">
          <el-tree-select
            v-model="upForm.categoryId"
            :data="catTree"
            node-key="id"
            :props="{ label: 'name', children: 'children' }"
            check-strictly
            clearable
            placeholder="可不选"
            style="width: 100%"
          />
        </el-form-item>
        <el-form-item label="标题">
          <el-input
            v-model="upForm.title"
            placeholder="文档标题"
          />
        </el-form-item>
        <el-form-item label="摘要">
          <el-input
            v-model="upForm.summary"
            type="textarea"
            :rows="2"
            placeholder="可选"
          />
        </el-form-item>
        <el-form-item label="文件">
          <el-upload
            :auto-upload="false"
            :limit="1"
            :on-change="onFileChange"
            :on-remove="() => (pickedFile = null)"
            :file-list="fileList"
          >
            <el-button :icon="Upload">
              选择文件
            </el-button>
            <template #tip>
              <div class="el-upload__tip">
                选定后点「上传」自动先传文件再建文档
              </div>
            </template>
          </el-upload>
        </el-form-item>
        <el-form-item label="可见范围">
          <el-radio-group v-model="upForm.visibleScope">
            <el-radio value="all">
              全员可见
            </el-radio>
            <el-radio value="login">
              登录可见
            </el-radio>
          </el-radio-group>
        </el-form-item>
        <el-form-item label="下载权限">
          <el-radio-group v-model="upForm.downloadPerm">
            <el-radio value="all">
              全员可下载
            </el-radio>
            <el-radio value="login">
              登录可下载
            </el-radio>
          </el-radio-group>
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="upDlg = false">
          取消
        </el-button>
        <el-button
          type="primary"
          :loading="uploading"
          @click="submitUpload"
        >
          上传
        </el-button>
      </template>
    </el-dialog>

    <!-- 在线预览 对话框 -->
    <el-dialog
      v-model="pvDlg"
      :title="pvTitle"
      width="70%"
      top="6vh"
      @closed="cleanupPreview"
    >
      <div
        v-loading="pvLoading"
        class="kb-preview"
      >
        <img
          v-if="pvKind === 'image' && pvUrl"
          :src="pvUrl"
          class="kb-preview-img"
        >
        <iframe
          v-else-if="pvKind === 'pdf' && pvUrl"
          :src="pvUrl"
          class="kb-preview-frame"
        />
        <el-empty
          v-else
          :description="pvKind === 'unsupported' ? '该文件类型不支持在线预览，请下载查看' : '加载中…'"
        />
      </div>
    </el-dialog>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted } from 'vue'
import { ElMessage, ElMessageBox } from 'element-plus'
import { Plus, Edit, Delete, Search, Upload, Folder } from '@element-plus/icons-vue'
import { kbApi, type KbCategoryDTO, type KbDocumentDTO } from '@/api/kb'
import { fileApi } from '@/api/file'

interface CatNode extends KbCategoryDTO {
  children?: CatNode[]
}

const loading = ref(false)
const cats = ref<KbCategoryDTO[]>([])
const catTree = ref<CatNode[]>([])
const docs = ref<KbDocumentDTO[]>([])
const keyword = ref('')
const curCat = ref<KbCategoryDTO | null>(null)
const treeRef = ref()

// ── 分类树构建 ──
function buildTree(list: KbCategoryDTO[]): CatNode[] {
  const map = new Map<string, CatNode>()
  list.forEach((c) => map.set(c.id, { ...c, children: [] }))
  const roots: CatNode[] = []
  map.forEach((node) => {
    if (node.parentId && map.has(node.parentId)) {
      map.get(node.parentId)!.children!.push(node)
    } else {
      roots.push(node)
    }
  })
  return roots
}

function catName(id?: string | null): string {
  if (!id) return ''
  return cats.value.find((c) => c.id === id)?.name || ''
}

async function loadCats() {
  cats.value = await kbApi.listCategories()
  catTree.value = buildTree(cats.value)
}

// ── 文档 ──
async function loadDocs() {
  loading.value = true
  try {
    const params: { categoryId?: number; keyword?: string } = {}
    if (curCat.value) params.categoryId = Number(curCat.value.id)
    if (keyword.value.trim()) params.keyword = keyword.value.trim()
    docs.value = await kbApi.listDocuments(params)
  } finally {
    loading.value = false
  }
}

function onCatClick(data: KbCategoryDTO) {
  curCat.value = data
  loadDocs()
}
function clearCat() {
  curCat.value = null
  treeRef.value?.setCurrentKey(null)
  loadDocs()
}

async function removeDoc(row: KbDocumentDTO) {
  await ElMessageBox.confirm(`确认删除文档「${row.title}」？`, '提示', { type: 'warning' })
  await kbApi.removeDocument(row.id)
  ElMessage.success('已删除')
  loadDocs()
}

// ── 分类增删改 ──
const catDlg = ref(false)
const catForm = ref<{ id: string | null; name: string; parentId: string | null; sortNo: number }>({
  id: null,
  name: '',
  parentId: null,
  sortNo: 0,
})

function openCatCreate(parent: KbCategoryDTO | null) {
  catForm.value = { id: null, name: '', parentId: parent ? parent.id : null, sortNo: 0 }
  catDlg.value = true
}
function openCatEdit(data: KbCategoryDTO) {
  catForm.value = {
    id: data.id,
    name: data.name,
    parentId: data.parentId ?? null,
    sortNo: data.sortNo,
  }
  catDlg.value = true
}
async function saveCat() {
  if (!catForm.value.name.trim()) {
    ElMessage.warning('请填写分类名称')
    return
  }
  const req = {
    name: catForm.value.name.trim(),
    parentId: catForm.value.parentId ? Number(catForm.value.parentId) : null,
    sortNo: catForm.value.sortNo,
  }
  if (catForm.value.id) {
    await kbApi.updateCategory(catForm.value.id, req)
  } else {
    await kbApi.createCategory(req)
  }
  ElMessage.success('已保存')
  catDlg.value = false
  await loadCats()
}
async function removeCat(data: KbCategoryDTO) {
  await ElMessageBox.confirm(`确认删除分类「${data.name}」？`, '提示', { type: 'warning' })
  await kbApi.removeCategory(data.id)
  ElMessage.success('已删除')
  if (curCat.value?.id === data.id) curCat.value = null
  await loadCats()
  loadDocs()
}

// ── 上传文档 ──
const upDlg = ref(false)
const uploading = ref(false)
const pickedFile = ref<File | null>(null)
const fileList = ref<any[]>([])
const upForm = ref({
  title: '',
  categoryId: null as string | null,
  summary: '',
  visibleScope: 'all',
  downloadPerm: 'login',
})

function openUpload() {
  upForm.value = {
    title: '',
    categoryId: curCat.value ? curCat.value.id : null,
    summary: '',
    visibleScope: 'all',
    downloadPerm: 'login',
  }
  pickedFile.value = null
  fileList.value = []
  upDlg.value = true
}
function onFileChange(file: any) {
  pickedFile.value = file.raw || null
  fileList.value = [file]
  // 标题未填时用文件名兜底
  if (!upForm.value.title.trim() && file.name) {
    upForm.value.title = file.name.replace(/\.[^.]+$/, '')
  }
}

async function submitUpload() {
  if (!upForm.value.title.trim()) {
    ElMessage.warning('请填写标题')
    return
  }
  uploading.value = true
  try {
    let fileId: number | null = null
    if (pickedFile.value) {
      const up = await fileApi.upload(pickedFile.value, 'kb')
      fileId = up.id
    }
    await kbApi.createDocument({
      title: upForm.value.title.trim(),
      categoryId: upForm.value.categoryId ? Number(upForm.value.categoryId) : null,
      fileId,
      summary: upForm.value.summary.trim() || null,
      visibleScope: upForm.value.visibleScope,
      downloadPerm: upForm.value.downloadPerm,
    })
    ElMessage.success('上传成功')
    upDlg.value = false
    loadDocs()
  } finally {
    uploading.value = false
  }
}

// ── 下载 / 预览 ──
async function fetchBlob(fileId: string): Promise<{ blob: Blob; mime: string }> {
  const token = localStorage.getItem('oa.token')
  const resp = await fetch(`/api/v1/files/${fileId}/download`, {
    headers: token ? { Authorization: `Bearer ${token}` } : {},
  })
  if (!resp.ok) throw new Error('文件读取失败')
  const blob = await resp.blob()
  return { blob, mime: resp.headers.get('Content-Type') || blob.type || '' }
}

async function download(row: KbDocumentDTO) {
  if (!row.fileId) return
  // 先经 download 端点做权限/存在校验，再走带 token 的 blob 下载。
  const doc = await kbApi.download(row.id)
  await fileApi.download(Number(doc.fileId), row.title)
}

const pvDlg = ref(false)
const pvLoading = ref(false)
const pvUrl = ref('')
const pvKind = ref<'image' | 'pdf' | 'unsupported' | ''>('')
const pvTitle = ref('')

async function preview(row: KbDocumentDTO) {
  if (!row.fileId) return
  pvTitle.value = row.title
  pvKind.value = ''
  pvUrl.value = ''
  pvDlg.value = true
  pvLoading.value = true
  try {
    const doc = await kbApi.download(row.id)
    const { blob, mime } = await fetchBlob(String(doc.fileId))
    if (mime.startsWith('image/')) {
      pvKind.value = 'image'
      pvUrl.value = URL.createObjectURL(blob)
    } else if (mime.includes('pdf')) {
      pvKind.value = 'pdf'
      pvUrl.value = URL.createObjectURL(blob)
    } else {
      pvKind.value = 'unsupported'
    }
  } catch (e: any) {
    ElMessage.error(e?.message || '预览失败')
    pvKind.value = 'unsupported'
  } finally {
    pvLoading.value = false
  }
}

function cleanupPreview() {
  if (pvUrl.value) URL.revokeObjectURL(pvUrl.value)
  pvUrl.value = ''
  pvKind.value = ''
}

onMounted(async () => {
  await loadCats()
  loadDocs()
})
</script>

<style scoped lang="scss">
@use '@/styles/variables.scss' as *;

.kb-page {
  display: flex;
  gap: $sp-4;
  align-items: flex-start;
}
.kb-aside {
  width: 280px;
  flex-shrink: 0;
}
.kb-aside-head {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: $sp-3;
  font-weight: 600;
}
.kb-main {
  flex: 1;
  min-width: 0;
}
.bar {
  display: flex;
  gap: $sp-2;
  align-items: center;
  margin-bottom: $sp-3;
  flex-wrap: wrap;
}
.kb-node {
  display: flex;
  align-items: center;
  justify-content: space-between;
  width: 100%;
  padding-right: $sp-2;
}
.kb-node-label {
  display: inline-flex;
  align-items: center;
  gap: 4px;
}
.kb-node-ops {
  opacity: 0;
  transition: opacity 0.15s;
}
.kb-node:hover .kb-node-ops {
  opacity: 1;
}
.kb-title {
  font-weight: 500;
}
.kb-summary {
  color: var(--el-text-color-secondary);
  font-size: 12px;
  margin-top: 2px;
}
.kb-preview {
  min-height: 360px;
  display: flex;
  justify-content: center;
}
.kb-preview-img {
  max-width: 100%;
  max-height: 72vh;
  object-fit: contain;
}
.kb-preview-frame {
  width: 100%;
  height: 72vh;
  border: 0;
}
</style>
