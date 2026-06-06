<template>
  <div class="asset-page">
    <!-- 统计卡 -->
    <div class="stat-cards">
      <el-card
        v-for="c in statCards"
        :key="c.label"
        shadow="hover"
        class="stat-card"
      >
        <div class="stat-val">
          {{ c.value }}
        </div>
        <div class="stat-label">
          {{ c.label }}
        </div>
      </el-card>
    </div>

    <!-- 资产预警（item23）：闲置 / 保修到期 / 维修保养到期 -->
    <el-alert
      v-if="alertTotal > 0"
      type="warning"
      :closable="false"
      show-icon
      class="asset-alert"
    >
      <template #title>
        资产预警：闲置≥90天 {{ alertSummary.idle }} · 保修将到期 {{ alertSummary.warranty }} · 维修/保养将到期 {{ alertSummary.maintain }} · 报废将到期 {{ alertSummary.scrap }}
      </template>
    </el-alert>

    <!-- 检索栏 -->
    <el-card
      shadow="never"
      class="toolbar"
    >
      <el-input
        v-model="query.keyword"
        placeholder="编号 / 名称 / 序列号"
        clearable
        style="width: 220px"
        @keyup.enter="load"
      />
      <el-select
        v-model="query.status"
        placeholder="全部状态"
        clearable
        style="width: 150px"
      >
        <el-option
          v-for="(label, val) in ASSET_STATUS"
          :key="val"
          :label="label"
          :value="val"
        />
      </el-select>
      <el-button
        type="primary"
        @click="load"
      >
        查询
      </el-button>
      <el-button @click="resetQuery">
        重置
      </el-button>
      <el-button
        type="success"
        :icon="Plus"
        @click="openCreate"
      >
        新增资产
      </el-button>
    </el-card>

    <!-- 台账表格 -->
    <el-card shadow="never">
      <el-table
        v-loading="loading"
        :data="rows"
        stripe
      >
        <el-table-column
          prop="assetNo"
          label="资产编号"
          width="130"
        />
        <el-table-column
          prop="name"
          label="名称"
          min-width="120"
        />
        <el-table-column
          prop="categoryName"
          label="分类"
          width="100"
        />
        <el-table-column
          label="品牌型号"
          min-width="140"
        >
          <template #default="{ row }">
            {{ [row.brand, row.model].filter(Boolean).join(' ') || '—' }}
          </template>
        </el-table-column>
        <el-table-column
          label="状态"
          width="100"
        >
          <template #default="{ row }">
            <el-tag :type="statusTagType(row.status)">
              {{ ASSET_STATUS[row.status] || row.status }}
            </el-tag>
          </template>
        </el-table-column>
        <el-table-column
          prop="deptName"
          label="归属部门"
          width="110"
        />
        <el-table-column
          prop="userName"
          label="使用人"
          width="90"
        />
        <el-table-column
          prop="location"
          label="存放位置"
          width="120"
        />
        <el-table-column
          label="单价"
          width="90"
        >
          <template #default="{ row }">
            {{ row.price != null ? '¥' + row.price : '—' }}
          </template>
        </el-table-column>
        <el-table-column
          label="操作"
          width="230"
          fixed="right"
        >
          <template #default="{ row }">
            <el-button
              link
              type="primary"
              @click="openEdit(row)"
            >
              编辑
            </el-button>
            <el-button
              link
              type="warning"
              @click="openTransfer(row)"
            >
              流转
            </el-button>
            <el-button
              link
              @click="openTimeline(row)"
            >
              时间线
            </el-button>
            <el-button
              link
              type="danger"
              @click="onDelete(row)"
            >
              删除
            </el-button>
          </template>
        </el-table-column>
      </el-table>
      <el-pagination
        class="pager"
        layout="total, prev, pager, next"
        :total="total"
        :page-size="query.pageSize"
        :current-page="query.pageNo"
        @current-change="(p:number) => { query.pageNo = p; load() }"
      />
    </el-card>

    <!-- 新增/编辑 -->
    <el-dialog
      v-model="formVisible"
      :title="form.id ? '编辑资产' : '新增资产'"
      width="640px"
    >
      <el-form
        :model="form"
        label-width="90px"
      >
        <el-form-item
          label="资产编号"
          required
        >
          <el-input
            v-model="form.assetNo"
            :disabled="!!form.id"
            placeholder="如 IT-LAP-0002"
          />
        </el-form-item>
        <el-form-item
          label="名称"
          required
        >
          <el-input v-model="form.name" />
        </el-form-item>
        <el-form-item label="分类">
          <el-select
            v-model="form.categoryId"
            placeholder="选择分类"
            clearable
            style="width: 100%"
            @change="onCategoryChange"
          >
            <el-option
              v-for="c in categories"
              :key="c.id"
              :label="c.name"
              :value="c.id"
            />
          </el-select>
        </el-form-item>
        <el-form-item label="品牌/型号">
          <el-input
            v-model="form.brand"
            placeholder="品牌"
            style="width: 48%; margin-right: 4%"
          />
          <el-input
            v-model="form.model"
            placeholder="型号"
            style="width: 48%"
          />
        </el-form-item>
        <el-form-item label="规格/序列号">
          <el-input
            v-model="form.spec"
            placeholder="规格"
            style="width: 48%; margin-right: 4%"
          />
          <el-input
            v-model="form.sn"
            placeholder="序列号"
            style="width: 48%"
          />
        </el-form-item>
        <el-form-item label="采购">
          <el-date-picker
            v-model="form.purchaseDate"
            type="date"
            value-format="YYYY-MM-DD"
            placeholder="采购日期"
            style="width: 48%; margin-right: 4%"
          />
          <el-input-number
            v-model="form.price"
            :min="0"
            placeholder="单价"
            style="width: 48%"
          />
        </el-form-item>
        <el-form-item label="归属/位置">
          <el-input
            v-model="form.deptName"
            placeholder="部门"
            style="width: 48%; margin-right: 4%"
          />
          <el-input
            v-model="form.location"
            placeholder="存放位置"
            style="width: 48%"
          />
        </el-form-item>
        <el-form-item label="保修/年限">
          <el-date-picker
            v-model="form.warrantyUntil"
            type="date"
            value-format="YYYY-MM-DD"
            placeholder="保修截止"
            style="width: 48%; margin-right: 4%"
          />
          <el-input-number
            v-model="form.usefulLifeYears"
            :min="0"
            :max="50"
            placeholder="使用年限(年)"
            controls-position="right"
            style="width: 48%"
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
        <el-button @click="formVisible = false">
          取消
        </el-button>
        <el-button
          type="primary"
          :loading="saving"
          @click="onSave"
        >
          保存
        </el-button>
      </template>
    </el-dialog>

    <!-- 流转 -->
    <el-dialog
      v-model="transferVisible"
      title="资产流转"
      width="480px"
    >
      <el-form
        :model="tf"
        label-width="90px"
      >
        <el-form-item label="当前资产">
          {{ tfAsset?.assetNo }} · {{ tfAsset?.name }}
        </el-form-item>
        <el-form-item
          label="流转行为"
          required
        >
          <el-select
            v-model="tf.action"
            style="width: 100%"
          >
            <el-option
              v-for="(label, val) in ASSET_ACTION"
              :key="val"
              :label="label"
              :value="val"
            />
          </el-select>
        </el-form-item>
        <el-form-item label="目标部门">
          <el-input
            v-model="tf.toDeptName"
            placeholder="调拨/领用目标部门"
          />
        </el-form-item>
        <el-form-item label="使用人">
          <el-input
            v-model="tf.toUserName"
            placeholder="领用/借用人"
          />
        </el-form-item>
        <el-form-item label="备注">
          <el-input
            v-model="tf.remark"
            type="textarea"
            :rows="2"
          />
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="transferVisible = false">
          取消
        </el-button>
        <el-button
          type="primary"
          :loading="saving"
          @click="onTransfer"
        >
          确认流转
        </el-button>
      </template>
    </el-dialog>

    <!-- 时间线 -->
    <el-drawer
      v-model="timelineVisible"
      title="流转时间线"
      size="420px"
    >
      <el-timeline>
        <el-timeline-item
          v-for="t in timeline"
          :key="t.id"
          :timestamp="t.actedAt"
          placement="top"
        >
          <strong>{{ ASSET_ACTION[t.action] || t.action }}</strong>
          <div
            v-if="t.remark"
            class="muted"
          >
            {{ t.remark }}
          </div>
        </el-timeline-item>
        <el-empty
          v-if="!timeline.length"
          description="暂无流转记录"
        />
      </el-timeline>
    </el-drawer>
  </div>
