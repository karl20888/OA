<template>
  <div class="companies-page">
    <header class="page-header">
      <h2 class="page-title">
        公司管理
      </h2>
      <p class="page-subtitle">
        集团 · 子公司 · 分公司 · 研究院 · 筹备处（W3a 已对接 Rust 后端）
      </p>
    </header>

    <div class="toolbar oa-card">
      <div class="tb-left">
        <el-button
          type="primary"
          :icon="Plus"
          @click="openCreate"
        >
          新增公司
        </el-button>
        <el-button
          :icon="Refresh"
          plain
          @click="reload"
        >
          刷新
        </el-button>
      </div>
      <div class="tb-right">
        <el-radio-group
          v-model="view"
          size="small"
        >
          <el-radio-button value="card">
            卡片
          </el-radio-button>
          <el-radio-button value="tree">
            组织树
          </el-radio-button>
        </el-radio-group>
      </div>
    </div>

    <div
      v-if="view === 'card'"
      v-loading="loading"
      class="card-grid"
    >
      <div
        v-for="c in companies"
        :key="c.id"
        class="comp-card oa-card"
      >
        <div
          class="cc-head"
          :style="{ background: bgOf(c) }"
        >
          <div class="cc-logo">
            {{ c.shortName || c.compName[0] }}
          </div>
          <div>
            <div class="cc-name">
              {{ c.compName }}
            </div>
            <div class="cc-code">
              {{ typeLabel(c.compType) }}
            </div>
          </div>
          <div class="cc-status">
            <el-tag
              :type="c.status === 1 ? 'success' : 'info'"
              effect="dark"
            >
              {{ c.status === 1 ? '运营中' : '已停用' }}
            </el-tag>
          </div>
        </div>
        <div class="cc-meta">
          <div class="m">
            <el-icon><User /></el-icon> 法人 <strong>{{ c.legalPerson || '—' }}</strong>
          </div>
          <div class="m">
            <el-icon><Phone /></el-icon> {{ c.contactTel || '—' }}
          </div>
          <div
            class="m"
            style="grid-column: 1/-1"
          >
            <el-icon><Location /></el-icon> {{ c.address || '—' }}
          </div>
        </div>
        <div class="cc-footer">
          <el-button
            size="small"
            link
            @click="openEdit(c)"
          >
            编辑
          </el-button>
          <el-button
            size="small"
            link
            @click="onShowTree(c)"
          >
            查看组织
          </el-button>
          <el-button
            size="small"
            link
            type="danger"
            @click="del(c)"
          >
            删除
          </el-button>
        </div>
      </div>
    </div>

    <div
      v-else
      v-loading="loading"
      class="tree-list"
    >
      <div
        v-for="c in companies"
        :key="c.id"
        class="oa-card tree-card"
      >
        <div class="oa-card-header">
          <div>
            <div class="title">
              {{ c.compName }}
            </div>
            <div class="subtitle">
              {{ typeLabel(c.compType) }} · 共 {{ deptCountOf(c.id) }} 个部门
            </div>
          </div>
        </div>
        <el-tree
          :data="deptTrees[c.id] || []"
          :props="{ label: 'deptName', children: 'children' }"
          default-expand-all
          node-key="id"
        >
          <template #default="{ data }">
            <div class="tree-node">
              <el-icon :size="14">
                <OfficeBuilding />
              </el-icon>
              <span class="tn-name">{{ data.deptName }}</span>
              <span class="tn-code">{{ data.deptCode }}</span>
              <span
                v-if="data.leaderName"
                class="tn-leader"
              >负责人：{{ data.leaderName }}</span>
            </div>
          </template>
        </el-tree>
      </div>
    </div>

    <el-dialog
      v-model="formOpen"
      :title="editId ? '编辑公司' : '新增公司'"
      width="540px"
      destroy-on-close
    >
      <el-form
        ref="formRef"
        :model="form"
        :rules="rules"
        label-width="92px"
      >
        <el-form-item
          label="公司名"
          prop="compName"
        >
          <el-input v-model="form.compName" />
        </el-form-item>
        <el-form-item label="简称">
          <el-input v-model="form.shortName" />
        </el-form-item>
        <el-form-item label="类型">
          <el-select
            v-model="form.compType"
            style="width:100%"
          >
            <el-option
              label="集团"
              :value="0"
            />
            <el-option
              label="子公司"
              :value="1"
            />
            <el-option
              label="分公司"
              :value="2"
            />
            <el-option
              label="研究院"
              :value="3"
            />
            <el-option
              label="筹备处"
              :value="4"
            />
          </el-select>
        </el-form-item>
        <el-form-item label="法人">
          <el-input v-model="form.legalPerson" />
        </el-form-item>
        <el-form-item label="地址">
          <el-input v-model="form.address" />
        </el-form-item>
        <el-form-item label="联系人">
          <el-input v-model="form.contact" />
        </el-form-item>
        <el-form-item
          label="联系电话"
          prop="contactTel"
        >
          <el-input v-model="form.contactTel" />
        </el-form-item>
        <el-form-item label="状态">
          <el-switch
            v-model="form.status"
            :active-value="1"
            :inactive-value="0"
            active-text="启用"
            inactive-text="禁用"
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
import { ref, reactive, onActivated } from 'vue'
import { ElMessage, ElMessageBox, type FormInstance, type FormRules } from 'element-plus'
import { Plus, Refresh, User, Phone, Location, OfficeBuilding } from '@element-plus/icons-vue'
import { orgApi, type CompanyDTO, type DeptDTO } from '@/api/org'

