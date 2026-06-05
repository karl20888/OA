<template>
  <div class="depts-page">
    <header class="page-header">
      <h2 class="page-title">
        部门管理
      </h2>
      <p class="page-subtitle">
        按公司维护部门树（W3a 已对接 Rust 后端，W3b 加拖拽移动）
      </p>
    </header>

    <div class="toolbar oa-card">
      <div class="tb-left">
        <el-select
          v-model="companyId"
          placeholder="选择公司"
          style="width: 240px"
          @change="reload"
        >
          <el-option
            v-for="c in companies"
            :key="c.id"
            :label="c.compName"
            :value="Number(c.id)"
          />
        </el-select>
        <el-button
          type="primary"
          :icon="Plus"
          :disabled="!companyId"
          @click="openCreate(null)"
        >
          新增根部门
        </el-button>
        <el-button
          :icon="Refresh"
          plain
          @click="reload"
        >
          刷新
        </el-button>
      </div>
      <div class="tb-right muted">
        共 {{ countTree(tree) }} 个部门
      </div>
    </div>

    <div
      v-loading="loading"
      class="oa-card"
    >
      <div class="tip">
        💡 <strong>提示</strong>：直接拖拽部门节点可调整父子关系（W3b 新功能）
      </div>
      <el-tree
        :data="tree"
        :props="{ label: 'deptName', children: 'children' }"
        default-expand-all
        node-key="id"
        :indent="22"
        class="dept-tree"
        draggable
        :allow-drop="allowDrop"
        @node-drop="onDrop"
      >
        <template #default="{ data }">
          <div class="tree-row">
            <div class="tr-info">
              <el-icon :size="14">
                <OfficeBuilding />
              </el-icon>
              <span class="tr-name">{{ data.deptName }}</span>
              <el-tag
                v-if="data.leaderName"
                size="small"
                type="success"
                effect="plain"
              >
                负责人：{{ data.leaderName }}
              </el-tag>
              <el-tag
                v-if="data.deptLevel >= 2"
                size="small"
                type="info"
              >
                小组
              </el-tag>
            </div>
            <div class="tr-actions">
              <el-button
                size="small"
                link
                @click.stop="openCreate(data)"
              >
                新增子部门
              </el-button>
              <el-button
                size="small"
                link
                @click.stop="openEdit(data)"
              >
                编辑
              </el-button>
              <el-button
                size="small"
                link
                type="danger"
                @click.stop="del(data)"
              >
                删除
              </el-button>
            </div>
          </div>
        </template>
      </el-tree>
      <el-empty
        v-if="!loading && tree.length === 0"
        description="该公司暂无部门"
      />
    </div>

    <el-dialog
      v-model="formOpen"
      :title="formTitle"
      width="500px"
      destroy-on-close
    >
      <el-form
        ref="formRef"
        :model="form"
        :rules="rules"
        label-width="90px"
      >
        <el-form-item label="所属公司">
          <span>{{ companyName }}</span>
        </el-form-item>
        <el-form-item label="上级部门">
          <span>{{ form.parentName || '（顶级部门）' }}</span>
        </el-form-item>
        <el-form-item
          label="部门名"
          prop="deptName"
        >
          <el-input v-model="form.deptName" />
        </el-form-item>
        <el-form-item label="负责人">
          <UserSelect
            v-model="form.leaderId"
            :initial-options="leaderInit"
            placeholder="搜索并选择负责人"
          />
        </el-form-item>
        <el-form-item label="状态">
          <el-switch
            v-model="form.status"
            :active-value="1"
            :inactive-value="0"
            active-text="启用"
            inactive-text="禁用"
          />
        </el-form-item>
        <el-form-item label="备注">
          <el-input
            v-model="form.remark"
            type="textarea"
            :rows="2"
          />
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="formOpen = false">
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
import { ref, reactive, computed, onActivated } from 'vue'
import { ElMessage, ElMessageBox, type FormInstance, type FormRules } from 'element-plus'
import { Plus, Refresh, OfficeBuilding } from '@element-plus/icons-vue'
import { orgApi, type CompanyDTO, type DeptDTO } from '@/api/org'
import UserSelect from '@/components/common/UserSelect.vue'

const loading = ref(false)
const companies = ref<CompanyDTO[]>([])
const companyId = ref<number>(0)
const tree = ref<DeptDTO[]>([])

const companyName = computed(() => companies.value.find(c => Number(c.id) === companyId.value)?.compName || '')

async function loadCompanies() {
  companies.value = await orgApi.listCompanies()
  if (!companyId.value && companies.value.length) {
    companyId.value = Number(companies.value[0].id)
  }
}

async function reload() {
  if (!companyId.value) { tree.value = []; return }
  loading.value = true
  try {
    tree.value = await orgApi.deptTree(companyId.value)
  } finally { loading.value = false }
}

function countTree(xs: DeptDTO[]): number {
  let n = 0
  const walk = (a: DeptDTO[]) => a.forEach(x => { n++; walk(x.children || []) })
  walk(xs)
  return n
}

// ── 表单 ──
const formOpen = ref(false)
const editId = ref<string>('')
const formRef = ref<FormInstance>()
const submitting = ref(false)
const form = reactive({
  parentId: null as number | null,
  parentName: '',
  deptName: '',
  leaderId: null as number | null,
  remark: '',
  status: 1,
})
const leaderInit = ref<Array<{ value: number; label: string }>>([])
const formTitle = computed(() => editId.value ? '编辑部门' : (form.parentId ? '新增子部门' : '新增根部门'))
const rules: FormRules = {
  deptName: [{ required: true, min: 1, max: 128, message: '必填', trigger: 'blur' }],
}

