<template>
  <div class="users-page">
    <header class="page-header">
      <h2 class="page-title">
        用户管理
      </h2>
      <p class="page-subtitle">
        真实账号 / 角色 / 部门 CRUD（v0.2 已对接 Rust 后端 + 操作审计自动留痕）
      </p>
    </header>

    <div class="layout">
      <!-- 左：部门树（v0.3 接真） -->
      <aside class="oa-card dept-aside">
        <div class="oa-card-header">
          <div class="title">
            部门
          </div>
        </div>
        <div style="padding: 8px 12px">
          <el-input
            v-model="treeKw"
            placeholder="搜索部门"
            size="small"
            :prefix-icon="Search"
            clearable
          />
        </div>
        <el-tree
          ref="treeRef"
          :data="deptTree"
          :props="{ label: 'name', children: 'children' }"
          :default-expand-all="true"
          highlight-current
          :filter-node-method="(v: string, d: any) => !v || d.name.includes(v)"
          node-key="id"
        />
      </aside>

      <!-- 右：用户列表 -->
      <section class="user-main">
        <div class="oa-card filter">
          <el-form
            inline
            size="default"
            :model="filter"
          >
            <el-form-item label="关键词">
              <el-input
                v-model="filter.keyword"
                placeholder="姓名 / 用户名 / 手机"
                clearable
                style="width: 200px"
                @keyup.enter="reload"
              />
            </el-form-item>
            <el-form-item label="状态">
              <el-select
                v-model="filter.status"
                placeholder="全部"
                clearable
                style="width: 120px"
              >
                <el-option
                  label="启用"
                  :value="1"
                />
                <el-option
                  label="禁用"
                  :value="0"
                />
                <el-option
                  label="离职"
                  :value="2"
                />
              </el-select>
            </el-form-item>
            <el-form-item>
              <el-button
                type="primary"
                :icon="Search"
                @click="reload"
              >
                查询
              </el-button>
              <el-button
                :icon="Refresh"
                @click="resetFilter"
              >
                重置
              </el-button>
            </el-form-item>
          </el-form>
        </div>

        <div class="oa-card">
          <div class="toolbar">
            <div class="tb-left">
              <el-button
                v-if="auth.hasPerm('org.user.create')"
                type="primary"
                :icon="Plus"
                @click="openCreate"
              >
                新增用户
              </el-button>
              <el-button
                :icon="Upload"
                plain
                disabled
              >
                批量导入
              </el-button>
              <el-button
                :icon="Download"
                plain
                disabled
              >
                导出
              </el-button>
            </div>
            <div class="tb-right muted">
              共 {{ page.total }} 名用户
            </div>
          </div>

          <el-table
            v-loading="loading"
            :data="rows"
            stripe
          >
            <el-table-column
              type="selection"
              width="48"
            />
            <el-table-column
              label="员工"
              min-width="220"
            >
              <template #default="{ row }">
                <div class="cell-user">
                  <el-avatar
                    :size="36"
                    class="avatar"
                  >
                    {{ row.nickname[0] }}
                  </el-avatar>
                  <div>
                    <div class="cu-name">
                      {{ row.nickname }}
                      <el-tag
                        v-if="row.isAdmin"
                        size="small"
                        type="danger"
                        effect="dark"
                      >
                        超管
                      </el-tag>
                    </div>
                    <div class="cu-username">
                      @{{ row.username }}<span v-if="row.empNo"> · {{ row.empNo }}</span>
                    </div>
                  </div>
                </div>
              </template>
            </el-table-column>
            <el-table-column
              label="部门 / 岗位"
              min-width="200"
            >
              <template #default="{ row }">
                <div>{{ row.deptName || '—' }}</div>
                <div class="muted">
                  {{ row.positionName || '—' }}
                </div>
              </template>
            </el-table-column>
            <el-table-column
              label="联系方式"
              width="220"
            >
              <template #default="{ row }">
                <div v-if="row.mobile">
                  <el-icon><Phone /></el-icon> {{ row.mobile }}
                </div>
                <div class="muted">
                  {{ row.email || '—' }}
                </div>
              </template>
            </el-table-column>
            <el-table-column
              label="角色"
              width="200"
            >
              <template #default="{ row }">
                <el-tag
                  v-for="r in row.roles"
                  :key="r"
                  size="small"
                  effect="plain"
                  style="margin: 2px 4px 2px 0"
                >
                  {{ roleLabel(r) }}
                </el-tag>
                <span
                  v-if="!row.roles.length"
                  class="muted"
                >—</span>
              </template>
            </el-table-column>
            <el-table-column
              label="状态"
              width="100"
            >
              <template #default="{ row }">
                <el-tag
                  :type="statusTag(row.status)"
                  effect="plain"
                >
                  {{ statusText(row.status) }}
                </el-tag>
              </template>
            </el-table-column>
            <el-table-column
              label="最近登录"
              width="180"
            >
              <template #default="{ row }">
                <div>{{ row.lastLoginAt || '—' }}</div>
                <div class="muted">
                  {{ row.lastLoginIp || '' }}
                </div>
              </template>
            </el-table-column>
            <el-table-column
              label="操作"
              width="320"
              fixed="right"
              align="center"
            >
              <template #default="{ row }">
                <el-button
                  v-if="auth.hasPerm('org.user.update')"
                  size="small"
                  link
                  @click="openEdit(row)"
                >
                  编辑
                </el-button>
                <el-button
                  v-if="auth.hasPerm('org.user.reset_pwd')"
                  size="small"
                  link
                  @click="openReset(row)"
                >
                  重置密码
                </el-button>
                <el-button
                  v-if="auth.hasPerm('org.user.update')"
                  size="small"
                  link
                  @click="openTransfer(row)"
                >
                  调动
                </el-button>
                <template v-if="auth.hasPerm('org.user.enable')">
                  <el-button
                    v-if="row.status === 1"
                    size="small"
                    link
                    @click="toggleStatus(row, 'disable')"
                  >
                    禁用
                  </el-button>
                  <el-button
                    v-else
                    size="small"
                    link
                    @click="toggleStatus(row, 'enable')"
                  >
                    启用
                  </el-button>
                </template>
                <el-button
                  v-if="auth.hasPerm('org.user.delete')"
                  size="small"
                  link
                  type="danger"
                  :disabled="row.isAdmin"
                  @click="del(row)"
                >
                  注销
                </el-button>
              </template>
            </el-table-column>
          </el-table>

          <div class="pagination">
            <el-pagination
              v-model:current-page="page.current"
              v-model:page-size="page.size"
              background
              layout="total, sizes, prev, pager, next, jumper"
              :total="page.total"
              :page-sizes="[10, 20, 50, 100]"
              @current-change="reload"
              @size-change="reload"
            />
          </div>
        </div>
      </section>
    </div>

    <!-- 新增 / 编辑 弹窗 -->
    <el-dialog
      v-model="formOpen"
      :title="formMode === 'create' ? '新增用户' : '编辑用户'"
      width="560px"
      destroy-on-close
    >
      <el-form
        ref="formRef"
        :model="form"
        :rules="formRules"
        label-width="84px"
        label-position="right"
      >
        <el-form-item
          v-if="formMode === 'create'"
          label="用户名"
          prop="username"
        >
          <el-input
            v-model="form.username"
            placeholder="登录用户名 2-64 位"
          />
        </el-form-item>
        <el-form-item
          v-if="formMode === 'create'"
          label="密码"
          prop="password"
        >
          <el-input
            v-model="form.password"
            type="password"
            show-password
            :placeholder="pwdPlaceholder"
          />
        </el-form-item>
        <el-form-item
          label="昵称"
          prop="nickname"
        >
          <el-input v-model="form.nickname" />
        </el-form-item>
        <el-form-item label="真实姓名">
          <el-input v-model="form.realName" />
        </el-form-item>
        <el-form-item
          label="手机"
          prop="mobile"
        >
          <el-input
            v-model="form.mobile"
            placeholder="11 位手机号"
          />
        </el-form-item>
        <el-form-item
          label="邮箱"
          prop="email"
        >
          <el-input v-model="form.email" />
        </el-form-item>
        <el-form-item label="部门">
          <OrgTreeSelect v-model="form.deptId" />
        </el-form-item>
        <el-form-item label="岗位">
          <el-select
            v-model="form.positionIds"
            multiple
            filterable
            collapse-tags
            placeholder="可多岗（可选）"
            style="width: 100%"
          >
            <el-option
              v-for="p in positionOpts"
              :key="p.id"
              :label="p.posName"
              :value="Number(p.id)"
            />
          </el-select>
        </el-form-item>
        <el-form-item label="账号有效期">
          <el-date-picker
            v-model="form.expireDate"
            type="date"
            value-format="YYYY-MM-DD"
            placeholder="留空=永久"
            clearable
            style="width: 100%"
          />
        </el-form-item>
        <el-form-item label="角色">
          <el-select
            v-model="form.roleCodes"
            multiple
            collapse-tags
            placeholder="可多选"
            style="width: 100%"
          >
            <el-option
              v-for="r in roleOptions"
              :key="r.roleCode"
              :label="r.roleName"
              :value="r.roleCode"
            />
          </el-select>
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="formOpen = false">
          取消
        </el-button>
        <el-button
          type="primary"
          :loading="formSubmitting"
          @click="submitForm"
        >
          保存
        </el-button>
      </template>
    </el-dialog>

    <!-- 重置密码 弹窗 -->
    <el-dialog
      v-model="resetOpen"
      title="重置密码"
      width="420px"
      destroy-on-close
    >
      <el-form
        ref="resetFormRef"
        :model="resetForm"
        :rules="resetRules"
        label-width="84px"
      >
        <el-form-item label="用户">
          <span style="font-weight:500">{{ resetForm.nickname }} (@{{ resetForm.username }})</span>
        </el-form-item>
        <el-form-item
          label="新密码"
          prop="newPassword"
        >
          <el-input
            v-model="resetForm.newPassword"
            type="password"
            show-password
            :placeholder="pwdPlaceholder"
          />
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="resetOpen = false">
          取消
        </el-button>
        <el-button
          type="primary"
          :loading="resetSubmitting"
          @click="submitReset"
        >
          确认重置
        </el-button>
      </template>
    </el-dialog>

    <!-- 人员调动 弹窗（P2-B / item7） -->
    <el-dialog
      v-model="transferOpen"
      title="人员调动"
      width="460px"
      destroy-on-close
    >
      <el-form
        ref="transferFormRef"
        :model="transferForm"
        :rules="transferRules"
        label-width="84px"
      >
        <el-form-item label="用户">
          <span style="font-weight:500">{{ transferForm.nickname }} (@{{ transferForm.username }})</span>
        </el-form-item>
        <el-form-item label="当前部门">
          <span>{{ transferForm.fromDeptName || '—' }}</span>
        </el-form-item>
        <el-form-item
          label="目标部门"
          prop="toDeptId"
        >
          <OrgTreeSelect
            v-model="transferForm.toDeptId"
            placeholder="选择调入部门"
          />
        </el-form-item>
        <el-form-item label="调动原因">
          <el-input
            v-model="transferForm.reason"
            type="textarea"
            :rows="3"
            maxlength="200"
            show-word-limit
            placeholder="可选，记录调动原因"
          />
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="transferOpen = false">
          取消
        </el-button>
        <el-button
          type="primary"
          :loading="transferSubmitting"
          @click="submitTransfer"
        >
          确认调动
        </el-button>
      </template>
    </el-dialog>
  </div>