const view = ref<'card' | 'tree'>('card')
const loading = ref(false)
const companies = ref<CompanyDTO[]>([])
const deptTrees = reactive<Record<string, DeptDTO[]>>({})

const BG_PALETTE = [
  'linear-gradient(135deg,#2563eb,#06b6d4)',
  'linear-gradient(135deg,#8b5cf6,#ec4899)',
  'linear-gradient(135deg,#10b981,#34d399)',
  'linear-gradient(135deg,#f59e0b,#ef4444)',
  'linear-gradient(135deg,#06b6d4,#0891b2)',
  'linear-gradient(135deg,#94a3b8,#64748b)',
]
function bgOf(c: CompanyDTO) {
  return BG_PALETTE[Number(c.id) % BG_PALETTE.length]
}
const TYPE_LABEL = ['集团', '子公司', '分公司', '研究院', '筹备处']
function typeLabel(t: number) { return TYPE_LABEL[t] || '未知' }

async function reload() {
  loading.value = true
  try {
    companies.value = await orgApi.listCompanies()
    await Promise.all(companies.value.map(async c => {
      deptTrees[c.id] = await orgApi.deptTree(Number(c.id))
    }))
  } finally {
    loading.value = false
  }
}
function deptCountOf(cid: string): number {
  let n = 0
  const walk = (xs: DeptDTO[]) => xs.forEach(x => { n++; walk(x.children || []) })
  walk(deptTrees[cid] || [])
  return n
}
async function onShowTree(c: CompanyDTO) {
  if (!deptTrees[c.id]) deptTrees[c.id] = await orgApi.deptTree(Number(c.id))
  view.value = 'tree'
}

