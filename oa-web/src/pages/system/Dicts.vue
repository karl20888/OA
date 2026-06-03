<template>
  <div class="dicts-page">
    <header class="page-header">
      <h2 class="page-title">
        字典管理
      </h2>
      <p class="page-subtitle">
        通用字典 + 字典项（左侧选择字典类型，右侧维护明细项）
      </p>
    </header>

    <div class="layout">
      <!-- 左：字典类型 -->
      <section class="oa-card dict-aside">
        <div class="toolbar">
          <el-input
            v-model="dictKeyword"
            placeholder="搜索字典编码 / 名称"
            size="default"
            clearable
            :prefix-icon="Search"
            style="width: 200px"
            @keyup.enter="loadDicts"
            @clear="loadDicts"
          />
          <el-button
            type="primary"
            :icon="Plus"
            @click="openDictCreate"
          >
            新增字典
          </el-button>
        </div>

        <el-table
          v-loading="dictLoading"
          :data="dicts"
          highlight-current-row
          stripe
          @current-change="onSelectDict"
        >
          <el-table-column
            prop="dictCode"
            label="编码"
            min-width="120"
          />
          <el-table-column
            prop="dictName"
            label="名称"
            min-width="120"
          />
          <el-table-column
            label="状态"
            width="80"
          >
            <template #default="{ row }">
              <el-tag
                :type="row.status === 1 ? 'success' : 'info'"
                effect="plain"
              >
                {{ row.status === 1 ? '启用' : '停用' }}
              </el-tag>
            </template>
          </el-table-column>
          <el-table-column
            label="操作"
            width="120"
            align="center"
          >
            <template #default="{ row }">
              <el-button
                size="small"
                link
                type="primary"
                @click.stop="openDictEdit(row)"
              >
                编辑
              </el-button>
              <el-button
                size="small"
                link
                type="danger"
                @click.stop="onDeleteDict(row)"
              >
                删除
              </el-button>
            </template>
          </el-table-column>
        </el-table>
      </section>

      <!-- 右：字典明细项 -->
      <section class="oa-card item-main">
        <div class="toolbar">
          <div class="tb-title">
            <span v-if="currentDict">明细项 · {{ currentDict.dictName }}（{{ currentDict.dictCode }}）</span>
            <span
              v-else
              class="muted"
            >请选择左侧字典类型</span>
          </div>
          <el-button
            type="primary"
            :icon="Plus"
            :disabled="!currentDict"
            @click="openItemCreate"
          >
            新增明细项
          </el-button>
        </div>

        <el-table
          v-loading="itemLoading"
          :data="items"
          stripe
        >
          <el-table-column
            prop="sortNo"
            label="排序"
            width="70"
          />
          <el-table-column
            prop="itemLabel"
            label="标签"
            min-width="120"
          />
          <el-table-column
            prop="itemValue"
            label="值"
            min-width="120"
          />
          <el-table-column
            label="状态"
            width="80"
          >
            <template #default="{ row }">
              <el-tag
                :type="row.status === 1 ? 'success' : 'info'"
                effect="plain"
              >
                {{ row.status === 1 ? '启用' : '停用' }}
              </el-tag>
            </template>
          </el-table-column>
          <el-table-column
            prop="remark"
            label="备注"
            min-width="120"
          >
            <template #default="{ row }">
              {{ row.remark || '—' }}
            </template>
          </el-table-column>
          <el-table-column
            label="操作"
            width="120"
            align="center"
            fixed="right"
          >
            <template #default="{ row }">
              <el-button
                size="small"
                link
                type="primary"
                @click="openItemEdit(row)"
              >
                编辑
              </el-button>
              <el-button
                size="small"
                link
                type="danger"
                @click="onDeleteItem(row)"
              >
                删除
              </el-button>
            </template>
          </el-table-column>
        </el-table>
        <el-empty
          v-if="currentDict && !items.length && !itemLoading"
          description="暂无明细项"
        />
      </section>
    </div>

    <!-- 字典 新增/编辑 -->
    <el-dialog
      v-model="dictFormOpen"
      :title="dictEditing ? '编辑字典' : '新增字典'"
      width="480px"
      destroy-on-close
    >
      <el-form
        ref="dictFormRef"
        :model="dictForm"
        :rules="dictRules"
        label-width="80px"
      >
        <el-form-item
          label="编码"
          prop="dictCode"
        >
          <el-input
            v-model="dictForm.dictCode"
            :disabled="dictEditing"
            placeholder="如 gender"
          />
        </el-form-item>
        <el-form-item
          label="名称"
          prop="dictName"
        >
          <el-input
            v-model="dictForm.dictName"
            placeholder="如 性别"
          />
        </el-form-item>
        <el-form-item label="状态">
          <el-switch
            v-model="dictForm.status"
            :active-value="1"
            :inactive-value="0"
            active-text="启用"
            inactive-text="停用"
          />
        </el-form-item>
        <el-form-item label="备注">
          <el-input
            v-model="dictForm.remark"
            type="textarea"
            :rows="2"
          />
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="dictFormOpen = false">
          取消
        </el-button>
        <el-button
          type="primary"
          :loading="dictSubmitting"
          @click="submitDict"
        >
          保存
        </el-button>
      </template>
    </el-dialog>

    <!-- 明细项 新增/编辑 -->
    <el-dialog
      v-model="itemFormOpen"
      :title="itemEditing ? '编辑明细项' : '新增明细项'"
      width="480px"
      destroy-on-close
    >
      <el-form
        ref="itemFormRef"
        :model="itemForm"
        :rules="itemRules"
        label-width="80px"
      >
        <el-form-item
          label="标签"
          prop="itemLabel"
        >
          <el-input
            v-model="itemForm.itemLabel"
            placeholder="显示文本，如 男"
          />
        </el-form-item>
        <el-form-item
          label="值"
          prop="itemValue"
        >
          <el-input
            v-model="itemForm.itemValue"
            placeholder="存储值，如 1"
          />
        </el-form-item>
        <el-form-item label="排序">
          <el-input-number
            v-model="itemForm.sortNo"
            :min="0"
          />
        </el-form-item>
        <el-form-item label="状态">
          <el-switch
            v-model="itemForm.status"
            :active-value="1"
            :inactive-value="0"
            active-text="启用"
            inactive-text="停用"
          />
        </el-form-item>
        <el-form-item label="备注">
          <el-input
            v-model="itemForm.remark"
            type="textarea"
            :rows="2"
          />
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="itemFormOpen = false">
          取消
        </el-button>
        <el-button
          type="primary"
          :loading="itemSubmitting"
          @click="submitItem"
        >
          保存
        </el-button>
      </template>
    </el-dialog>
  </div>
