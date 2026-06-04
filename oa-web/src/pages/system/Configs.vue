<template>
  <div class="configs-page">
    <header class="page-header">
      <h2 class="page-title">
        系统参数
      </h2>
      <p class="page-subtitle">
        自定义参数：按键值新增 / 编辑 / 删除业务所需的参数。系统基础设置（品牌 / 办公 / 安全 / 区域）请用「系统设置」页
      </p>
    </header>

    <section class="oa-card">
      <div class="toolbar">
        <div class="tb-left">
          <el-button
            :icon="Refresh"
            plain
            @click="load"
          >
            刷新
          </el-button>
        </div>
        <div class="tb-right">
          <el-input
            v-model="keyword"
            placeholder="搜索参数键 / 名称"
            clearable
            :prefix-icon="Search"
            style="width: 240px"
          />
          <el-button
            type="primary"
            :icon="Plus"
            @click="openCreate"
          >
            新增参数
          </el-button>
        </div>
      </div>

      <div
        v-loading="loading"
        class="table-wrap"
      >
        <el-table
          :data="filteredRows"
          stripe
        >
          <el-table-column
            prop="configKey"
            label="参数键"
            min-width="180"
          />
          <el-table-column
            prop="configName"
            label="参数名称"
            min-width="160"
          />
          <el-table-column
            prop="configValue"
            label="参数值"
            min-width="200"
            show-overflow-tooltip
          >
            <template #default="{ row }">
              {{ row.configValue || '—' }}
            </template>
          </el-table-column>
          <el-table-column
            prop="remark"
            label="备注"
            min-width="160"
          >
            <template #default="{ row }">
              {{ row.remark || '—' }}
            </template>
          </el-table-column>
          <el-table-column
            prop="updatedAt"
            label="更新时间"
            width="180"
          />
          <el-table-column
            label="操作"
            width="140"
            align="center"
            fixed="right"
          >
            <template #default="{ row }">
              <el-button
                size="small"
                link
                type="primary"
                @click="openEdit(row)"
              >
                编辑
              </el-button>
              <el-button
                size="small"
                link
                type="danger"
                @click="onDelete(row)"
              >
                删除
              </el-button>
            </template>
          </el-table-column>
        </el-table>
        <el-empty
          v-if="!filteredRows.length && !loading"
          description="暂无自定义参数，点「新增参数」创建"
        />
      </div>
    </section>

    <!-- 新增/编辑 -->
    <el-dialog
      v-model="formOpen"
      :title="editing ? '编辑参数' : '新增参数'"
      width="520px"
      destroy-on-close
    >
      <el-form
        ref="formRef"
        :model="form"
        :rules="rules"
        label-width="90px"
      >
        <el-form-item
          label="参数键"
          prop="configKey"
        >
          <el-input
            v-model="form.configKey"
            :disabled="editing"
            placeholder="如 biz.report.title"
          />
        </el-form-item>
        <el-form-item
          label="参数名称"
          prop="configName"
        >
          <el-input
            v-model="form.configName"
            placeholder="如 报表抬头"
          />
        </el-form-item>
        <el-form-item label="参数值">
          <el-input
            v-model="form.configValue"
            type="textarea"
            :rows="2"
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
import { reactive, ref, computed, onMounted } from 'vue'
import { ElMessage, ElMessageBox, type FormInstance, type FormRules } from 'element-plus'
import { Search, Plus, Refresh } from '@element-plus/icons-vue'
import { systemApi, type ConfigRow } from '@/api/system'
import { allSettingKeys } from '@/config/settingsSchema'

const keyword = ref('')
const rows = ref<ConfigRow[]>([])
const loading = ref(false)

// 已移植到「系统设置」页统一管理的基础参数键，本页（自定义参数）不再重复展示。
const MANAGED_KEYS = new Set(allSettingKeys())

const filteredRows = computed(() => {
  const k = keyword.value.trim().toLowerCase()
  return rows.value.filter((r) => {
    if (MANAGED_KEYS.has(r.configKey)) return false
    if (!k) return true
    return r.configKey.toLowerCase().includes(k) || r.configName.toLowerCase().includes(k)
  })
})

async function load() {
  loading.value = true
  try {
    rows.value = await systemApi.listConfigs()
  } finally {
    loading.value = false
  }
}

// ── 新增/编辑/删除 ──
const formOpen = ref(false)
const editing = ref(false)
const submitting = ref(false)
const formRef = ref<FormInstance>()
const editingId = ref<number>(0)
const form = reactive({ configKey: '', configName: '', configValue: '', remark: '' })
const rules: FormRules = {
  configKey: [{ required: true, message: '请输入参数键', trigger: 'blur' }],
  configName: [{ required: true, message: '请输入参数名称', trigger: 'blur' }],
}

function openCreate() {
  editing.value = false
  editingId.value = 0
  Object.assign(form, { configKey: '', configName: '', configValue: '', remark: '' })
  formOpen.value = true
}
function openEdit(row: ConfigRow) {
  editing.value = true
  editingId.value = row.id
  Object.assign(form, {
    configKey: row.configKey,
    configName: row.configName,
    configValue: row.configValue || '',
    remark: row.remark || '',
  })
  formOpen.value = true
}
async function submit() {
  const ok = await formRef.value?.validate().catch(() => false)
  if (!ok) return
  submitting.value = true
  try {
    if (editing.value) {
      await systemApi.updateConfig(editingId.value, {
        configName: form.configName,
        configValue: form.configValue,
        remark: form.remark || undefined,
      })
      ElMessage.success('已保存修改')
    } else {
      await systemApi.createConfig({
        configKey: form.configKey,
        configName: form.configName,
        configValue: form.configValue || undefined,
        remark: form.remark || undefined,
      })
      ElMessage.success('已创建参数')
    }
    formOpen.value = false
    load()
  } finally {
    submitting.value = false
  }
}
async function onDelete(row: ConfigRow) {
  try {
    await ElMessageBox.confirm(`确认删除参数「${row.configName}」？`, '提示', { type: 'warning' })
    await systemApi.removeConfig(row.id)
    ElMessage.success('已删除')
    load()
  } catch {
    /* 取消或后端拒绝 */
  }
}

onMounted(load)
</script>

<style scoped lang="scss">
@use '@/styles/variables.scss' as *;

.configs-page { display: flex; flex-direction: column; gap: $sp-5; }
.toolbar {
  display: flex; justify-content: space-between; align-items: center; gap: $sp-2;
  padding: $sp-3 $sp-4;
  border-bottom: 1px solid $border-light;
}
.tb-left, .tb-right { display: flex; align-items: center; gap: $sp-2; }
.table-wrap { padding: $sp-4; }
</style>
