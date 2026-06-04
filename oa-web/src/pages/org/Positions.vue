<script setup lang="ts">
import { ref, onMounted } from 'vue'
import { ElMessage, ElMessageBox } from 'element-plus'
import {
  orgApi,
  type PositionDTO,
  type PositionUser,
  type PermissionDTO,
} from '@/api/org'
import UserSelect from '@/components/common/UserSelect.vue'

// 岗位管理（item4）：树形岗位 + 拖拽调整父子 + 一岗多人 + 岗位绑权（异动权限即时刷新）。
const positions = ref<PositionDTO[]>([])
const perms = ref<PermissionDTO[]>([])
const loading = ref(false)

// 新增/编辑
const dlg = ref(false)
const editing = ref<PositionDTO | null>(null)
const form = ref({ posName: '', duty: '' })
// 新增子岗位时记录上级岗位 id（编辑/顶级新增为 undefined）。
const parentId = ref<number | undefined>(undefined)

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
    positions.value = await orgApi.positionTree()
    perms.value = await orgApi.listPermissions()
  } finally {
    loading.value = false
  }
}

function openCreate(parent?: PositionDTO | null) {
  editing.value = null
  form.value = { posName: '', duty: '' }
  parentId.value = parent ? Number(parent.id) : undefined
  dlg.value = true
}
function openEdit(p: PositionDTO) {
  editing.value = p
  form.value = { posName: p.posName, duty: p.duty ?? '' }
  dlg.value = true
}
async function save() {
  try {
    if (editing.value) {
      await orgApi.updatePosition(editing.value.id, {
        posName: form.value.posName,
        duty: form.value.duty,
      })
    } else {
      await orgApi.createPosition({
        posName: form.value.posName,
        duty: form.value.duty || undefined,
        parentId: parentId.value,
      })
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

// ── 拖拽调整父子关系 ──
function allowDrop(draggingNode: any, dropNode: any, type: 'prev' | 'inner' | 'next') {
  // 只允许"inner"（挂到节点下做子岗位）。
  if (type !== 'inner') return false
  if (draggingNode.data.id === dropNode.data.id) return false
  // 不允许把岗位挂到自己的子孙下。
  const isDescendant = (root: PositionDTO, targetId: string): boolean => {
    if (!root.children?.length) return false
    return root.children.some((c) => c.id === targetId || isDescendant(c, targetId))
  }
  if (isDescendant(draggingNode.data, dropNode.data.id)) return false
  return true
}

async function onDrop(draggingNode: any, dropNode: any) {
  const movedId = draggingNode.data.id as string
  const newParent = dropNode.data as PositionDTO
  try {
    await orgApi.movePosition(movedId, Number(newParent.id))
    ElMessage.success(`已把「${draggingNode.data.posName}」挪到「${newParent.posName}」下`)
    load()
  } catch {
    // 失败时重新加载恢复原结构。
    load()
  }
}

onMounted(load)
</script>

<template>
  <div class="positions">
    <div class="bar">
      <h3>岗位管理</h3>
      <el-button
        type="primary"
        @click="openCreate(null)"
      >
        新增岗位
      </el-button>
    </div>
    <div
      v-loading="loading"
      class="oa-card"
    >
      <div class="tip">
        💡 <strong>提示</strong>：直接拖拽岗位节点可调整上下级关系
      </div>
      <el-tree
        :data="positions"
        :props="{ label: 'posName', children: 'children' }"
        default-expand-all
        node-key="id"
        :indent="22"
        class="pos-tree"
        draggable
        :allow-drop="allowDrop"
        @node-drop="onDrop"
      >
        <template #default="{ data }">
          <div class="tree-row">
            <div class="tr-info">
              <span class="tr-name">{{ data.posName }}</span>
              <span
                v-if="data.duty"
                class="tr-duty"
              >{{ data.duty }}</span>
            </div>
            <div class="tr-actions">
              <el-button
                size="small"
                link
                type="primary"
                @click.stop="openCreate(data)"
              >
                新增子岗位
              </el-button>
              <el-button
                size="small"
                link
                type="primary"
                @click.stop="openEdit(data)"
              >
                编辑
              </el-button>
              <el-button
                size="small"
                link
                type="primary"
                @click.stop="openUsers(data)"
              >
                人员
              </el-button>
              <el-button
                size="small"
                link
                type="primary"
                @click.stop="openPerms(data)"
              >
                权限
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
        v-if="!loading && positions.length === 0"
        description="暂无岗位"
      />
    </div>

    <!-- 新增/编辑 -->
    <el-dialog
      v-model="dlg"
      :title="editing ? '编辑岗位' : '新增岗位'"
      width="460"
    >
      <el-form label-width="80">
        <el-form-item label="名称">
          <el-input v-model="form.posName" />
        </el-form-item>
        <el-form-item label="职责">
          <el-input
            v-model="form.duty"
            type="textarea"
          />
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
        <UserSelect
          v-model="addUid"
          placeholder="搜索并指派用户"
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
.tip {
  margin: 12px 16px 0;
  padding: 10px 14px;
  background: linear-gradient(135deg, #dbeafe 0%, #fef3c7 100%);
  border-radius: 8px;
  font-size: 13px;
  color: #4b5563;
}
.tip strong {
  color: #1f2937;
}
.pos-tree {
  padding: 12px 16px;
}
.pos-tree :deep(.el-tree-node__content) {
  height: 40px;
}
.pos-tree :deep(.el-tree-node__content):hover .tr-actions {
  opacity: 1;
}
.tree-row {
  display: flex;
  justify-content: space-between;
  align-items: center;
  flex: 1;
  padding-right: 12px;
}
.tr-info {
  display: flex;
  align-items: center;
  gap: 8px;
  flex: 1;
  min-width: 0;
}
.tr-name {
  color: #1f2937;
  font-weight: 500;
}
.tr-duty {
  color: #9ca3af;
  font-size: 12px;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.tr-actions {
  display: flex;
  gap: 4px;
  opacity: 0;
  transition: opacity 0.15s ease;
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
