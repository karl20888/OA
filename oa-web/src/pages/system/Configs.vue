<template>
  <div class="configs-page">
    <header class="page-header">
      <h2 class="page-title">
        系统参数
      </h2>
      <p class="page-subtitle">
        系统名 / Logo / 工作时段 / 密码策略 / 区域语言等键值配置 —— 分组批量保存，或用初始化向导一键配置
      </p>
    </header>

    <section class="oa-card">
      <div class="toolbar">
        <div class="tb-left">
          <el-button
            type="primary"
            :icon="MagicStick"
            @click="wizardOpen = true"
          >
            初始化向导
          </el-button>
          <el-button
            :icon="Refresh"
            plain
            @click="load"
          >
            刷新
          </el-button>
        </div>
        <div
          v-if="activeTab === '__all'"
          class="tb-right"
        >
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

      <el-tabs
        v-model="activeTab"
        v-loading="loading"
      >
        <!-- 分组批量配置 -->
        <el-tab-pane
          v-for="g in groupedTabs"
          :key="g.name"
          :label="g.name"
          :name="g.name"
        >
          <el-form
            label-width="150px"
            class="group-form"
          >
            <template v-if="g.items.length">
              <el-form-item
                v-for="c in g.items"
                :key="c.id"
                :label="c.configName"
              >
                <el-input
                  v-model="c.configValue"
                  :placeholder="c.remark || c.configKey"
                />
                <div class="hint">
                  {{ c.configKey }}<span v-if="c.remark"> · {{ c.remark }}</span>
                </div>
              </el-form-item>
              <el-form-item>
                <el-button
                  type="primary"
                  :loading="savingGroup"
                  @click="saveGroup(g.items)"
                >
                  保存本组
                </el-button>
              </el-form-item>
            </template>
            <el-empty
              v-else
              description="该分组暂无参数"
              :image-size="60"
            />
          </el-form>
        </el-tab-pane>

        <!-- 全部参数（原表格，支持增删改） -->
        <el-tab-pane
          label="全部参数"
          name="__all"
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
            description="暂无系统参数"
          />
        </el-tab-pane>
      </el-tabs>
    </section>

    <!-- 初始化向导 -->
    <InitWizard
      v-model="wizardOpen"
      @saved="load"
    />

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
            placeholder="如 sys.name"
          />
        </el-form-item>
        <el-form-item
          label="参数名称"
          prop="configName"
        >
          <el-input
            v-model="form.configName"
            placeholder="如 系统名称"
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
import { Search, Plus, Refresh, MagicStick } from '@element-plus/icons-vue'
import { systemApi, type ConfigRow } from '@/api/system'
import { useAppStore } from '@/stores/app'
import InitWizard from '@/components/system/InitWizard.vue'

const app = useAppStore()
const keyword = ref('')
const rows = ref<ConfigRow[]>([])
const loading = ref(false)
const activeTab = ref('品牌形象')
const wizardOpen = ref(false)
const savingGroup = ref(false)

// 前缀分组：把零散参数归到「品牌/办公/安全/区域」四组，每组底部一键批量保存（复用 PUT /configs/batch）。
const GROUPS: { name: string; match: (k: string) => boolean }[] = [
  { name: '品牌形象', match: (k) => k.startsWith('sys.brand.') || k === 'sys.app.name' },
  { name: '办公规则', match: (k) => k.startsWith('sys.office.') },
  { name: '安全策略', match: (k) => k.startsWith('sys.password.') || k.startsWith('sys.login.') },
  { name: '区域语言', match: (k) => k.startsWith('sys.i18n.') || k.startsWith('sys.locale.') },
]

const groupedTabs = computed(() =>
  GROUPS.map((g) => ({
    name: g.name,
    items: rows.value.filter((r) => g.match(r.configKey)),
  })),
)

const filteredRows = computed(() => {
  const k = keyword.value.trim().toLowerCase()
  if (!k) return rows.value
  return rows.value.filter(
    (r) => r.configKey.toLowerCase().includes(k) || r.configName.toLowerCase().includes(k),
  )
})

async function load() {
  loading.value = true
  try {
    rows.value = await systemApi.listConfigs()
  } finally {
    loading.value = false
  }
}

/** 批量保存某一分组的全部参数；含品牌项时即时刷新全局 store（系统名/版权立即生效）。 */
async function saveGroup(items: ConfigRow[]) {
  savingGroup.value = true
  try {
    await systemApi.batchConfigs(
      items.map((c) => ({ configKey: c.configKey, configValue: c.configValue || '' })),
    )
    try {
      app.setBranding(await systemApi.getBranding())
    } catch {
      /* 刷新品牌失败不影响保存结果 */
    }
    ElMessage.success('已保存本组参数')
  } finally {
    savingGroup.value = false
  }
}

// ── 全部参数：新增/编辑/删除 ──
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
.group-form { padding: $sp-5 $sp-6; max-width: 720px; }
.hint { font-size: $fs-xs; color: $text-tertiary; margin-top: 2px; }
:deep(.el-tabs__header) { padding: 0 $sp-4; margin-bottom: 0; }
</style>