</template>

<script setup lang="ts">
import { reactive, ref, onMounted } from 'vue'
import { ElMessage, ElMessageBox, type FormInstance, type FormRules } from 'element-plus'
import { Search, Plus } from '@element-plus/icons-vue'
import {
  systemApi,
  type DictRow,
  type DictItemRow,
} from '@/api/system'

// ── 字典类型列表 ──
const dictKeyword = ref('')
const dicts = ref<DictRow[]>([])
const dictLoading = ref(false)
const currentDict = ref<DictRow | null>(null)

async function loadDicts() {
  dictLoading.value = true
  try {
    dicts.value = await systemApi.listDicts({ keyword: dictKeyword.value || undefined })
  } finally {
    dictLoading.value = false
  }
}

function onSelectDict(row: DictRow | null) {
  currentDict.value = row
  if (row) loadItems(row.dictCode)
  else items.value = []
}

// ── 明细项 ──
const items = ref<DictItemRow[]>([])
const itemLoading = ref(false)

async function loadItems(code: string) {
  itemLoading.value = true
  try {
    items.value = await systemApi.listDictItems(code)
  } finally {
    itemLoading.value = false
  }
}

// ── 字典 新增/编辑 ──
const dictFormOpen = ref(false)
const dictEditing = ref(false)
const dictSubmitting = ref(false)
const dictFormRef = ref<FormInstance>()
const dictEditingId = ref<number>(0)
const dictForm = reactive({ dictCode: '', dictName: '', status: 1, remark: '' })
const dictRules: FormRules = {
  dictCode: [{ required: true, message: '请输入字典编码', trigger: 'blur' }],
  dictName: [{ required: true, message: '请输入字典名称', trigger: 'blur' }],
}

