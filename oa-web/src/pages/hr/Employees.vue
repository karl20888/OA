<template>
  <div class="hr-page">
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

    <!-- 合同到期提醒 -->
    <el-alert
      v-if="expiring.length"
      type="warning"
      :closable="false"
      show-icon
      class="expire-alert"
    >
      <template #title>
        <span>合同 90 天内到期：{{ expiring.length }} 份 —— </span>
        <span
          v-for="(c, i) in expiring.slice(0, 5)"
          :key="c.id"
        >
          {{ c.empName || c.contractNo }}（{{ c.endDate }}）{{ i < Math.min(4, expiring.length - 1) ? '、' : '' }}
        </span>
      </template>
    </el-alert>

    <el-card
      shadow="never"
      class="toolbar"
    >
      <el-input
        v-model="query.keyword"
        placeholder="工号 / 姓名 / 手机"
        clearable
        style="width: 220px"
        @keyup.enter="load"
      />
      <el-select
        v-model="query.status"
        placeholder="全部状态"
        clearable
        style="width: 140px"
      >
        <el-option
          v-for="(label, val) in EMP_STATUS"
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
        新增员工
      </el-button>
      <!-- 批量导入/导出（P3-F2 / item12）-->
      <el-button
        :icon="Upload"
        @click="triggerImport"
      >
        导入
      </el-button>
      <el-button
        :icon="Download"
        @click="exportCsv"
      >
        导出
      </el-button>
      <input
        ref="fileInput"
        type="file"
        accept=".csv,text/csv"
        style="display: none"
        @change="onImportFile"
      >
    </el-card>

    <el-card shadow="never">
      <el-table
        v-loading="loading"
        :data="rows"
        stripe
      >
        <el-table-column
          prop="empNo"
          label="工号"
          width="120"
        />
        <el-table-column
          prop="realName"
          label="姓名"
          width="100"
        />
        <el-table-column
          label="性别"
          width="70"
        >
          <template #default="{ row }">
            {{ row.gender === 2 ? '女' : row.gender === 1 ? '男' : '—' }}
          </template>
        </el-table-column>
        <el-table-column
          prop="idCard"
          label="身份证(脱敏)"
          width="160"
        />
        <el-table-column
          prop="phone"
          label="手机"
          width="130"
        />
        <el-table-column
          prop="deptName"
          label="部门"
          width="120"
        />
        <el-table-column
          prop="position"
          label="岗位"
          width="120"
        />
        <el-table-column
          prop="hireDate"
          label="入职日期"
          width="120"
        />
        <el-table-column
          label="状态"
          width="90"
        >
          <template #default="{ row }">
            <el-tag :type="row.status === 'active' ? 'success' : row.status === 'left' ? 'info' : 'warning'">
              {{ EMP_STATUS[row.status] || row.status }}
            </el-tag>
          </template>
        </el-table-column>
        <el-table-column
          label="操作"
          width="160"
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
              @click="openContracts(row)"
            >
              合同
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

    <!-- 培训 / 奖惩 / 考勤（item20/21/17）-->
    <el-card shadow="never">
      <el-tabs
        v-model="hrTab"
        @tab-change="onHrTab"
      >
        <!-- 培训管理 -->
        <el-tab-pane
          label="培训管理"
          name="train"
        >
          <div class="bar">
            <el-button
              type="success"
              :icon="Plus"
              @click="openTrain"
            >
              发布培训
            </el-button>
            <span class="muted">发布 → 报名 → 签到 → 考核</span>
          </div>
          <el-table
            v-loading="loading"
            :data="trainings"
            stripe
          >
            <el-table-column
              prop="name"
              label="培训名称"
              min-width="160"
            />
            <el-table-column
              prop="category"
              label="类别"
              width="100"
            />
            <el-table-column
              prop="trainDate"
              label="日期"
              width="120"
            />
            <el-table-column
              prop="trainer"
              label="讲师"
              width="100"
            />
            <el-table-column
              label="操作"
              width="220"
              fixed="right"
            >
              <template #default="{ row }">
                <el-button
                  link
                  type="primary"
                  @click="trainAction(row, 'enroll')"
                >
                  报名
                </el-button>
                <el-button
                  link
                  type="primary"
                  @click="trainAction(row, 'signin')"
                >
                  签到
                </el-button>
                <el-button
                  link
                  type="primary"
                  @click="trainAction(row, 'exam')"
                >
                  考核
                </el-button>
              </template>
            </el-table-column>
          </el-table>
        </el-tab-pane>
        <!-- 奖惩管理 -->
        <el-tab-pane
          label="奖惩管理"
          name="reward"
        >
          <div class="bar">
            <el-button
              type="success"
              :icon="Plus"
              @click="openReward"
            >
              新增奖惩
            </el-button>
          </div>
          <el-table
            v-loading="loading"
            :data="rewards"
            stripe
          >
            <el-table-column
              prop="empName"
              label="员工"
              width="100"
            />
            <el-table-column
              label="类型"
              width="80"
            >
              <template #default="{ row }">
                <el-tag :type="row.type === 'reward' ? 'success' : 'danger'">
                  {{ row.type === 'reward' ? '奖励' : '惩罚' }}
                </el-tag>
              </template>
            </el-table-column>
            <el-table-column
              prop="title"
              label="事由"
              min-width="160"
            />
            <el-table-column
              prop="amount"
              label="金额"
              width="90"
            />
            <el-table-column
              label="状态"
              width="90"
            >
              <template #default="{ row }">
                <el-tag :type="row.status === 'effective' ? 'success' : 'warning'">
                  {{ row.status === 'effective' ? '已生效' : '待审批' }}
                </el-tag>
              </template>
            </el-table-column>
            <el-table-column
              label="操作"
              width="100"
              fixed="right"
            >
              <template #default="{ row }">
                <el-button
                  v-if="row.status !== 'effective'"
                  link
                  type="success"
                  @click="approveRw(row)"
                >
                  审批
                </el-button>
              </template>
            </el-table-column>
          </el-table>
        </el-tab-pane>
        <!-- 考勤管理 -->
        <el-tab-pane
          label="考勤管理"
          name="att"
        >
          <div class="bar">
            <el-button
              type="primary"
              @click="doPunch"
            >
              我要打卡
            </el-button>
            <el-date-picker
              v-model="attMonth"
              type="month"
              value-format="YYYY-MM"
              placeholder="选月份"
              @change="loadAtt"
            />
            <span class="muted">上/下班打卡（当日合并）· 月度报表 · 异常申诉</span>
          </div>
          <el-descriptions
            v-if="attMonthly"
            :column="4"
            border
            size="small"
            class="bar"
          >
            <el-descriptions-item
              v-for="s in attMonthly.byStatus || []"
              :key="s.status"
              :label="attStatus(s.status)"
            >
              {{ s.days }} 天
            </el-descriptions-item>
          </el-descriptions>
          <el-table
            v-loading="loading"
            :data="attRows"
            stripe
          >
            <el-table-column
              prop="empName"
              label="员工"
              width="100"
            />
            <el-table-column
              prop="workDate"
              label="日期"
              width="120"
            />
            <el-table-column
              prop="clockIn"
              label="上班"
              width="170"
            />
            <el-table-column
              prop="clockOut"
              label="下班"
              width="170"
            />
            <el-table-column
              prop="status"
              label="状态"
              width="90"
            />
          </el-table>
        </el-tab-pane>
      </el-tabs>
    </el-card>

    <!-- 新增/编辑员工 -->
    <el-dialog
      v-model="formVisible"
      :title="form.id ? '编辑员工' : '新增员工'"
      width="640px"
    >
      <el-form
        :model="form"
        label-width="90px"
      >
        <el-form-item
          label="工号"
          required
        >
          <el-input
            v-model="form.empNo"
            :disabled="!!form.id"
          />
        </el-form-item>
        <el-form-item
          label="姓名"
          required
        >
          <el-input v-model="form.realName" />
        </el-form-item>
        <el-form-item label="性别">
          <el-radio-group v-model="form.gender">
            <el-radio :value="1">
              男
            </el-radio><el-radio :value="2">
              女
            </el-radio>
          </el-radio-group>
        </el-form-item>
        <el-form-item label="身份证">
          <el-input
            v-model="form.idCard"
            placeholder="仅 HR 录入，列表脱敏显示"
          />
        </el-form-item>
        <el-form-item label="手机/邮箱">
          <el-input
            v-model="form.phone"
            placeholder="手机"
            style="width: 48%; margin-right: 4%"
          />
          <el-input
            v-model="form.email"
            placeholder="邮箱"
            style="width: 48%"
          />
        </el-form-item>
        <el-form-item label="学历/院校">
          <el-input
            v-model="form.education"
            placeholder="学历"
            style="width: 48%; margin-right: 4%"
          />
          <el-input
            v-model="form.school"
            placeholder="毕业院校"
            style="width: 48%"
          />
        </el-form-item>
        <el-form-item label="部门/岗位">
          <el-input
            v-model="form.deptName"
            placeholder="部门"
            style="width: 48%; margin-right: 4%"
          />
          <el-input
            v-model="form.position"
            placeholder="岗位"
            style="width: 48%"
          />
        </el-form-item>
        <el-form-item label="入职日期">
          <el-date-picker
            v-model="form.hireDate"
            type="date"
            value-format="YYYY-MM-DD"
            style="width: 100%"
          />
        </el-form-item>
        <el-form-item label="紧急联系人">
          <el-input v-model="form.emergencyContact" />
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

    <!-- 员工合同 -->
    <el-drawer
      v-model="contractVisible"
      :title="`${curEmp?.realName || ''} 的合同`"
      size="560px"
    >
      <el-button
        type="success"
        size="small"
        :icon="Plus"
        style="margin-bottom: 10px"
        @click="openAddContract"
      >
        新增合同
      </el-button>
      <el-table
        :data="contracts"
        size="small"
      >
        <el-table-column
          prop="contractNo"
          label="合同编号"
        />
        <el-table-column
          label="类型"
          width="100"
        >
          <template #default="{ row }">
            {{ CONTRACT_TYPE[row.type] || row.type }}
          </template>
        </el-table-column>
        <el-table-column
          prop="endDate"
          label="到期"
          width="110"
        />
        <el-table-column
          prop="status"
          label="状态"
          width="80"
        />
        <el-table-column
          label="操作"
          width="70"
        >
          <template #default="{ row }">
            <el-button
              link
              type="danger"
              @click="delContract(row)"
            >
              删除
            </el-button>
          </template>
        </el-table-column>
      </el-table>
    </el-drawer>

    <el-dialog
      v-model="contractFormVisible"
      title="新增合同"
      width="460px"
    >
      <el-form
        :model="cForm"
        label-width="90px"
      >
        <el-form-item
          label="合同编号"
          required
        >
          <el-input v-model="cForm.contractNo" />
        </el-form-item>
        <el-form-item label="类型">
          <el-select
            v-model="cForm.type"
            style="width: 100%"
          >
            <el-option
              v-for="(label, val) in CONTRACT_TYPE"
              :key="val"
              :label="label"
              :value="val"
            />
          </el-select>
        </el-form-item>
        <el-form-item label="起止">
          <el-date-picker
            v-model="cForm.startDate"
            type="date"
            value-format="YYYY-MM-DD"
            placeholder="开始"
            style="width: 48%; margin-right: 4%"
          />
          <el-date-picker
            v-model="cForm.endDate"
            type="date"
            value-format="YYYY-MM-DD"
            placeholder="到期"
            style="width: 48%"
          />
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="contractFormVisible = false">
          取消
        </el-button>
        <el-button
          type="primary"
          @click="onSaveContract"
        >
          保存
        </el-button>
      </template>
    </el-dialog>
  </div>