</template>

<script setup lang="ts">
import { reactive, ref, onActivated, watch } from 'vue'
import { ElMessage, ElMessageBox, type FormInstance, type FormRules } from 'element-plus'
import { Search, Refresh, Plus, Upload, Download, Phone } from '@element-plus/icons-vue'
import { userApi, type UserDTO } from '@/api/users'
import { orgApi, type DeptDTO, type RoleDTO, type PositionDTO } from '@/api/org'
import { useAuthStore } from '@/stores/auth'
import { usePasswordPolicy } from '@/composables/usePasswordPolicy'
import OrgTreeSelect from '@/components/common/OrgTreeSelect.vue'

const auth = useAuthStore()
// 密码策略（与系统设置 sys.password.* 对齐）：新建 / 重置密码框共用动态 placeholder 与校验
const { loadPolicy: loadPwdPolicy, validator: pwdValidator, placeholder: pwdPlaceholder } = usePasswordPolicy()
const treeKw = ref('')
const treeRef = ref<any>(null)
watch(treeKw, v => treeRef.value?.filter(v))

// ── 部门树 + 角色：从后端动态加载 ──
interface DeptNode {
  id: number
  name: string
  children?: DeptNode[]
}
const deptTree = ref<DeptNode[]>([{ id: 0, name: '天行集团（全部）', children: [] }])
const roleOptions = ref<RoleDTO[]>([])
const positionOpts = ref<PositionDTO[]>([])