function openDictCreate() {
  dictEditing.value = false
  dictEditingId.value = 0
  Object.assign(dictForm, { dictCode: '', dictName: '', status: 1, remark: '' })
  dictFormOpen.value = true
}
function openDictEdit(row: DictRow) {
  dictEditing.value = true
  dictEditingId.value = row.id
  Object.assign(dictForm, {
    dictCode: row.dictCode,
    dictName: row.dictName,
    status: row.status,
    remark: row.remark || '',
  })
  dictFormOpen.value = true
}
async function submitDict() {
  const ok = await dictFormRef.value?.validate().catch(() => false)
  if (!ok) return
  dictSubmitting.value = true
  try {
    if (dictEditing.value) {
      await systemApi.updateDict(dictEditingId.value, {
        dictName: dictForm.dictName,
        status: dictForm.status,
        remark: dictForm.remark || undefined,
      })
      ElMessage.success('已保存修改')
    } else {
      await systemApi.createDict({
        dictCode: dictForm.dictCode,
        dictName: dictForm.dictName,
        status: dictForm.status,
        remark: dictForm.remark || undefined,
      })
      ElMessage.success('已创建字典')
    }
    dictFormOpen.value = false
    loadDicts()
  } finally {
    dictSubmitting.value = false
  }
}
async function onDeleteDict(row: DictRow) {
  try {
    await ElMessageBox.confirm(`确认删除字典「${row.dictName}」？`, '提示', { type: 'warning' })
    await systemApi.removeDict(row.id)
    ElMessage.success('已删除')
    if (currentDict.value?.id === row.id) {
      currentDict.value = null
      items.value = []
    }
    loadDicts()
  } catch (e) {
    /* 取消或后端拒绝，拦截器已提示 */
  }
}

// ── 明细项 新增/编辑 ──
const itemFormOpen = ref(false)
const itemEditing = ref(false)
const itemSubmitting = ref(false)
const itemFormRef = ref<FormInstance>()
const itemEditingId = ref<number>(0)
const itemForm = reactive({ itemLabel: '', itemValue: '', sortNo: 0, status: 1, remark: '' })
const itemRules: FormRules = {
  itemLabel: [{ required: true, message: '请输入标签', trigger: 'blur' }],
  itemValue: [{ required: true, message: '请输入值', trigger: 'blur' }],
}

function openItemCreate() {
  if (!currentDict.value) return
  itemEditing.value = false
  itemEditingId.value = 0
  Object.assign(itemForm, { itemLabel: '', itemValue: '', sortNo: 0, status: 1, remark: '' })
  itemFormOpen.value = true
}
function openItemEdit(row: DictItemRow) {
  itemEditing.value = true
  itemEditingId.value = row.id
  Object.assign(itemForm, {
    itemLabel: row.itemLabel,
    itemValue: row.itemValue,
    sortNo: row.sortNo,
    status: row.status,
    remark: row.remark || '',
  })
  itemFormOpen.value = true
}
async function submitItem() {
  if (!currentDict.value) return
  const ok = await itemFormRef.value?.validate().catch(() => false)
  if (!ok) return
  itemSubmitting.value = true
  try {
    if (itemEditing.value) {
      await systemApi.updateDictItem(itemEditingId.value, {
        itemLabel: itemForm.itemLabel,
        itemValue: itemForm.itemValue,
        sortNo: itemForm.sortNo,
        status: itemForm.status,
        remark: itemForm.remark || undefined,
      })
      ElMessage.success('已保存修改')
    } else {
      await systemApi.createDictItem(currentDict.value.dictCode, {
        itemLabel: itemForm.itemLabel,
        itemValue: itemForm.itemValue,
        sortNo: itemForm.sortNo,
        status: itemForm.status,
        remark: itemForm.remark || undefined,
      })
      ElMessage.success('已新增明细项')
    }
    itemFormOpen.value = false
    loadItems(currentDict.value.dictCode)
  } finally {
    itemSubmitting.value = false
  }
}
async function onDeleteItem(row: DictItemRow) {
  if (!currentDict.value) return
  try {
    await ElMessageBox.confirm(`确认删除明细项「${row.itemLabel}」？`, '提示', { type: 'warning' })
    await systemApi.removeDictItem(row.id)
    ElMessage.success('已删除')
    loadItems(currentDict.value.dictCode)
  } catch (e) {
    /* 取消或后端拒绝 */
  }
}

onMounted(loadDicts)
</script>

<style scoped lang="scss">
@use '@/styles/variables.scss' as *;

.dicts-page { display: flex; flex-direction: column; gap: $sp-5; }
.layout { display: grid; grid-template-columns: 480px 1fr; gap: $sp-4; align-items: start; }
.dict-aside, .item-main { display: flex; flex-direction: column; min-width: 0; }
.toolbar {
  display: flex; justify-content: space-between; align-items: center; gap: $sp-2;
  padding: $sp-3 $sp-4;
  border-bottom: 1px solid $border-light;
}
.tb-title { font-weight: 500; color: $text-primary; }
.muted { color: $text-tertiary; font-size: $fs-sm; }

@media (max-width: 1080px) {
  .layout { grid-template-columns: 1fr; }
}
</style>
