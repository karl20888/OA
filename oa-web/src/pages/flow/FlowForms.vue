<template>
  <div class="forms-page">
    <header class="page-header">
      <div>
        <h2 class="page-title">
          表单管理
        </h2>
        <p class="page-subtitle">
          流程动态表单(JSON Schema)清单;一个 formKey 对应一套申请表，可多版本，激活版本即对外生效
        </p>
      </div>
      <div class="hd-actions">
        <el-button
          :icon="Refresh"
          plain
          @click="load"
        >
          刷新
        </el-button>
        <el-button
          type="primary"
          :icon="Plus"
          @click="create"
        >
          新建表单
        </el-button>
      </div>
    </header>

    <div
      v-loading="loading"
      class="oa-card list"
    >
      <div class="toolbar">
        <div class="muted">
          共 <strong>{{ groups.length }}</strong> 个表单 / <strong>{{ rows.length }}</strong> 个版本
        </div>
        <div class="grow" />
        <el-input
          v-model="kw"
          placeholder="按 formKey 筛选"
          clearable
          :prefix-icon="Search"
          style="width:220px"
        />
      </div>
      <el-table
        :data="filtered"
        stripe
        empty-text="尚无表单，点右上角「新建表单」开始"
      >
        <el-table-column
          type="index"
          width="55"
          label="#"
        />
        <el-table-column
          label="formKey"
          prop="formKey"
          min-width="180"
        >
          <template #default="{ row }">
            <code class="mono">{{ row.formKey }}</code>
          </template>
        </el-table-column>
        <el-table-column
          label="激活版本"
          width="120"
          align="center"
        >
          <template #default="{ row }">
            <el-tag
              v-if="row.activeVer"
              type="success"
            >
              v{{ row.activeVer }}
            </el-tag>
            <el-tag
              v-else
              type="info"
            >
              未激活
            </el-tag>
          </template>
        </el-table-column>
        <el-table-column
          label="最新版本"
          width="100"
          align="center"
        >
          <template #default="{ row }">
            v{{ row.latestVer }}
          </template>
        </el-table-column>
        <el-table-column
          label="版本数"
          prop="versions"
          width="90"
          align="center"
        />
        <el-table-column
          label="备注"
          prop="remark"
          min-width="160"
          show-overflow-tooltip
        />
        <el-table-column
          label="更新时间"
          prop="updatedAt"
          width="180"
        />
        <el-table-column
          label="操作"
          width="160"
          align="center"
          fixed="right"
        >
          <template #default="{ row }">
            <el-button
              size="small"
              type="primary"
              plain
              :icon="EditPen"
              @click="edit(row)"
            >
              编辑
            </el-button>
          </template>
        </el-table-column>
      </el-table>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, ref, onActivated } from 'vue'
import { useRouter } from 'vue-router'
import { Refresh, Plus, Search, EditPen } from '@element-plus/icons-vue'
import { formSchemaApi, type FormSchema } from '@/api/flow'

const router = useRouter()

interface FormGroup {
  formKey: string
  activeVer: number | null
  latestVer: number
  versions: number
  remark?: string
  updatedAt: string
}

const rows    = ref<FormSchema[]>([])
const loading = ref(false)
const kw      = ref('')

/** 按 formKey 聚合多版本为一行汇总。 */
const groups = computed<FormGroup[]>(() => {
  const map = new Map<string, FormSchema[]>()
  for (const r of rows.value) {
    if (!map.has(r.formKey)) map.set(r.formKey, [])
    map.get(r.formKey)!.push(r)
  }
  return [...map.entries()]
    .map(([formKey, list]) => {
      list.sort((a, b) => b.verNo - a.verNo)
      const active = list.find(r => r.isActive === 1)
      return {
        formKey,
        activeVer: active ? active.verNo : null,
        latestVer: list[0].verNo,
        versions: list.length,
        remark: list[0].remark,
        updatedAt: list[0].updatedAt,
      }
    })
    .sort((a, b) => a.formKey.localeCompare(b.formKey))
})

const filtered = computed(() =>
  kw.value ? groups.value.filter(g => g.formKey.includes(kw.value.trim())) : groups.value,
)

async function load() {
  loading.value = true
  try { rows.value = await formSchemaApi.list() }
  finally { loading.value = false }
}

function edit(g: FormGroup) {
  router.push({ path: '/flow/form-designer', query: { formKey: g.formKey } })
}
function create() {
  router.push('/flow/form-designer')
}

onActivated(load)
</script>

<style scoped lang="scss">
@use '@/styles/variables.scss' as *;

.forms-page { display: flex; flex-direction: column; gap: $sp-4; }
.page-header { display: flex; justify-content: space-between; align-items: center; }
.hd-actions { display: flex; gap: $sp-2; }
.toolbar { display: flex; align-items: center; gap: $sp-3; padding: $sp-3 $sp-5; border-bottom: 1px solid $border-light; }
.toolbar .grow { flex: 1; }
.muted { color: $text-tertiary; font-size: $fs-sm; }
.mono  { font-family: ui-monospace, monospace; font-size: 13px; }
</style>
