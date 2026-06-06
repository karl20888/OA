<template>
  <div class="roles-page">
    <header class="page-header">
      <h2 class="page-title">
        角色管理
      </h2>
      <p class="page-subtitle">
        内置 11 角色 + 自定义角色 + 数据范围（W3a 已对接；W3b 加权限点四维授权）
      </p>
    </header>

    <div class="oa-card">
      <div class="toolbar">
        <div class="tb-left">
          <el-button
            type="primary"
            :icon="Plus"
            @click="openCreate"
          >
            新增角色
          </el-button>
          <el-button
            :icon="Refresh"
            plain
            @click="reload"
          >
            刷新
          </el-button>
          <el-button
            :icon="CopyDocument"
            @click="openCopy"
          >
            复制权限
          </el-button>
          <el-button
            :disabled="!selectedRoles.length"
            @click="openBatch"
          >
            批量授权（{{ selectedRoles.length }}）
          </el-button>
        </div>
        <div class="tb-right muted">
          共 {{ roles.length }} 个角色，{{ totalUsers }} 个用户绑定
        </div>
      </div>

      <el-table
        v-loading="loading"
        :data="roles"
        stripe
        @selection-change="(v: RoleDTO[]) => (selectedRoles = v)"
      >
        <el-table-column
          type="selection"
          width="46"
          :selectable="(r: RoleDTO) => r.roleCode !== 'super_admin'"
        />
        <el-table-column
          label="角色"
          min-width="220"
        >
          <template #default="{ row }">
            <div class="cell-role">
              <el-icon
                :size="18"
                :class="['ri', `ri-${row.roleCode}`]"
              >
                <Avatar />
              </el-icon>
              <div>
                <div class="role-name">
                  {{ row.roleName }}
                  <el-tag
                    v-if="row.isBuiltin"
                    size="small"
                    type="danger"
                    effect="dark"
                  >
                    内置
                  </el-tag>
                </div>
                <div class="role-code">
                  @{{ row.roleCode }}
                </div>
              </div>
            </div>
          </template>
        </el-table-column>
        <el-table-column
          label="数据范围"
          width="180"
        >
          <template #default="{ row }">
            <el-tag
              :type="scopeTag(row.dataScope)"
              effect="plain"
            >
              <el-icon style="margin-right:4px">
                <DataAnalysis />
              </el-icon>
              {{ dataScopeText[row.dataScope] }}
            </el-tag>
          </template>
        </el-table-column>
        <el-table-column
          label="绑定用户"
          width="120"
          align="center"
        >
          <template #default="{ row }">
            <el-button
              link
              type="primary"
              :disabled="row.userCount === 0"
              @click="openUsers(row)"
            >
              <el-icon
                :size="16"
                style="margin-right:4px"
              >
                <UserFilled />
              </el-icon>
              {{ row.userCount }} 人
            </el-button>
          </template>
        </el-table-column>
        <el-table-column
          label="状态"
          width="100"
        >
          <template #default="{ row }">
            <el-tag
              :type="row.status === 1 ? 'success' : 'info'"
              effect="plain"
            >
              {{ row.status === 1 ? '启用' : '禁用' }}
            </el-tag>
          </template>
        </el-table-column>
        <el-table-column
          label="备注"
          min-width="280"
        >
          <template #default="{ row }">
            <span class="muted">{{ row.remark || '—' }}</span>
          </template>
        </el-table-column>
        <el-table-column
          label="操作"
          width="280"
          align="center"
          fixed="right"
        >
          <template #default="{ row }">
            <el-button
              size="small"
              link
              :disabled="row.roleCode === 'super_admin'"
              @click="openGrant(row)"
            >
              分配权限
            </el-button>
            <el-button
              size="small"
              link
              :disabled="row.isBuiltin"
              @click="openEdit(row)"
            >
              编辑
            </el-button>
            <el-button
              size="small"
              link
              type="danger"
              :disabled="row.isBuiltin || row.userCount > 0"
              @click="del(row)"
            >
              删除
            </el-button>
          </template>
        </el-table-column>
      </el-table>
    </div>

    <!-- 分配权限 弹窗 -->
    <el-dialog
      v-model="grantOpen"
      :title="`分配权限：${grantRole?.roleName || ''}`"
      width="640px"
      destroy-on-close
    >
      <div class="grant-meta">
        <el-tag type="info">
          {{ grantRole?.roleCode }}
        </el-tag>
        <span class="muted">勾选下列权限点；菜单 + 按钮 + 接口 + 数据 四维统一配置</span>
      </div>
      <el-tree
        ref="permTreeRef"
        :data="permTree"
        :props="{ label: 'permName', children: 'children' }"
        node-key="permCode"
        show-checkbox
        check-strictly
        default-expand-all
        :default-checked-keys="grantedCodes"
        class="grant-tree"
      >
        <template #default="{ data }">
          <span class="perm-node">
            <el-tag
              size="small"
              :type="permTagType(data.permType)"
              effect="plain"
              class="perm-type"
            >
              {{ permTypeText[data.permType] }}
            </el-tag>
            {{ data.permName }}
            <code class="perm-code">{{ data.permCode }}</code>
          </span>
        </template>
      </el-tree>
      <template #footer>
        <el-button @click="grantOpen = false">
          取消
        </el-button>
        <el-button
          type="primary"
          :loading="grantSubmitting"
          @click="submitGrant"
        >
          保存
        </el-button>
      </template>
    </el-dialog>

    <!-- 绑定用户 明细 -->
    <el-dialog
      v-model="usersOpen"
      :title="`绑定用户：${usersRole?.roleName || ''}`"
      width="640px"
      destroy-on-close
    >
      <div class="grant-meta">
        <el-tag type="info">
          {{ usersRole?.roleCode }}
        </el-tag>
        <span class="muted">共 {{ usersList.length }} 个用户绑定该角色</span>
      </div>
      <el-table
        v-loading="usersLoading"
        :data="usersList"
        stripe
        max-height="420"
      >
        <el-table-column
          label="用户名"
          prop="username"
          min-width="140"
        />
        <el-table-column
          label="姓名"
          min-width="140"
        >
          <template #default="{ row }">
            {{ row.realName || row.nickname || '—' }}
          </template>
        </el-table-column>
        <el-table-column
          label="部门"
          min-width="160"
        >
          <template #default="{ row }">
            <span class="muted">{{ row.deptName || '—' }}</span>
          </template>
        </el-table-column>
        <el-table-column
          label="状态"
          width="100"
          align="center"
        >
          <template #default="{ row }">
            <el-tag
              :type="userStatusTag(row.status)"
              effect="plain"
              size="small"
            >
              {{ userStatusText[row.status] || '未知' }}
            </el-tag>
          </template>
        </el-table-column>
        <template #empty>
          <span class="muted">暂无用户绑定</span>
        </template>
      </el-table>
      <template #footer>
        <el-button
          type="primary"
          @click="usersOpen = false"
        >
          关闭
        </el-button>
      </template>
    </el-dialog>

    <el-dialog
      v-model="formOpen"
      :title="editId ? '编辑角色' : '新增角色'"
      width="520px"
      destroy-on-close
    >
      <el-form
        ref="formRef"
        :model="form"
        :rules="rules"
        label-width="92px"
      >
        <el-form-item
          label="角色名称"
          prop="roleName"
        >
          <el-input v-model="form.roleName" />
        </el-form-item>
        <el-form-item label="数据范围">
          <el-select
            v-model="form.dataScope"
            style="width:100%"
          >
            <el-option
              v-for="(t, k) in dataScopeText"
              :key="k"
              :label="t"
              :value="Number(k)"
            />
          </el-select>
        </el-form-item>
        <el-form-item label="备注">
          <el-input
            v-model="form.remark"
            type="textarea"
            :rows="3"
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

    <!-- 复制权限包 弹窗 -->
    <el-dialog
      v-model="copyOpen"
      title="复制权限包"
      width="520px"
      destroy-on-close
    >
      <el-form label-width="92px">
        <el-form-item label="源角色">
          <el-select
            v-model="copyFrom"
            placeholder="源角色"
            style="width:100%"
          >
            <el-option
              v-for="r in roles"
              :key="r.id"
              :value="Number(r.id)"
              :label="r.roleName"
            />
          </el-select>
        </el-form-item>
        <el-form-item label="复制到">
          <el-select
            v-model="copyTo"
            multiple
            placeholder="复制到（可多选）"
            style="width:100%"
          >
            <el-option
              v-for="r in roles.filter(x => Number(x.id) !== copyFrom && x.roleCode !== 'super_admin')"
              :key="r.id"
              :value="Number(r.id)"
              :label="r.roleName"
            />
          </el-select>
        </el-form-item>
        <div class="muted">
          将把源角色的全部权限点覆盖复制到所选目标角色。
        </div>
      </el-form>
      <template #footer>
        <el-button @click="copyOpen = false">
          取消
        </el-button>
        <el-button
          type="primary"
          :loading="copySubmitting"
          :disabled="!copyFrom || !copyTo.length"
          @click="submitCopy"
        >
          确定
        </el-button>
      </template>
    </el-dialog>

    <!-- 批量授权 弹窗 -->
    <el-dialog
      v-model="batchOpen"
      :title="`批量授权（${selectedRoles.length} 个角色）`"
      width="640px"
      destroy-on-close
    >
      <div class="grant-meta">
        <span class="muted">勾选下列权限点，将统一授予所选 {{ selectedRoles.length }} 个角色（覆盖式）</span>
      </div>
      <el-tree
        ref="batchTreeRef"
        :data="permTree"
        :props="{ label: 'permName', children: 'children' }"
        node-key="permCode"
        show-checkbox
        check-strictly
        default-expand-all
        class="grant-tree"
      >
        <template #default="{ data }">
          <span class="perm-node">
            <el-tag
              size="small"
              :type="permTagType(data.permType)"
              effect="plain"
              class="perm-type"
            >
              {{ permTypeText[data.permType] }}
            </el-tag>
            {{ data.permName }}
            <code class="perm-code">{{ data.permCode }}</code>
          </span>
        </template>
      </el-tree>
      <template #footer>
        <el-button @click="batchOpen = false">
          取消
        </el-button>
        <el-button
          type="primary"
          :loading="batchSubmitting"
          @click="submitBatch"
        >
          确定
        </el-button>
      </template>
    </el-dialog>
  </div>