</template>

<script setup lang="ts">
import { ref, reactive, onMounted, computed } from 'vue'
import { ElMessage, ElMessageBox } from 'element-plus'
import { Plus } from '@element-plus/icons-vue'
import { assetApi, ASSET_STATUS, ASSET_ACTION, type Asset, type AssetCategory, type AssetTransfer } from '@/api/asset'

const loading = ref(false)
const saving = ref(false)
const rows = ref<Asset[]>([])
const total = ref(0)
const categories = ref<AssetCategory[]>([])
const stats = ref<any>({})
const alerts = ref<any>({}) // item23 资产预警：闲置/保修/维修到期

const query = reactive({ keyword: '', status: '', pageNo: 1, pageSize: 20 })

const alertSummary = computed(() => {
  const a = alerts.value || {}
  return {
    idle: (a.idleOver90d || []).length,
    warranty: (a.warrantyExpiring || []).length,
    maintain: (a.maintainDue || []).length,
    scrap: (a.scrapDue || []).length,
  }
})
const alertTotal = computed(
  () => alertSummary.value.idle + alertSummary.value.warranty + alertSummary.value.maintain + alertSummary.value.scrap,
)

const statCards = computed(() => {
  const byStatus: Record<string, number> = {}
  for (const s of stats.value.byStatus || []) byStatus[s.status] = s.count
  return [
    { label: '资产总数', value: stats.value.total ?? 0 },
    { label: '总价值(¥)', value: Math.round(stats.value.totalValue ?? 0) },
    { label: '在用', value: byStatus['in_use'] ?? 0 },
    { label: '闲置', value: byStatus['idle'] ?? 0 },
  ]
})

