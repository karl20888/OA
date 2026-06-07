<script setup lang="ts">
import { ref, reactive, onMounted } from 'vue'
import { ElMessage, ElMessageBox } from 'element-plus'
import { Rank } from '@element-plus/icons-vue'
import {
  orgApi,
  type PositionDTO,
  type PositionUser,
  type PermissionDTO,
} from '@/api/org'
import UserSelect from '@/components/common/UserSelect.vue'

// 岗位管理（item4）：树形岗位 + 拖拽调整父子/同级排序 + 一岗多人 + 岗位绑权（异动权限即时刷新）。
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

// ── 拖拽状态 + 落点反馈气泡 ──
const dragging = ref(false)
const hint = reactive({ show: false, legal: true, text: '', x: 0, y: 0 })
function onHintMove(e: MouseEvent) {
  hint.x = e.clientX
  hint.y = e.clientY
}
function onDragStart() {
  dragging.value = true
  hint.show = true
  hint.legal = true
  hint.text = ''
  // 拖拽期间 mousemove 不一定触发，用 dragover 拿实时鼠标坐标
  window.addEventListener('dragover', onHintMove)
}
function onDragEnd() {
  dragging.value = false
  hint.show = false
  window.removeEventListener('dragover', onHintMove)
}

// ── 拖拽合法性：禁止拖到自己 / 自己的子孙下 ──
function allowDrop(draggingNode: any, dropNode: any, _type: 'prev' | 'inner' | 'next') {
  if (draggingNode.data.id === dropNode.data.id) return false
  const isDescendant = (root: PositionDTO, targetId: string): boolean => {
    if (!root.children?.length) return false
    return root.children.some((c) => c.id === targetId || isDescendant(c, targetId))
  }
  if (isDescendant(draggingNode.data, dropNode.data.id)) return false
  return true
}

// ── 落点探针：合法性 + 实时气泡文案；同级缝去重（非首个 prev 禁用，与上一行 after 等价）──
function dropProbe(draggingNode: any, dropNode: any, type: 'prev' | 'inner' | 'next') {
  if (!allowDrop(draggingNode, dropNode, type)) {
    hint.legal = false
    hint.text = '不能移到这里（不可挂到自己或自己的子岗位下）'
    return false
  }
  const movedId = String(draggingNode.data.id)
  const sibs = ((dropNode.parent?.childNodes ?? []) as any[]).filter(
    (n) => String(n.data.id) !== movedId,
  )
  const idx = sibs.findIndex((n) => String(n.data.id) === String(dropNode.data.id))
  // 同级缝去重：相邻两行只用"上一行之后"作唯一落点（绿线只画一条），禁掉"下一行之前"；
  // 仅每层第一个节点保留 prev，用于插到最前面。
  if (type === 'prev' && idx > 0) {
    hint.legal = true
    hint.text = '↑ 放到上一行下方的缝隙即可（同一位置）'
    return false
  }
  hint.legal = true
  if (type === 'inner') {
    hint.text = `将成为「${dropNode.data.posName}」的子岗位`
  } else {
    const upper = type === 'prev' ? sibs[idx - 1]?.data.posName : dropNode.data.posName
    const lower = type === 'prev' ? dropNode.data.posName : sibs[idx + 1]?.data.posName
    if (upper && lower) hint.text = `插到「${upper}」与「${lower}」之间（同级）`
    else if (lower) hint.text = `插到最前面，排在「${lower}」之前（同级）`
    else hint.text = `插到最后面，排在「${upper}」之后（同级）`
  }
  return true
}

// ── 落点提交：drop 后 element 已把 moved 放到视觉新位置；
//    读取它"现在的下一个兄弟"作为 beforeId、"现在的父"作为 newParentId（所见即所得）。──
async function onDrop(draggingNode: any) {
  const movedId = draggingNode.data.id as string
  const parentNode = draggingNode.parent
  const newParentId: number | null =
    parentNode && parentNode.level >= 1 ? Number(parentNode.data.id) : null
  const sibs = (parentNode?.childNodes ?? []) as any[]
  const idx = sibs.findIndex((n) => String(n.data.id) === String(movedId))
  const beforeId: number | null =
    idx >= 0 && idx < sibs.length - 1 ? Number(sibs[idx + 1].data.id) : null
  try {
    await orgApi.movePosition(movedId, { newParentId, beforeId })
    ElMessage.success(`已更新「${draggingNode.data.posName}」的位置`)
    load()
  } catch {
    load() // 失败复原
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
        💡 <strong>提示</strong>：从左侧 <el-icon :size="12">
          <Rank />
        </el-icon> 手柄拖动岗位——拖到<strong>行正中</strong>成为其子岗位，拖到<strong>行间缝隙</strong>调整同级顺序；拖动时会实时提示落点。
      </div>
      <el-tree
        :data="positions"
        :props="{ label: 'posName', children: 'children' }"
        default-expand-all
        node-key="id"
        :indent="22"
        class="pos-tree"
        draggable
        :allow-drop="dropProbe"
        @node-drop="onDrop"
        @node-drag-start="onDragStart"
        @node-drag-end="onDragEnd"
      >
        <template #default="{ data }">
          <div
            class="tree-row"
            :class="{ 'is-dragging': dragging }"
          >
            <el-icon
              class="drag-handle"
              :size="14"
              title="拖动可调整隶属 / 顺序"
            >
              <Rank />
            </el-icon>
            <div class="tr-info">
              <span class="tr-name">{{ data.posName }}</span>
              <span
                v-if="data.duty"
                class="tr-duty"
              >{{ data.duty }}</span>
            </div>
            <div
              class="tr-actions"
              draggable="false"
              @mousedown.stop
            >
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

    <teleport to="body">
      <div
        v-if="hint.show"
        class="drop-hint"
        :class="{ illegal: !hint.legal }"
        :style="{ left: hint.x + 14 + 'px', top: hint.y + 14 + 'px' }"
      >
        {{ hint.text }}
      </div>
    </teleport>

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
          label="序号"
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
  display: flex;
  align-items: center;
  gap: 4px;
  flex-wrap: wrap;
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
/* 拖拽落点：成为子岗位 → 整行蓝色高亮 */
.pos-tree :deep(.el-tree-node.is-drop-inner > .el-tree-node__content) {
  background: #bfdbfe;
  outline: 2px solid #2563eb;
  outline-offset: -2px;
  border-radius: 8px;
}
/* 同级插入 → 加粗绿色插入线 */
.pos-tree :deep(.el-tree__drop-indicator) {
  height: 4px;
  background: #16a34a;
  border-radius: 2px;
}
.tree-row {
  display: flex;
  justify-content: space-between;
  align-items: center;
  flex: 1;
  padding-right: 12px;
}
.drag-handle {
  color: #9ca3af;
  cursor: grab;
  margin-right: 8px;
}
.drag-handle:active {
  cursor: grabbing;
}
.tree-row.is-dragging .tr-actions {
  opacity: 0 !important;
  pointer-events: none;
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

<style>
/* 跟随鼠标的落点说明气泡（teleport 到 body，不受 scoped 约束；与部门树共用同名样式） */
.drop-hint {
  position: fixed;
  z-index: 3000;
  pointer-events: none;
  background: #1e293b;
  color: #fff;
  font-size: 13px;
  line-height: 1.4;
  padding: 6px 10px;
  border-radius: 6px;
  box-shadow: 0 4px 12px rgba(0, 0, 0, 0.25);
  max-width: 280px;
}
.drop-hint.illegal {
  background: #dc2626;
}
</style>