function deptToNode(d: DeptDTO): DeptNode {
  return {
    id: Number(d.id),
    name: d.deptName,
    children: (d.children || []).map(deptToNode),
  }
}

async function loadOrgRefs() {
  const [tree, roles, positions] = await Promise.all([
    orgApi.deptTree(1),
    orgApi.listRoles(),
    orgApi.listPositions(),
  ])
  deptTree.value = [{ id: 0, name: '天行集团（全部）', children: tree.map(deptToNode) }]
  roleOptions.value = roles
  positionOpts.value = positions
}

function roleLabel(code: string) {
  return roleOptions.value.find(r => r.roleCode === code)?.roleName || code
}

const filter = reactive<{ keyword: string; status: number | undefined }>({ keyword: '', status: undefined })
const page = reactive({ current: 1, size: 20, total: 0 })
const rows = ref<UserDTO[]>([])
const loading = ref(false)

async function reload() {
  loading.value = true
  try {
    const res = await userApi.list({
      keyword: filter.keyword || undefined,
      status: filter.status,
      pageNo: page.current,
      pageSize: page.size,
    })
    rows.value = res.records
    page.total = res.total
  } finally {
    loading.value = false
  }
}

function resetFilter() {
  filter.keyword = ''
  filter.status = undefined
  page.current = 1
  reload()
}

