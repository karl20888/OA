<template>
  <div class="doc-page">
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

    <el-card shadow="never">
      <el-tabs
        v-model="tab"
        @tab-change="onTab"
      >
        <!-- 发文 -->
        <el-tab-pane
          label="发文管理"
          name="out"
        >
          <div class="bar">
            <el-input
              v-model="outQuery.keyword"
              placeholder="文号 / 标题"
              clearable
              style="width: 220px"
              @keyup.enter="loadOut"
            />
            <el-button
              type="primary"
              @click="loadOut"
            >
              查询
            </el-button>
            <el-button
              type="success"
              :icon="Plus"
              @click="openOutCreate"
            >
              拟稿发文
            </el-button>
          </div>
          <el-table
            v-loading="loading"
            :data="outRows"
            stripe
          >
            <el-table-column
              prop="docNo"
              label="文号"
              width="190"
            />
            <el-table-column
              prop="title"
              label="标题"
              min-width="180"
            />
            <el-table-column
              prop="category"
              label="类别"
              width="90"
            />
            <el-table-column
              label="状态"
              width="90"
            >
              <template #default="{ row }">
                <el-tag :type="row.status === 'issued' ? 'success' : 'info'">
                  {{ OUT_STATUS[row.status] || row.status }}
                </el-tag>
              </template>
            </el-table-column>
            <el-table-column
              prop="drafterName"
              label="拟稿"
              width="100"
            />
            <el-table-column
              prop="issuedDate"
              label="签发日期"
              width="120"
            />
            <el-table-column
              label="操作"
              width="170"
              fixed="right"
            >
              <template #default="{ row }">
                <el-button
                  v-if="row.status === 'draft'"
                  link
                  type="warning"
                  @click="submitOut(row)"
                >
                  提交审批
                </el-button>
                <el-button
                  v-if="row.status !== 'issued'"
                  link
                  type="primary"
                  @click="issue(row)"
                >
                  签发
                </el-button>
                <el-button
                  link
                  type="danger"
                  @click="delOut(row)"
                >
                  删除
                </el-button>
              </template>
            </el-table-column>
          </el-table>
          <el-pagination
            class="pager"
            layout="total, prev, pager, next"
            :total="outTotal"
            :page-size="outQuery.pageSize"
            :current-page="outQuery.pageNo"
            @current-change="(p:number) => { outQuery.pageNo = p; loadOut() }"
          />
        </el-tab-pane>

        <!-- 收文 -->
        <el-tab-pane
          label="收文/督办"
          name="in"
        >
          <el-alert
            v-if="pending.length"
            type="warning"
            :closable="false"
            show-icon
            class="bar"
            :title="`督办：${pending.length} 份收文待办结`"
          />
          <div class="bar">
            <el-button
              type="success"
              :icon="Plus"
              @click="openInCreate"
            >
              登记收文
            </el-button>
          </div>
          <el-table
            v-loading="loading"
            :data="inRows"
            stripe
          >
            <el-table-column
              prop="docNo"
              label="来文文号"
              width="160"
            />
            <el-table-column
              prop="title"
              label="标题"
              min-width="180"
            />
            <el-table-column
              prop="source"
              label="来文单位"
              width="120"
            />
            <el-table-column
              prop="handlerName"
              label="承办"
              width="100"
            />
            <el-table-column
              label="状态"
              width="90"
            >
              <template #default="{ row }">
                <el-tag :type="row.status === 'done' ? 'success' : 'warning'">
                  {{ IN_STATUS[row.status] || row.status }}
                </el-tag>
              </template>
            </el-table-column>
            <el-table-column
              prop="supervisorName"
              label="督办人"
              width="90"
            >
              <template #default="{ row }">
                {{ row.supervisorName || '—' }}
              </template>
            </el-table-column>
            <el-table-column
              label="进度"
              width="120"
            >
              <template #default="{ row }">
                <el-progress
                  :percentage="row.progress || 0"
                  :status="row.status === 'done' ? 'success' : undefined"
                />
              </template>
            </el-table-column>
            <el-table-column
              prop="dueDate"
              label="督办截止"
              width="110"
            />
            <el-table-column
              label="操作"
              width="380"
              fixed="right"
            >
              <template #default="{ row }">
                <el-button
                  v-if="row.status !== 'archived'"
                  link
                  type="primary"
                  @click="openAssign(row)"
                >
                  拟办
                </el-button>
                <el-button
                  v-if="row.status !== 'archived'"
                  link
                  type="primary"
                  @click="openReview(row)"
                >
                  批阅
                </el-button>
                <el-button
                  v-if="row.status !== 'archived'"
                  link
                  type="warning"
                  @click="openSupervise(row)"
                >
                  督办
                </el-button>
                <el-button
                  v-if="row.status !== 'done' && row.status !== 'archived'"
                  link
                  type="primary"
                  @click="setDocProgress(row)"
                >
                  进度
                </el-button>
                <el-button
                  v-if="row.status !== 'done' && row.status !== 'archived'"
                  link
                  type="danger"
                  @click="urge(row)"
                >
                  催办
                </el-button>
                <el-button
                  link
                  @click="openFlow(row)"
                >
                  流转
                </el-button>
                <el-button
                  v-if="row.status !== 'done' && row.status !== 'archived'"
                  link
                  type="success"
                  @click="complete(row)"
                >
                  办结归档
                </el-button>
                <el-button
                  link
                  type="danger"
                  @click="delIn(row)"
                >
                  删除
                </el-button>
              </template>
            </el-table-column>
          </el-table>
        </el-tab-pane>

        <!-- 归档台账（item13）-->
        <el-tab-pane
          label="归档台账"
          name="archive"
        >
          <div class="bar">
            <el-input
              v-model="archQ.year"
              placeholder="年份(如2026)"
              style="width:140px"
              clearable
            />
            <el-input
              v-model="archQ.category"
              placeholder="公文类型"
              style="width:140px"
              clearable
            />
            <el-input
              v-model="archQ.deptName"
              placeholder="承办部门"
              style="width:140px"
              clearable
            />
            <el-button
              type="primary"
              @click="loadArchive"
            >
              查询
            </el-button>
            <el-button @click="docApi.exportArchive()">
              导出 CSV
            </el-button>
          </div>
          <el-table
            v-loading="loading"
            :data="archRows"
            stripe
          >
            <el-table-column
              prop="docNo"
              label="文号"
              width="160"
            />
            <el-table-column
              prop="title"
              label="标题"
              min-width="180"
            />
            <el-table-column
              prop="category"
              label="类型"
              width="100"
            />
            <el-table-column
              prop="deptName"
              label="部门"
              width="120"
            />
            <el-table-column
              prop="receivedDate"
              label="收文日期"
              width="120"
            />
            <el-table-column
              prop="archivedAt"
              label="归档时间"
              width="160"
            />
          </el-table>
        </el-tab-pane>
      </el-tabs>
    </el-card>

    <!-- 发文拟稿 -->
    <el-dialog
      v-model="outFormVisible"
      title="拟稿发文"
      width="560px"
    >
      <el-form
        :model="outForm"
        label-width="80px"
      >
        <el-form-item
          label="标题"
          required
        >
          <el-input v-model="outForm.title" />
        </el-form-item>
        <el-form-item label="文号">
          <el-input
            v-model="outForm.docNo"
            placeholder="留空自动生成（天行发〔2026〕NNN号）"
          />
        </el-form-item>
        <el-form-item label="类别">
          <el-input
            v-model="outForm.category"
            placeholder="通知/通报/函..."
          />
        </el-form-item>
        <el-form-item label="正文">
          <el-input
            v-model="outForm.content"
            type="textarea"
            :rows="4"
          />
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="outFormVisible = false">
          取消
        </el-button>
        <el-button
          type="primary"
          @click="saveOut"
        >
          保存草稿
        </el-button>
      </template>
    </el-dialog>

    <!-- 收文登记 -->
    <el-dialog
      v-model="inFormVisible"
      title="登记收文"
      width="560px"
    >
      <el-form
        :model="inForm"
        label-width="80px"
      >
        <el-form-item
          label="标题"
          required
        >
          <el-input v-model="inForm.title" />
        </el-form-item>
        <el-form-item label="来文文号">
          <el-input v-model="inForm.docNo" />
        </el-form-item>
        <el-form-item label="来文单位">
          <el-input v-model="inForm.source" />
        </el-form-item>
        <el-form-item label="承办人">
          <el-input v-model="inForm.handlerName" />
        </el-form-item>
        <el-form-item label="公文类型">
          <el-input
            v-model="inForm.category"
            placeholder="通知/请示/报告等（归档分类）"
          />
        </el-form-item>
        <el-form-item label="承办部门">
          <el-input
            v-model="inForm.deptName"
            placeholder="归档分类"
          />
        </el-form-item>
        <el-form-item label="收文日期">
          <el-date-picker
            v-model="inForm.receivedDate"
            type="date"
            value-format="YYYY-MM-DD"
            style="width:100%"
          />
        </el-form-item>
        <el-form-item label="督办截止">
          <el-date-picker
            v-model="inForm.dueDate"
            type="date"
            value-format="YYYY-MM-DD"
            style="width:100%"
          />
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="inFormVisible = false">
          取消
        </el-button>
        <el-button
          type="primary"
          @click="saveIn"
        >
          登记
        </el-button>
      </template>
    </el-dialog>

    <!-- 拟办 / 批阅（item12）-->
    <el-dialog
      v-model="handleVisible"
      :title="handleMode === 'assign' ? '拟办' : '批阅'"
      width="460px"
    >
      <el-form
        :model="handleForm"
        label-width="80px"
      >
        <el-form-item :label="handleMode === 'assign' ? '拟办人' : '批阅人'">
          <el-input v-model="handleForm.name" />
        </el-form-item>
        <el-form-item label="意见">
          <el-input
            v-model="handleForm.opinion"
            type="textarea"
            :rows="3"
          />
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="handleVisible = false">
          取消
        </el-button>
        <el-button
          type="primary"
          @click="doHandle"
        >
          提交
        </el-button>
      </template>
    </el-dialog>

    <!-- 督办指派（P3-E3 / item7）-->
    <el-dialog
      v-model="superviseVisible"
      title="督办指派"
      width="420px"
    >
      <el-form
        :model="superviseForm"
        label-width="90px"
      >
        <el-form-item label="督办人">
          <el-input
            v-model="superviseForm.supervisorName"
            placeholder="负责督办的人员"
          />
        </el-form-item>
        <el-form-item label="督办截止">
          <el-date-picker
            v-model="superviseForm.dueDate"
            type="date"
            value-format="YYYY-MM-DD"
            style="width:100%"
          />
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="superviseVisible = false">
          取消
        </el-button>
        <el-button
          type="primary"
          @click="doSupervise"
        >
          确定
        </el-button>
      </template>
    </el-dialog>

    <!-- 流转记录追溯（item12）-->
    <el-dialog
      v-model="flowVisible"
      title="流转记录追溯"
      width="560px"
    >
      <el-timeline>
        <el-timeline-item
          v-for="f in flowLogs"
          :key="f.id"
          :timestamp="f.actedAt"
          placement="top"
        >
          <strong>{{ DOC_FLOW_ACTION[f.action] || f.action }}</strong>
          <span v-if="f.operatorName"> · {{ f.operatorName }}</span>
          <div
            v-if="f.opinion"
            class="muted"
          >
            {{ f.opinion }}
          </div>
        </el-timeline-item>
      </el-timeline>
      <el-empty
        v-if="!flowLogs.length"
        description="暂无流转记录"
      />
    </el-dialog>
  </div>