</template>

<script setup lang="ts">
import { ref, reactive, computed, onActivated } from 'vue'
import { ElMessage, ElMessageBox, type FormInstance, type FormRules } from 'element-plus'
import { Plus, Refresh, Avatar, UserFilled, DataAnalysis, CopyDocument } from '@element-plus/icons-vue'
import { orgApi, dataScopeText, permTypeText, type RoleDTO, type PermissionDTO, type RoleUserDTO } from '@/api/org'

const loading = ref(false)
const roles = ref<RoleDTO[]>([])
const totalUsers = computed(() => roles.value.reduce((s, r) => s + r.userCount, 0))

function scopeTag(s: number) {
  if (s === 5) return 'danger'
  if (s === 4) return 'warning'
  if (s === 3) return 'success'
  if (s === 2) return 'primary'
  return 'info'
}

async function reload() {
  loading.value = true
  try { roles.value = await orgApi.listRoles() } finally { loading.value = false }
}

const formOpen = ref(false)
const editId = ref<string>('')
const formRef = ref<FormInstance>()
const submitting = ref(false)
const form = reactive({ roleName: '', dataScope: 1, remark: '' })
const rules: FormRules = {
  roleName: [{ required: true, min: 1, max: 128, message: '必填', trigger: 'blur' }],
}
function clear() { Object.assign(form, { roleName: '', dataScope: 1, remark: '' }) }
function openCreate() { editId.value = ''; clear(); formOpen.value = true }
function openEdit(r: RoleDTO) {
  editId.value = r.id
  Object.assign(form, {
    roleName: r.roleName, dataScope: r.dataScope, remark: r.remark || '',
  })
  formOpen.value = true
}
async function submit() {
  const ok = await formRef.value?.validate().catch(() => false)
  if (!ok) return
  submitting.value = true
  try {
    if (editId.value) {
      await orgApi.updateRole(editId.value, {
        roleName: form.roleName, dataScope: form.dataScope, remark: form.remark,
      })
      ElMessage.success('已保存')
    } else {
      await orgApi.createRole({ ...form })
      ElMessage.success(`已创建角色 ${form.roleName}`)
    }
    formOpen.value = false
    reload()
  } finally { submitting.value = false }
}
async function del(r: RoleDTO) {
  try {
    await ElMessageBox.confirm(`确认删除角色「${r.roleName}」？此操作不可恢复`, '删除确认', { type: 'warning', confirmButtonText: '确认删除', cancelButtonText: '取消' })
  } catch { return }
  await orgApi.deleteRole(r.id)
  ElMessage.success(`已删除 ${r.roleName}`)
  reload()
}