function openCreate(parent: DeptDTO | null) {
  editId.value = ''
  leaderInit.value = []
  Object.assign(form, {
    parentId: parent ? Number(parent.id) : null,
    parentName: parent?.deptName || '',
    deptName: '', leaderId: null, remark: '', status: 1,
  })
  formOpen.value = true
}

function openEdit(d: DeptDTO) {
  editId.value = d.id
  Object.assign(form, {
    parentId: d.parentId ? Number(d.parentId) : null,
    parentName: '',
    deptName: d.deptName,
    leaderId: d.leaderId ? Number(d.leaderId) : null,
    remark: '',
    status: d.status,
  })
  leaderInit.value = d.leaderId ? [{ value: Number(d.leaderId), label: d.leaderName || ('#' + d.leaderId) }] : []
  formOpen.value = true
}

async function submit() {
  const ok = await formRef.value?.validate().catch(() => false)
  if (!ok) return
  submitting.value = true
  try {
    if (editId.value) {
      await orgApi.updateDept(editId.value, {
        deptName: form.deptName,
        leaderId: form.leaderId ?? undefined,
        status: form.status,
        remark: form.remark || undefined,
      })
      ElMessage.success('已保存')
    } else {
      await orgApi.createDept({
        companyId: companyId.value,
        parentId: form.parentId ?? undefined,
        deptName: form.deptName,
        deptLevel: form.parentId ? 2 : 1,
        leaderId: form.leaderId ?? undefined,
        status: form.status,
        remark: form.remark || undefined,
      })
      ElMessage.success(`已创建部门 ${form.deptName}`)
    }
    formOpen.value = false
    reload()
  } finally { submitting.value = false }
}

async function del(d: DeptDTO) {
  try {
    await ElMessageBox.confirm(`确认删除部门「${d.deptName}」？此操作不可恢复`, '删除确认', { type: 'warning', confirmButtonText: '确认删除', cancelButtonText: '取消' })
  } catch { return }
  await orgApi.deleteDept(d.id)
  ElMessage.success(`已删除 ${d.deptName}`)
  reload()
}

// ── 拖拽合法性：放行 inner/prev/next，禁止拖到自己或自己的子孙下 ──
function allowDrop(draggingNode: any, dropNode: any, _type: 'prev' | 'inner' | 'next') {
  if (draggingNode.data.id === dropNode.data.id) return false
  const isDescendant = (root: DeptDTO, targetId: string): boolean => {
    if (!root.children?.length) return false
    return root.children.some(c => c.id === targetId || isDescendant(c, targetId))
  }
  if (isDescendant(draggingNode.data, dropNode.data.id)) return false
  return true
}

// ── 落点提交：drop 后 element 已把 moved 放到视觉新位置；
//    读取它"现在的下一个兄弟"作为 beforeId、它"现在的父"作为 newParentId，
//    保证后端重排结果 = 你看到的落点（所见即所得）。──
async function onDrop(draggingNode: any) {
  const movedId = draggingNode.data.id as string
  const parentNode = draggingNode.parent
  // el-tree 虚拟根 level=0；根层 → newParentId=null
  const newParentId: number | null =
    parentNode && parentNode.level >= 1 ? Number(parentNode.data.id) : null
  const sibs = (parentNode?.childNodes ?? []) as any[]
  const idx = sibs.findIndex(n => String(n.data.id) === String(movedId))
  const beforeId: number | null =
    idx >= 0 && idx < sibs.length - 1 ? Number(sibs[idx + 1].data.id) : null
  try {
    await orgApi.moveDept(movedId, { newParentId, beforeId })
    ElMessage.success(`已更新「${draggingNode.data.deptName}」的位置`)
    reload()
  } catch (_) {
    reload() // 失败复原
  }
}

onActivated(async () => {
  await loadCompanies()
  await reload()
})
</script>

<style scoped lang="scss">
@use '@/styles/variables.scss' as *;

.depts-page { display: flex; flex-direction: column; gap: $sp-5; }
.toolbar {
  display: flex; justify-content: space-between; align-items: center;
  padding: $sp-3 $sp-5;
}
.tb-left { display: flex; gap: $sp-3; align-items: center; }
.muted { color: $text-tertiary; font-size: $fs-sm; }

.tip {
  margin: $sp-3 $sp-4 0;
  padding: $sp-3 $sp-4;
  background: linear-gradient(135deg, #dbeafe 0%, #fef3c7 100%);
  border-radius: $radius-md;
  font-size: $fs-sm;
  color: $text-secondary;
  strong { color: $text-primary; }
}
.dept-tree {
  padding: $sp-3 $sp-4;
  :deep(.el-tree-node__content) {
    height: 40px;
    &:hover {
      background: $bg-hover;
      .tr-actions { opacity: 1; }
    }
  }
}
.tree-row {
  display: flex; justify-content: space-between; align-items: center;
  flex: 1; padding-right: $sp-3;
}
.tr-info {
  display: flex; align-items: center; gap: $sp-2; flex: 1;
  .tr-name { color: $text-primary; font-weight: 500; }
}
.tr-actions {
  display: flex; gap: $sp-1;
  opacity: 0;
  transition: opacity $dur-fast $ease;
}
</style>