</template>

<script setup lang="ts">
import { ref, reactive, onMounted, computed } from 'vue'
import { ElMessage, ElMessageBox } from 'element-plus'
import { Plus } from '@element-plus/icons-vue'
import { docApi, OUT_STATUS, IN_STATUS, DOC_FLOW_ACTION, type Outgoing, type Incoming, type DocFlowLog } from '@/api/doc'
import { flowApi } from '@/api/flow'

const tab = ref('out')
const loading = ref(false)
const stats = ref<any>({})
const statCards = computed(() => [
  { label: '发文总数', value: stats.value.outgoingTotal ?? 0 },
  { label: '已签发', value: stats.value.issued ?? 0 },
  { label: '收文总数', value: stats.value.incomingTotal ?? 0 },
  { label: '待督办', value: stats.value.pending ?? 0 },
])

// 发文
const outRows = ref<Outgoing[]>([])
const outTotal = ref(0)
const outQuery = reactive({ keyword: '', pageNo: 1, pageSize: 20 })
async function loadOut() {
  loading.value = true
  try {
    const p = await docApi.searchOutgoing({ ...outQuery })
    outRows.value = p.records; outTotal.value = p.total
    stats.value = await docApi.stats()
  } finally { loading.value = false }
}
const outFormVisible = ref(false)
const outForm = reactive<any>({})
function openOutCreate() { Object.keys(outForm).forEach(k => delete outForm[k]); outFormVisible.value = true }
async function saveOut() {
  if (!outForm.title) { ElMessage.warning('标题必填'); return }
  const r = await docApi.createOutgoing(outForm)
  ElMessage.success(`已拟稿，文号 ${r.docNo}`); outFormVisible.value = false; loadOut()
}
async function issue(row: Outgoing) {
  await docApi.issueOutgoing(row.id); ElMessage.success('已签发'); loadOut()
}
// 提交审批（高级流程节点）：起 outgoing-doc 流程(拟稿→核稿→签发,带 docId 关联台账)，
// 并把台账置「核稿/送审中」；审批通过后后端 outbox 按 docId 自动回写 issued。
async function submitOut(row: Outgoing) {
  try {
    await flowApi.startInstance({
      processKey: 'outgoing-doc',
      variables: { docId: row.id, title: row.title, docType: row.category || '', content: row.content || '' },
    })
    await docApi.submitOutgoing(row.id)
    ElMessage.success('已提交审批，进入核稿/签发流程')
    loadOut()
  } catch (e) { /* 拦截器提示 */ }
}
async function delOut(row: Outgoing) {
  try { await ElMessageBox.confirm(`删除发文「${row.title}」？`, '提示', { type: 'warning' }); await docApi.removeOutgoing(row.id); ElMessage.success('已删除'); loadOut() } catch (e) {}
}

