<script setup lang="ts">
import { ref, onMounted } from 'vue'
import { ElMessage, ElMessageBox } from 'element-plus'
import {
  orgApi,
  type PositionDTO,
  type PositionUser,
  type PermissionDTO,
} from '@/api/org'

// 岗位管理（item4）：类别/名称/职责/层级 + 一岗多人 + 岗位绑权（异动权限即时刷新）。
const positions = ref<PositionDTO[]>([])
const perms = ref<PermissionDTO[]>([])
const loading = ref(false)

// 新增/编辑
const dlg = ref(false)
const editing = ref<PositionDTO | null>(null)
const form = ref({ posCode: '', posName: '', category: '', duty: '', levelNo: undefined as number | undefined, parentId: undefined as number | undefined })

// 岗位用户
const userDlg = ref(false)
const curPos = ref<PositionDTO | null>(null)
const posUsers = ref<PositionUser[]>([])
const addUid = ref<number>()

// 岗位绑权
const permDlg = ref(false)
const checkedPerms = ref<string[]>([])

async function load() {
  loading.value = true
  try {
    positions.value = await orgApi.listPositions()
    perms.value = await orgApi.listPermissions()
  } finally {
    loading.value = false
  }
}

function openCreate() {
  editing.value = null
  form.value = { posCode: '', posName: '', category: '', duty: '', levelNo: undefined, parentId: undefined }
  dlg.value = true
}
function openEdit(p: PositionDTO) {
  editing.value = p
  form.value = {
    posCode: p.posCode,
    posName: p.posName,
    category: p.category ?? '',
    duty: p.duty ?? '',
    levelNo: p.levelNo ?? undefined,
    parentId: p.parentId ? Number(p.parentId) : undefined,
  }
  dlg.value = true
}
async function save() {
  try {
    if (editing.value) {
      await orgApi.updatePosition(editing.value.id, {
        posName: form.value.posName,
        category: form.value.category,
        duty: form.value.duty,
        levelNo: form.value.levelNo,
        parentId: form.value.parentId,
      })
    } else {
      await orgApi.createPosition({ ...form.value })
    }
    ElMessage.success('已保存')
    dlg.value = false
    load()
  } catch {
    /* 拦截器已提示 */
  }
}
async function del(p: PositionDTO) {
  await ElMessageBox.confirm(`确认删除岗位「${p.posName}」？`, '提示', { type: 'warning' })
  await orgApi.deletePosition(p.id)
  ElMessage.success('已删除')
  load()
}

async function openUsers(p: PositionDTO) {
  curPos.value = p
  posUsers.value = await orgApi.positionUsers(p.id)
  addUid.value = undefined
  userDlg.value = true
}
async function addUser() {
  if (!curPos.value || !addUid.value) return
  await orgApi.addPositionUser(curPos.value.id, addUid.value)
  posUsers.value = await orgApi.positionUsers(curPos.value.id)
  ElMessage.success('已指派（一岗多人 / 一人多岗）')
}
async function removeUser(uid: string) {
  if (!curPos.value) return
  await orgApi.removePositionUser(curPos.value.id, Number(uid))
  posUsers.value = await orgApi.positionUsers(curPos.value.id)
}

async function openPerms(p: PositionDTO) {
  curPos.value = p
  checkedPerms.value = await orgApi.positionPerms(p.id)
  permDlg.value = true
}
async function savePerms() {
  if (!curPos.value) return
  await orgApi.bindPositionPerms(curPos.value.id, checkedPerms.value)
  ElMessage.success('岗位权限已绑定（属该岗位的人员权限即时刷新）')
  permDlg.value = false
}

function posName(id?: string | null) {
  if (!id) return '—'
  return positions.value.find((p) => p.id === id)?.posName ?? id
}

onMounted(load)
</script>