function statusTagType(s: string) {
  return ({ in_use: 'success', idle: 'info', repair: 'warning', borrowed: 'primary', scrapped: 'danger', lost: 'danger' } as Record<string, any>)[s] || 'info'
}

async function load() {
  loading.value = true
  try {
    const page = await assetApi.search({ ...query })
    rows.value = page.records
    total.value = page.total
    stats.value = await assetApi.stats()
    alerts.value = await assetApi.alerts()
  } catch (e) { /* 拦截器已提示 */ } finally { loading.value = false }
}

function resetQuery() {
  query.keyword = ''; query.status = ''; query.pageNo = 1; load()
}

// 新增 / 编辑
const formVisible = ref(false)
const form = reactive<any>({})
function openCreate() {
  Object.keys(form).forEach(k => delete form[k])
  formVisible.value = true
}
function openEdit(row: Asset) {
  Object.assign(form, JSON.parse(JSON.stringify(row)))
  formVisible.value = true
}
function onCategoryChange(id: number) {
  const c = categories.value.find(x => x.id === id)
  form.categoryName = c?.name ?? null
}
async function onSave() {
  if (!form.assetNo || !form.name) { ElMessage.warning('资产编号/名称必填'); return }
  saving.value = true
  try {
    if (form.id) await assetApi.update(form.id, form)
    else await assetApi.create(form)
    ElMessage.success('已保存')
    formVisible.value = false
    load()
  } catch (e) { /* */ } finally { saving.value = false }
}

async function onDelete(row: Asset) {
  try {
    await ElMessageBox.confirm(`确认删除资产「${row.name}」？`, '提示', { type: 'warning' })
    await assetApi.remove(row.id)
    ElMessage.success('已删除')
    load()
  } catch (e) { /* 取消或后端拒绝 */ }
}

// 流转
const transferVisible = ref(false)
const tfAsset = ref<Asset | null>(null)
const tf = reactive<any>({ action: 'claim', toDeptName: '', toUserName: '', remark: '' })
function openTransfer(row: Asset) {
  tfAsset.value = row
  tf.action = 'claim'; tf.toDeptName = ''; tf.toUserName = ''; tf.remark = ''
  transferVisible.value = true
}
async function onTransfer() {
  if (!tfAsset.value) return
  saving.value = true
  try {
    await assetApi.transfer(tfAsset.value.id, { ...tf })
    ElMessage.success('流转成功')
    transferVisible.value = false
    load()
  } catch (e) { /* */ } finally { saving.value = false }
}

// 时间线
const timelineVisible = ref(false)
const timeline = ref<AssetTransfer[]>([])
async function openTimeline(row: Asset) {
  timelineVisible.value = true
  timeline.value = await assetApi.timeline(row.id)
}

onMounted(async () => {
  categories.value = await assetApi.categories().catch(() => [])
  load()
})
</script>

<style scoped>
.asset-page { display: flex; flex-direction: column; gap: 14px; }
.stat-cards { display: grid; grid-template-columns: repeat(4, 1fr); gap: 14px; }
.stat-card { text-align: center; }
.stat-val { font-size: 26px; font-weight: 700; color: var(--el-color-primary); }
.stat-label { color: var(--el-text-color-secondary); margin-top: 4px; }
.toolbar { display: flex; }
.toolbar :deep(.el-card__body) { display: flex; gap: 10px; align-items: center; flex-wrap: wrap; }
.pager { margin-top: 12px; justify-content: flex-end; }
.muted { color: var(--el-text-color-secondary); font-size: 12px; }
</style>