</template>

<script setup lang="ts">
import { ref, reactive, onMounted, computed } from 'vue'
import { ElMessage, ElMessageBox } from 'element-plus'
import { Plus, Upload, Download } from '@element-plus/icons-vue'
import { hrApi, EMP_STATUS, CONTRACT_TYPE, type Employee, type Contract } from '@/api/hr'

const loading = ref(false)
const saving = ref(false)
const rows = ref<Employee[]>([])
const total = ref(0)
const stats = ref<any>({})
const expiring = ref<Contract[]>([])
const query = reactive({ keyword: '', status: '', pageNo: 1, pageSize: 20 })

const statCards = computed(() => [
  { label: '员工总数', value: stats.value.empTotal ?? 0 },
  { label: '在职', value: stats.value.active ?? 0 },
  { label: '合同将到期', value: stats.value.contractExpiring ?? 0 },
  { label: '培训计划', value: stats.value.trainings ?? 0 },
])

async function load() {
  loading.value = true
  try {
    const page = await hrApi.searchEmployees({ ...query })
    rows.value = page.records
    total.value = page.total
    stats.value = await hrApi.stats()
    expiring.value = await hrApi.expiringContracts().catch(() => [])
  } catch (e) { /* */ } finally { loading.value = false }
}

// ── 批量导入 / 导出（P3-F2 / item12）──
// 导出：当前列表生成 CSV（带 BOM 防 Excel 中文乱码）。
const EXPORT_COLS: { key: keyof Employee; label: string }[] = [
  { key: 'empNo', label: '工号' }, { key: 'realName', label: '姓名' },
  { key: 'phone', label: '手机' }, { key: 'email', label: '邮箱' },
  { key: 'deptName', label: '部门' }, { key: 'position', label: '岗位' },
  { key: 'hireDate', label: '入职日期' },
]
function csvCell(v: unknown): string {
  const s = String(v ?? '')
  return /[",\n]/.test(s) ? `"${s.replace(/"/g, '""')}"` : s
}
function exportCsv() {
  const header = EXPORT_COLS.map(c => c.label).join(',')
  const lines = rows.value.map(r => EXPORT_COLS.map(c => csvCell((r as any)[c.key])).join(','))
  const csv = '﻿' + [header, ...lines].join('\n')
  const url = URL.createObjectURL(new Blob([csv], { type: 'text/csv;charset=utf-8' }))
  const a = document.createElement('a')
  a.href = url
  a.download = `员工档案_${new Date().toISOString().slice(0, 10)}.csv`
  a.click()
  URL.revokeObjectURL(url)
}
// 导入：前端解析 CSV（首行表头按上面的中文列名映射回字段），逐行提交后端批量建档。
const fileInput = ref<HTMLInputElement>()
function triggerImport() { fileInput.value?.click() }
async function onImportFile(e: Event) {
  const file = (e.target as HTMLInputElement).files?.[0]
  if (!file) return
  const text = await file.text()
  ;(e.target as HTMLInputElement).value = '' // 允许重复选同文件
  const lines = text.replace(/\r/g, '').split('\n').filter(l => l.trim())
  if (lines.length < 2) { ElMessage.warning('CSV 为空或缺少数据行'); return }
  const headers = lines[0].split(',').map(h => h.trim())
  const labelToKey = new Map(EXPORT_COLS.map(c => [c.label, c.key]))
  const parsed: Partial<Employee>[] = lines.slice(1).map(line => {
    const cells = line.split(',')
    const row: any = {}
    headers.forEach((h, i) => {
      const key = labelToKey.get(h)
      if (key) row[key] = (cells[i] ?? '').trim()
    })
    return row
  }).filter(r => r.empNo && r.realName)
  if (!parsed.length) { ElMessage.warning('未解析到有效行（需含工号/姓名列）'); return }
  try {
    const r = await hrApi.importEmployees(parsed)
    ElMessage.success(`导入完成：新增 ${r.imported}，跳过 ${r.skipped}`)
    load()
  } catch (err) { /* 拦截器提示 */ }
}
function resetQuery() { query.keyword = ''; query.status = ''; query.pageNo = 1; load() }

const formVisible = ref(false)
const form = reactive<any>({})
function openCreate() { Object.keys(form).forEach(k => delete form[k]); form.gender = 1; formVisible.value = true }
function openEdit(row: Employee) { Object.assign(form, JSON.parse(JSON.stringify(row))); form.idCard = ''; formVisible.value = true }
async function onSave() {
  if (!form.empNo || !form.realName) { ElMessage.warning('工号/姓名必填'); return }
  saving.value = true
  try {
    if (form.id) await hrApi.updateEmployee(form.id, form)
    else await hrApi.createEmployee(form)
    ElMessage.success('已保存'); formVisible.value = false; load()
  } catch (e) { /* */ } finally { saving.value = false }
}
async function onDelete(row: Employee) {
  try {
    await ElMessageBox.confirm(`确认删除员工「${row.realName}」？`, '提示', { type: 'warning' })
    await hrApi.removeEmployee(row.id); ElMessage.success('已删除'); load()
  } catch (e) { /* */ }
}

// 合同
const contractVisible = ref(false)
const curEmp = ref<Employee | null>(null)
const contracts = ref<Contract[]>([])
async function openContracts(row: Employee) {
  curEmp.value = row; contractVisible.value = true
  contracts.value = await hrApi.contracts(row.id)
}
const contractFormVisible = ref(false)
const cForm = reactive<any>({ type: 'labor' })
function openAddContract() {
  Object.keys(cForm).forEach(k => delete cForm[k]); cForm.type = 'labor'; contractFormVisible.value = true
}
async function onSaveContract() {
  if (!curEmp.value || !cForm.contractNo) { ElMessage.warning('合同编号必填'); return }
  await hrApi.createContract({ ...cForm, employeeId: curEmp.value.id, empName: curEmp.value.realName })
  ElMessage.success('已新增'); contractFormVisible.value = false
  contracts.value = await hrApi.contracts(curEmp.value.id); load()
}
async function delContract(row: Contract) {
  await hrApi.removeContract(row.id); ElMessage.success('已删除')
  if (curEmp.value) contracts.value = await hrApi.contracts(curEmp.value.id)
  load()
}

// ── 培训 / 奖惩 / 考勤（item20/21/17）──
const hrTab = ref('train')
const trainings = ref<any[]>([])
const rewards = ref<any[]>([])
const attMonth = ref('')
const attMonthly = ref<any>(null)
const attRows = ref<any[]>([])
function onHrTab(name: string) {
  if (name === 'train') loadTrainings()
  else if (name === 'reward') loadRewards()
  else if (name === 'att') loadAtt()
}
async function loadTrainings() { loading.value = true; try { trainings.value = await hrApi.trainings() } finally { loading.value = false } }
async function loadRewards() { loading.value = true; try { rewards.value = await hrApi.rewards() } finally { loading.value = false } }
async function openTrain() {
  const { value } = await ElMessageBox.prompt('培训名称', '发布培训').catch(() => ({ value: null }))
  if (!value) return
  await hrApi.createTraining({ name: value }); ElMessage.success('已发布'); loadTrainings()
}
async function trainAction(row: any, mode: 'enroll' | 'signin' | 'exam') {
  const { value: eid } = await ElMessageBox.prompt('员工 ID', mode === 'enroll' ? '报名' : mode === 'signin' ? '签到' : '考核', { inputPattern: /^\d+$/, inputErrorMessage: '请输入员工ID' }).catch(() => ({ value: null }))
  if (!eid) return
  try {
    if (mode === 'enroll') { await hrApi.enrollTraining(row.id, { employeeId: Number(eid) }); ElMessage.success('报名成功') }
    else if (mode === 'signin') { await hrApi.signinTraining(row.id, { employeeId: Number(eid) }); ElMessage.success('签到成功') }
    else {
      const { value: score } = await ElMessageBox.prompt('考核成绩(0-100)', '考核', { inputPattern: /^(100|\d{1,2})$/, inputErrorMessage: '0-100' }).catch(() => ({ value: null }))
      if (score == null) return
      const r = await hrApi.examTraining(row.id, { employeeId: Number(eid), score: Number(score) })
      ElMessage.success(`考核录入，${r.pass ? '通过' : '未通过'}`)
    }
  } catch { /* 拦截器提示 */ }
}
async function openReward() {
  const { value } = await ElMessageBox.prompt('奖惩事由（默认奖励，员工 ID=1）', '新增奖惩').catch(() => ({ value: null }))
  if (!value) return
  await hrApi.createReward({ employeeId: 1, type: 'reward', title: value }); ElMessage.success('已新增（待审批）'); loadRewards()
}
async function approveRw(row: any) { await hrApi.approveReward(row.id); ElMessage.success('已审批生效'); loadRewards() }
function attStatus(s: string) { return ({ normal: '正常', late: '迟到', early: '早退', absent: '缺勤', leave: '请假', overtime: '加班' } as any)[s] || s }
async function doPunch() {
  const { value: eid } = await ElMessageBox.prompt('员工 ID', '打卡', { inputValue: '1', inputPattern: /^\d+$/ }).catch(() => ({ value: null }))
  if (!eid) return
  const r = await hrApi.punch({ employeeId: Number(eid) }); ElMessage.success(r.action); loadAtt()
}
async function loadAtt() {
  loading.value = true
  try {
    attRows.value = await hrApi.attendanceSearch()
    if (attMonth.value) attMonthly.value = await hrApi.attendanceMonthly(attMonth.value)
  } finally { loading.value = false }
}

onMounted(() => {
  load()
  loadTrainings()
})
</script>

<style scoped>
.hr-page { display: flex; flex-direction: column; gap: 14px; }
.stat-cards { display: grid; grid-template-columns: repeat(4, 1fr); gap: 14px; }
.stat-card { text-align: center; }
.stat-val { font-size: 26px; font-weight: 700; color: var(--el-color-primary); }
.stat-label { color: var(--el-text-color-secondary); margin-top: 4px; }
.toolbar :deep(.el-card__body) { display: flex; gap: 10px; align-items: center; flex-wrap: wrap; }
.pager { margin-top: 12px; justify-content: flex-end; }
</style>