// ── 绑定用户明细 ──
const usersOpen = ref(false)
const usersRole = ref<RoleDTO | null>(null)
const usersList = ref<RoleUserDTO[]>([])
const usersLoading = ref(false)
const userStatusText: Record<number, string> = { 0: '禁用', 1: '启用', 2: '离职' }
function userStatusTag(s: number) {
  return s === 1 ? 'success' : s === 2 ? 'warning' : 'info'
}
async function openUsers(r: RoleDTO) {
  usersRole.value = r
  usersList.value = []
  usersOpen.value = true
  usersLoading.value = true
  try { usersList.value = await orgApi.roleUsers(r.id) } finally { usersLoading.value = false }
}

// ── 权限分配 ──
const grantOpen = ref(false)
const grantRole = ref<RoleDTO | null>(null)
const grantedCodes = ref<string[]>([])
const permTree = ref<PermissionDTO[]>([])
const permTreeRef = ref<any>(null)
const grantSubmitting = ref(false)

function permTagType(t: number) {
  return t === 1 ? 'primary' : t === 2 ? 'success' : t === 3 ? 'warning' : 'danger'
}

async function openGrant(r: RoleDTO) {
  grantRole.value = r
  if (permTree.value.length === 0) permTree.value = await orgApi.permissionTree()
  grantedCodes.value = await orgApi.rolePerms(r.id)
  grantOpen.value = true
}