// 收文
const inRows = ref<Incoming[]>([])
const pending = ref<Incoming[]>([])
async function loadIn() {
  loading.value = true
  try {
    inRows.value = await docApi.incoming()
    pending.value = await docApi.pendingIncoming().catch(() => [])
    stats.value = await docApi.stats()
  } finally { loading.value = false }
}
const inFormVisible = ref(false)
const inForm = reactive<any>({})
function openInCreate() { Object.keys(inForm).forEach(k => delete inForm[k]); inFormVisible.value = true }
async function saveIn() {
  if (!inForm.title) { ElMessage.warning('标题必填'); return }
  await docApi.createIncoming(inForm); ElMessage.success('已登记'); inFormVisible.value = false; loadIn()
}
async function complete(row: Incoming) {
  await docApi.completeIncoming(row.id); ElMessage.success('已办结'); loadIn()
}
async function delIn(row: Incoming) {
  try { await ElMessageBox.confirm(`删除收文「${row.title}」？`, '提示', { type: 'warning' }); await docApi.removeIncoming(row.id); ElMessage.success('已删除'); loadIn() } catch (e) {}
}

function onTab(name: string) {
  if (name === 'in') loadIn()
  else if (name === 'archive') loadArchive()
  else loadOut()
}

// 收文办理：拟办 / 批阅 / 流转（item12）
const curIn = ref<any>(null)
const handleVisible = ref(false)
const handleMode = ref<'assign' | 'review'>('assign')
const handleForm = reactive<any>({})
function openAssign(row: any) { curIn.value = row; handleMode.value = 'assign'; Object.assign(handleForm, { name: '', opinion: '' }); handleVisible.value = true }
function openReview(row: any) { curIn.value = row; handleMode.value = 'review'; Object.assign(handleForm, { name: '', opinion: '' }); handleVisible.value = true }
async function doHandle() {
  if (!curIn.value) return
  const fn = handleMode.value === 'assign' ? docApi.assignIncoming : docApi.reviewIncoming
  await fn(curIn.value.id, { name: handleForm.name, opinion: handleForm.opinion })
  ElMessage.success('已提交'); handleVisible.value = false; loadIn()
}
const flowVisible = ref(false)
const flowLogs = ref<DocFlowLog[]>([])
async function openFlow(row: any) { flowLogs.value = await docApi.incomingFlowLog(row.id); flowVisible.value = true }