function statusTag(s: number) {
  return s === 1 ? 'success' : s === 0 ? 'info' : 'danger'
}
function statusText(s: number) {
  return s === 1 ? '启用' : s === 0 ? '禁用' : '离职'
}

// ── 新增 / 编辑 ──
const formOpen = ref(false)
const formMode = ref<'create' | 'edit'>('create')
const formRef = ref<FormInstance>()
const formSubmitting = ref(false)
const editingId = ref<string>('')
const form = reactive({
  username: '', password: '', nickname: '',
  realName: '', mobile: '', email: '',
  deptId: null as string | null,
  positionIds: [] as number[],
  expireDate: '',
  roleCodes: [] as string[],
})
const formRules: FormRules = {
  username: [{ required: true, min: 2, max: 64, message: '2-64 位', trigger: 'blur' }],
  password: [{ required: true, validator: pwdValidator, trigger: 'blur' }],
  nickname: [{ required: true, min: 1, max: 64, message: '必填', trigger: 'blur' }],
  mobile: [
    {
      // 空 或 含脱敏掩码 '*' 时跳过校验，否则必须是 11 位手机号。
      validator: (_rule, value: string, callback: (err?: Error) => void) => {
        if (!value || value.includes('*') || /^1[3-9]\d{9}$/.test(value)) callback()
        else callback(new Error('请输入 11 位手机号'))
      },
      trigger: 'blur',
    },
  ],
  email: [{ type: 'email', message: '邮箱格式不正确', trigger: 'blur' }],
}

function clearForm() {
  Object.assign(form, {
    username: '', password: '', nickname: '',
    realName: '', mobile: '', email: '',
    deptId: null,
    positionIds: [],
    expireDate: '',
    roleCodes: [],
  })
}

function openCreate() {
  formMode.value = 'create'
  editingId.value = ''
  clearForm()
  loadPwdPolicy()
  formOpen.value = true
}

function openEdit(row: UserDTO) {
  formMode.value = 'edit'
  editingId.value = row.id
  Object.assign(form, {
    username: row.username,
    password: '',
    nickname: row.nickname,
    realName: row.realName || '',
    mobile: row.mobile || '',
    email: row.email || '',
    deptId: row.deptId || null,
    positionIds: (row.positionIds || []).map(Number),
    expireDate: row.expireDate || '',
    roleCodes: [...row.roles],
  })
  formOpen.value = true
}

async function submitForm() {
  const ok = await formRef.value?.validate().catch(() => false)
  if (!ok) return
  formSubmitting.value = true
  try {
    if (formMode.value === 'create') {
      await userApi.create({
        username: form.username,
        password: form.password,
        nickname: form.nickname,
        realName: form.realName || undefined,
        mobile: form.mobile || undefined,
        email: form.email || undefined,
        deptId: form.deptId ? Number(form.deptId) : undefined,
        positionIds: form.positionIds,
        expireDate: form.expireDate || '',
        roleCodes: form.roleCodes,
      })
      ElMessage.success(`已创建用户 ${form.username}`)
    } else {
      await userApi.update(editingId.value, {
        nickname: form.nickname,
        realName: form.realName || undefined,
        mobile: form.mobile || undefined,
        email: form.email || undefined,
        deptId: form.deptId ? Number(form.deptId) : undefined,
        positionIds: form.positionIds,
        expireDate: form.expireDate || '',
        roleCodes: form.roleCodes,
      })
      ElMessage.success('已保存修改')
    }
    formOpen.value = false
    reload()
  } finally {
    formSubmitting.value = false
  }
}