const formOpen = ref(false)
const editId = ref<string>('')
const formRef = ref<FormInstance>()
const submitting = ref(false)
const form = reactive({
  compName: '', shortName: '', compType: 1,
  legalPerson: '', address: '', contact: '', contactTel: '', remark: '', status: 1,
})
const rules: FormRules = {
  compName: [{ required: true, min: 1, max: 128, message: '必填', trigger: 'blur' }],
  contactTel: [{
    validator: (_rule, value, callback) => {
      if (!value) return callback()
      if (/^(1[3-9]\d{9}|0\d{2,3}-?\d{7,8})$/.test(value)) return callback()
      callback(new Error('请输入正确的手机或座机号'))
    },
    trigger: 'blur',
  }],
}
function clear() {
  Object.assign(form, { compName: '', shortName: '', compType: 1, legalPerson: '', address: '', contact: '', contactTel: '', remark: '', status: 1 })
}
function openCreate() { editId.value = ''; clear(); formOpen.value = true }
function openEdit(c: CompanyDTO) {
  editId.value = c.id
  Object.assign(form, {
    compName: c.compName, shortName: c.shortName || '',
    compType: c.compType, legalPerson: c.legalPerson || '', address: c.address || '',
    contact: c.contact || '', contactTel: c.contactTel || '', remark: c.remark || '',
    status: c.status,
  })
  formOpen.value = true
}
async function submit() {
  const ok = await formRef.value?.validate().catch(() => false)
  if (!ok) return
  submitting.value = true
  try {
    if (editId.value) {
      await orgApi.updateCompany(editId.value, {
        compName: form.compName, shortName: form.shortName,
        legalPerson: form.legalPerson, address: form.address,
        contact: form.contact, contactTel: form.contactTel, remark: form.remark,
        status: form.status,
      })
      ElMessage.success('已保存')
    } else {
      await orgApi.createCompany({ ...form })
      ElMessage.success(`已创建公司 ${form.compName}`)
    }
    formOpen.value = false
    reload()
  } finally {
    submitting.value = false
  }
}
async function del(c: CompanyDTO) {
  try {
    await ElMessageBox.confirm(`确认删除公司「${c.compName}」？此操作不可恢复`, '删除确认', { type: 'warning', confirmButtonText: '确认删除', cancelButtonText: '取消' })
  } catch { return }
  await orgApi.deleteCompany(c.id)
  ElMessage.success(`已删除 ${c.compName}`)
  reload()
}

onActivated(reload)
</script>

<style scoped lang="scss">
@use '@/styles/variables.scss' as *;

.companies-page { display: flex; flex-direction: column; gap: $sp-5; }
.toolbar {
  display: flex; justify-content: space-between; align-items: center;
  padding: $sp-3 $sp-5;
}
.card-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(360px, 1fr));
  gap: $sp-4;
}
.comp-card { display: flex; flex-direction: column; overflow: hidden; }
.cc-head {
  padding: $sp-4 $sp-5; color: #fff;
  display: flex; gap: $sp-3; align-items: center;
  .cc-logo {
    width: 48px; height: 48px; border-radius: $radius-md;
    background: rgba(255,255,255,0.18); backdrop-filter: blur(8px);
    display: grid; place-items: center;
    font-size: $fs-lg; font-weight: 700;
  }
  .cc-name { font-size: $fs-md; font-weight: 600; }
  .cc-code { font-size: $fs-xs; opacity: 0.85; margin-top: 2px; }
  .cc-status { margin-left: auto; }
}
.cc-meta {
  padding: $sp-4 $sp-5;
  display: grid; grid-template-columns: 1fr 1fr; gap: $sp-3;
  .m { display: flex; align-items: center; gap: $sp-2; font-size: $fs-sm; color: $text-secondary;
    strong { color: $text-primary; }
  }
}
.cc-footer {
  display: flex; padding: $sp-2 $sp-5 $sp-3;
  border-top: 1px solid $border-light; gap: $sp-2;
}
.tree-list { display: flex; flex-direction: column; gap: $sp-4; }
.tree-card { padding: 0; }
.tree-card :deep(.el-tree) { padding: $sp-3 $sp-5 $sp-4; }
.tree-card :deep(.el-tree-node__content) { height: 32px; }
.tree-node {
  display: flex; align-items: center; gap: $sp-3; flex: 1;
  .tn-name { color: $text-primary; font-weight: 500; }
  .tn-code { color: $text-tertiary; font-size: $fs-xs; }
  .tn-leader { color: $text-tertiary; font-size: $fs-xs; margin-left: auto; }
}
</style>