<template>
  <div class="positions">
    <div class="bar">
      <h3>岗位管理</h3>
      <el-button
        type="primary"
        @click="openCreate"
      >
        新增岗位
      </el-button>
    </div>
    <el-table
      v-loading="loading"
      :data="positions"
      stripe
      border
      size="small"
    >
      <el-table-column
        prop="posCode"
        label="编码"
        width="120"
      />
      <el-table-column
        prop="posName"
        label="岗位名称"
        width="150"
      />
      <el-table-column
        prop="category"
        label="类别"
        width="120"
      />
      <el-table-column
        prop="duty"
        label="职责"
        show-overflow-tooltip
      />
      <el-table-column
        prop="levelNo"
        label="层级"
        width="70"
      />
      <el-table-column
        label="上级岗位"
        width="130"
      >
        <template #default="{ row }">
          {{ posName(row.parentId) }}
        </template>
      </el-table-column>
      <el-table-column
        label="操作"
        width="280"
      >
        <template #default="{ row }">
          <el-button
            link
            type="primary"
            size="small"
            @click="openEdit(row)"
          >
            编辑
          </el-button>
          <el-button
            link
            type="primary"
            size="small"
            @click="openUsers(row)"
          >
            人员
          </el-button>
          <el-button
            link
            type="primary"
            size="small"
            @click="openPerms(row)"
          >
            权限
          </el-button>
          <el-button
            link
            type="danger"
            size="small"
            @click="del(row)"
          >
            删除
          </el-button>
        </template>
      </el-table-column>
    </el-table>

    <!-- 新增/编辑 -->
    <el-dialog
      v-model="dlg"
      :title="editing ? '编辑岗位' : '新增岗位'"
      width="460"
    >
      <el-form label-width="80">
        <el-form-item label="编码">
          <el-input
            v-model="form.posCode"
            :disabled="!!editing"
          />
        </el-form-item>
        <el-form-item label="名称">
          <el-input v-model="form.posName" />
        </el-form-item>
        <el-form-item label="类别">
          <el-input v-model="form.category" />
        </el-form-item>
        <el-form-item label="职责">
          <el-input
            v-model="form.duty"
            type="textarea"
          />
        </el-form-item>
        <el-form-item label="层级">
          <el-input-number
            v-model="form.levelNo"
            :min="1"
          />
        </el-form-item>
        <el-form-item label="上级岗位">
          <el-select
            v-model="form.parentId"
            clearable
            placeholder="无（顶级）"
          >
            <el-option
              v-for="p in positions"
              :key="p.id"
              :label="p.posName"
              :value="Number(p.id)"
              :disabled="editing?.id === p.id"
            />
          </el-select>
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="dlg = false">
          取消
        </el-button>
        <el-button
          type="primary"
          @click="save"
        >
          保存
        </el-button>
      </template>
    </el-dialog>

    <!-- 岗位人员 -->
    <el-dialog
      v-model="userDlg"
      :title="`岗位人员 - ${curPos?.posName}`"
      width="460"
    >
      <div class="add-user">
        <el-input-number
          v-model="addUid"
          :min="1"
          placeholder="用户 id"
        />
        <el-button
          type="primary"
          @click="addUser"
        >
          指派
        </el-button>
      </div>
      <el-table
        :data="posUsers"
        size="small"
        border
      >
        <el-table-column
          prop="id"
          label="ID"
          width="70"
        />
        <el-table-column
          prop="username"
          label="账号"
        />
        <el-table-column
          prop="nickname"
          label="昵称"
        />
        <el-table-column
          label="操作"
          width="80"
        >
          <template #default="{ row }">
            <el-button
              link
              type="danger"
              size="small"
              @click="removeUser(row.id)"
            >
              移除
            </el-button>
          </template>
        </el-table-column>
      </el-table>
    </el-dialog>

    <!-- 岗位绑权 -->
    <el-dialog
      v-model="permDlg"
      :title="`岗位权限 - ${curPos?.posName}`"
      width="520"
    >
      <el-checkbox-group
        v-model="checkedPerms"
        class="perm-group"
      >
        <el-checkbox
          v-for="p in perms"
          :key="p.permCode"
          :value="p.permCode"
          :label="p.permCode"
        >
          {{ p.permName }}（{{ p.permCode }}）
        </el-checkbox>
      </el-checkbox-group>
      <template #footer>
        <el-button @click="permDlg = false">
          取消
        </el-button>
        <el-button
          type="primary"
          @click="savePerms"
        >
          保存绑定
        </el-button>
      </template>
    </el-dialog>
  </div>
</template>

<style scoped>
.bar {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 12px;
}
.add-user {
  display: flex;
  gap: 8px;
  margin-bottom: 12px;
}
.perm-group {
  display: flex;
  flex-direction: column;
  gap: 4px;
  max-height: 360px;
  overflow: auto;
}
</style>