// ── 重置密码 ──
const resetOpen = ref(false)
const resetFormRef = ref<FormInstance>()
const resetSubmitting = ref(false)
const resetForm_ = reactive({ id: '', username: '', nickname: '', newPassword: '' })
const resetForm = resetForm_
const resetRules: FormRules = {
  newPassword: [{ required: true, validator: pwdValidator, trigger: 'blur' }],
}

function openReset(row: UserDTO) {
  resetForm.id = row.id
  resetForm.username = row.username
  resetForm.nickname = row.nickname
  resetForm.newPassword = ''
  loadPwdPolicy()
  resetOpen.value = true
}

async function submitReset() {
  const ok = await resetFormRef.value?.validate().catch(() => false)
  if (!ok) return
  resetSubmitting.value = true
  try {
    await userApi.resetPassword(resetForm.id, resetForm.newPassword)
    ElMessage.success(`已为 ${resetForm.username} 重置密码`)
    resetOpen.value = false
  } finally {
    resetSubmitting.value = false
  }
}

// ── 人员调动（P2-B / item7）──
const transferOpen = ref(false)
const transferFormRef = ref<FormInstance>()
const transferSubmitting = ref(false)
const transferForm = reactive({
  id: '',
  username: '',
  nickname: '',
  fromDeptName: '',
  toDeptId: null as string | null,
  reason: '',
})
const transferRules: FormRules = {
  toDeptId: [{ required: true, message: '请选择目标部门', trigger: 'change' }],
}

function openTransfer(row: UserDTO) {
  transferForm.id = row.id
  transferForm.username = row.username
  transferForm.nickname = row.nickname
  transferForm.fromDeptName = row.deptName || ''
  transferForm.toDeptId = null
  transferForm.reason = ''
  transferOpen.value = true
}

async function submitTransfer() {
  const ok = await transferFormRef.value?.validate().catch(() => false)
  if (!ok || !transferForm.toDeptId) return
  transferSubmitting.value = true
  try {
    await orgApi.transferUser(transferForm.id, Number(transferForm.toDeptId), transferForm.reason || null)
    ElMessage.success(`已调动 ${transferForm.nickname}`)
    transferOpen.value = false
    reload()
  } finally {
    transferSubmitting.value = false
  }
}

// ── 启用 / 禁用 / 注销 ──
async function toggleStatus(row: UserDTO, kind: 'enable' | 'disable') {
  if (kind === 'enable') await userApi.enable(row.id)
  else await userApi.disable(row.id)
  ElMessage.success(kind === 'enable' ? '已启用' : '已禁用')
  reload()
}

async function del(row: UserDTO) {
  await ElMessageBox.confirm(
    `确认注销用户「${row.nickname}」？此操作不可撤销。`,
    '注销用户',
    { type: 'warning', confirmButtonText: '确认注销', cancelButtonText: '取消' },
  ).catch(() => 'cancel').then(async (r) => {
    if (r === 'cancel') return
    await userApi.remove(row.id)
    ElMessage.success(`已注销 ${row.nickname}`)
    reload()
  })
}

onActivated(async () => {
  await loadOrgRefs()
  await reload()
})
</script>

<style scoped lang="scss">
@use '@/styles/variables.scss' as *;

.users-page { display: flex; flex-direction: column; gap: $sp-5; }
.layout { display: grid; grid-template-columns: 240px 1fr; gap: $sp-4; }
.dept-aside {
  padding-bottom: $sp-3;
  :deep(.el-tree) { padding: 0 $sp-2 $sp-3; }
  :deep(.el-tree-node__content) { height: 32px; }
}
.user-main { display: flex; flex-direction: column; gap: $sp-4; min-width: 0; }
.filter { padding: $sp-4 $sp-5 0; }
.toolbar {
  display: flex; justify-content: space-between; align-items: center;
  padding: $sp-3 $sp-5;
  border-bottom: 1px solid $border-light;
}
.tb-left, .tb-right { display: flex; align-items: center; gap: $sp-2; }
.muted { color: $text-tertiary; font-size: $fs-sm; }

.cell-user {
  display: flex; gap: $sp-3; align-items: center;
  .avatar { background: $gradient-primary; color: #fff; font-weight: 600; }
  .cu-name { font-weight: 500; color: $text-primary; display: flex; gap: 6px; align-items: center; }
  .cu-username { font-size: $fs-xs; color: $text-tertiary; }
}
.pagination { padding: $sp-4 $sp-5; display: flex; justify-content: flex-end; }

@media (max-width: 1080px) {
  .layout { grid-template-columns: 1fr; }
  .dept-aside { display: none; }
}
</style>