async function submitGrant() {
  if (!grantRole.value) return
  // 取勾选 + 半勾选（父节点）
  const checked: string[] = permTreeRef.value?.getCheckedKeys() || []
  grantSubmitting.value = true
  try {
    await orgApi.grantRole(grantRole.value.id, checked)
    ElMessage.success(`已为角色 ${grantRole.value.roleName} 分配 ${checked.length} 个权限点`)
    grantOpen.value = false
  } finally {
    grantSubmitting.value = false
  }
}

// ── 权限包复制 ──
const copyOpen = ref(false)
const copyFrom = ref<number>()
const copyTo = ref<number[]>([])
const copySubmitting = ref(false)
function openCopy() {
  copyFrom.value = undefined
  copyTo.value = []
  copyOpen.value = true
}
async function submitCopy() {
  const from = copyFrom.value
  if (!from || !copyTo.value.length) return
  copySubmitting.value = true
  try {
    await orgApi.copyRolePerms(from, copyTo.value)
    ElMessage.success(`已复制权限到 ${copyTo.value.length} 个角色`)
    copyOpen.value = false
  } finally {
    copySubmitting.value = false
  }
}

// ── 批量授权 ──
const batchOpen = ref(false)
const selectedRoles = ref<RoleDTO[]>([])
const batchTreeRef = ref<any>(null)
const batchSubmitting = ref(false)
async function openBatch() {
  if (!selectedRoles.value.length) return
  if (permTree.value.length === 0) permTree.value = await orgApi.permissionTree()
  batchOpen.value = true
}
async function submitBatch() {
  const codes: string[] = batchTreeRef.value?.getCheckedKeys() || []
  batchSubmitting.value = true
  try {
    await orgApi.batchGrant(selectedRoles.value.map(r => Number(r.id)), codes)
    ElMessage.success(`已为 ${selectedRoles.value.length} 个角色批量授予 ${codes.length} 个权限点`)
    batchOpen.value = false
  } finally {
    batchSubmitting.value = false
  }
}