// 督办指派 / 进度 / 催办（P3-E3 / item7）
const superviseVisible = ref(false)
const superviseForm = reactive<{ supervisorName: string; dueDate: string }>({ supervisorName: '', dueDate: '' })
function openSupervise(row: any) {
  curIn.value = row
  Object.assign(superviseForm, { supervisorName: row.supervisorName || '', dueDate: row.dueDate || '' })
  superviseVisible.value = true
}
async function doSupervise() {
  if (!curIn.value) return
  await docApi.superviseIncoming(curIn.value.id, { supervisorName: superviseForm.supervisorName || undefined, dueDate: superviseForm.dueDate || undefined })
  ElMessage.success('督办已设置'); superviseVisible.value = false; loadIn()
}
async function setDocProgress(row: Incoming) {
  const { value } = await ElMessageBox.prompt('更新办理进度(0-100)', '督办进度', {
    inputValue: String(row.progress || 0), inputPattern: /^(100|[0-9]{1,2})$/, inputErrorMessage: '请输入 0-100',
  }).catch(() => ({ value: null }))
  if (value == null) return
  await docApi.progressIncoming(row.id, Number(value)); ElMessage.success('进度已更新'); loadIn()
}
async function urge(row: Incoming) {
  try {
    await docApi.urgeIncoming(row.id)
    ElMessage.success('已向承办人发送催办提醒')
  } catch (e) { /* 无承办人等由拦截器提示 */ }
}

// 归档台账（item13）
const archQ = reactive<any>({ year: '', category: '', deptName: '' })
const archRows = ref<Incoming[]>([])
async function loadArchive() {
  loading.value = true
  try { archRows.value = await docApi.archiveSearch({ year: archQ.year, category: archQ.category, deptName: archQ.deptName }) }
  finally { loading.value = false }
}

onMounted(loadOut)
</script>

<style scoped>
.doc-page { display: flex; flex-direction: column; gap: 14px; }
.stat-cards { display: grid; grid-template-columns: repeat(4, 1fr); gap: 14px; }
.stat-card { text-align: center; }
.stat-val { font-size: 26px; font-weight: 700; color: var(--el-color-primary); }
.stat-label { color: var(--el-text-color-secondary); margin-top: 4px; }
.bar { display: flex; gap: 10px; align-items: center; margin-bottom: 12px; }
.pager { margin-top: 12px; justify-content: flex-end; }
</style>