onActivated(reload)
</script>

<style scoped lang="scss">
@use '@/styles/variables.scss' as *;

.roles-page { display: flex; flex-direction: column; gap: $sp-5; }
.toolbar {
  display: flex; justify-content: space-between; align-items: center;
  padding: $sp-3 $sp-5;
  border-bottom: 1px solid $border-light;
}
.tb-left, .tb-right { display: flex; gap: $sp-2; align-items: center; }
.muted { color: $text-tertiary; font-size: $fs-sm; }

.cell-role {
  display: flex; gap: $sp-3; align-items: center;
  .ri {
    width: 32px; height: 32px;
    border-radius: $radius-md;
    display: grid; place-items: center;
    background: $bg-active; color: $text-secondary;
  }
  .ri-super_admin { background: linear-gradient(135deg,#ef4444,#dc2626); color: #fff; }
  .ri-org_admin   { background: linear-gradient(135deg,#2563eb,#1e40af); color: #fff; }
  .ri-flow_admin  { background: linear-gradient(135deg,#8b5cf6,#7c3aed); color: #fff; }
  .ri-system_admin{ background: linear-gradient(135deg,#06b6d4,#0891b2); color: #fff; }
  .ri-manager     { background: linear-gradient(135deg,#10b981,#059669); color: #fff; }
  .ri-hr          { background: linear-gradient(135deg,#f59e0b,#d97706); color: #fff; }
  .ri-finance     { background: linear-gradient(135deg,#a855f7,#9333ea); color: #fff; }
  .ri-admin_clerk { background: linear-gradient(135deg,#0ea5e9,#0284c7); color: #fff; }
  .ri-legal       { background: linear-gradient(135deg,#64748b,#475569); color: #fff; }
  .ri-auditor     { background: linear-gradient(135deg,#e11d48,#be123c); color: #fff; }
  .ri-employee    { background: $bg-active; color: $text-secondary; }
  .role-name { font-weight: 500; color: $text-primary; display: flex; gap: 6px; align-items: center; }
  .role-code { font-size: $fs-xs; color: $text-tertiary; font-family: 'JetBrains Mono', ui-monospace, monospace; }
}

.grant-meta {
  display: flex; align-items: center; gap: $sp-3;
  margin-bottom: $sp-3;
  font-size: $fs-sm;
}
.grant-tree {
  max-height: 520px;
  overflow-y: auto;
  border: 1px solid $border-light;
  border-radius: $radius-md;
  padding: $sp-2;
  :deep(.el-tree-node__content) { height: 32px; }
}
.perm-node {
  display: inline-flex; align-items: center; gap: $sp-2;
  .perm-type { font-size: 10px; padding: 0 5px; height: 18px; line-height: 16px; }
  .perm-code {
    margin-left: $sp-2;
    font-family: 'JetBrains Mono', ui-monospace, monospace;
    font-size: $fs-xs;
    color: $text-tertiary;
  }
}
</style>
