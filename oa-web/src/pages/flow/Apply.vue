<template>
  <div
    v-loading="loading"
    class="apply-page"
  >
    <header class="page-header">
      <h2 class="page-title">
        流程目录
      </h2>
      <p class="page-subtitle">
        选择您要发起的流程；管理员可在「流程定义」中维护流程模板
      </p>
    </header>

    <div class="oa-card filter-row">
      <el-input
        v-model="kw"
        placeholder="搜索流程名称 / 关键词"
        clearable
        :prefix-icon="Search"
        style="width: 280px"
      />
      <el-radio-group
        v-model="active"
        size="default"
      >
        <el-radio-button value="all">
          全部
        </el-radio-button>
        <el-radio-button
          v-for="c in groupedCats"
          :key="c.code"
          :value="c.code"
        >
          {{ c.label }} ({{ c.flows.length }})
        </el-radio-button>
      </el-radio-group>
      <div class="grow" />
      <el-tag
        v-if="deployed.length"
        type="success"
        effect="plain"
      >
        ✓ {{ deployed.length }} 个真流程已部署
      </el-tag>
      <el-tag
        v-else
        type="info"
        effect="plain"
      >
        暂无后端流程，展示预置模板
      </el-tag>
    </div>

    <div
      v-for="cat in filteredCats"
      :key="cat.code"
      class="cat"
    >
      <div class="cat-title">
        <el-icon :size="20">
          <component :is="cat.icon" />
        </el-icon>
        <span>{{ cat.label }}</span>
        <span class="cat-count">{{ cat.flows.length }} 个流程</span>
      </div>
      <div class="flow-grid">
        <div
          v-for="f in cat.flows"
          :key="f.key"
          class="flow-card"
          :style="{ '--c': cat.color }"
        >
          <div class="fc-icon">
            <el-icon :size="22">
              <component :is="f.icon" />
            </el-icon>
          </div>
          <div class="fc-body">
            <div class="fc-title">
              {{ f.name }}
              <el-tag
                v-if="f.deployed"
                size="small"
                type="success"
                effect="dark"
              >
                已部署
              </el-tag>
              <el-tag
                v-else
                size="small"
                type="info"
                effect="plain"
              >
                未部署
              </el-tag>
            </div>
            <div class="fc-desc">
              {{ f.desc }}
            </div>
          </div>
          <div class="fc-footer">
            <span class="fc-count">本月 {{ f.monthCount }} 笔</span>
            <el-button
              size="small"
              type="primary"
              :disabled="!f.deployed"
              @click="onStart(f)"
            >
              发起
            </el-button>
          </div>
        </div>
      </div>
    </div>

    <!-- 发起 dialog -->
    <el-dialog
      v-model="dialogVisible"
      title="发起流程"
      width="880"
      top="4vh"
    >
      <div
        v-if="curFlow"
        class="start-form"
      >
        <!-- 流转预览：BPMN 图 -->
        <div
          v-if="previewXml"
          class="preview"
        >
          <div class="preview-title">
            流转预览（蓝色 = 起点，灰色为待经历节点）
          </div>
          <BpmnViewer
            :xml="previewXml"
            :active-node-keys="['start']"
            :finished-node-keys="[]"
          />
        </div>
        <p class="muted">
          流程：<strong>{{ curFlow.name }}</strong> ({{ curFlow.key }})
          <el-tag
            v-if="dynamicSchema"
            size="small"
            type="success"
            effect="plain"
          >
            动态表单 (formKey={{ curFormKey }})
          </el-tag>
          <el-tag
            v-else
            size="small"
            type="info"
            effect="plain"
          >
            回退到内置表单
          </el-tag>
        </p>

        <!-- 优先：后端 active form schema 渲染 -->
        <DynamicForm
          v-if="dynamicSchema"
          v-model="dynamicValue"
          :schema="dynamicSchema"
        />

        <!-- 回退：内置 leave / 通用 -->
        <el-form
          v-else
          :model="startForm"
          label-width="100px"
        >
          <template v-if="curFlow.key === 'leave'">
            <el-form-item label="请假天数">
              <el-input-number
                v-model="startForm.days"
                :min="0.5"
                :step="0.5"
                :precision="1"
              />
              <span
                class="muted"
                style="margin-left:8px"
              >≥ 3 天会走部门负责人审批</span>
            </el-form-item>
            <el-form-item label="请假原因">
              <el-input
                v-model="startForm.reason"
                type="textarea"
                :rows="3"
                placeholder="请简述请假原因"
              />
            </el-form-item>
          </template>
          <el-form-item
            v-else
            label="表单数据"
          >
            <el-input
              v-model="startForm.rawVars"
              type="textarea"
              :rows="4"
              placeholder="JSON 对象，例如 {&quot;amount&quot;: 1000, &quot;title&quot;: &quot;差旅&quot;}"
            />
          </el-form-item>
        </el-form>
      </div>
      <template #footer>
        <el-button @click="dialogVisible = false">
          取消
        </el-button>
        <el-button
          type="primary"
          :loading="submitting"
          @click="submitStart"
        >
          提交
        </el-button>
      </template>
    </el-dialog>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, markRaw, onActivated, reactive } from 'vue'
import {
  Search, User, Wallet, Stamp, Van, Suitcase, Clock,
  OfficeBuilding, Document, Files, ChatLineRound, Setting, Tickets, Money,
  Tools, Box, Stopwatch, Promotion, MagicStick, Coordinate, Notebook, Share,
} from '@element-plus/icons-vue'
import { ElMessage } from 'element-plus'
import { useRouter } from 'vue-router'
import { flowApi, formSchemaApi, type FlowDefinition } from '@/api/flow'
import DynamicForm, { type FormSchemaObj } from '@/components/DynamicForm.vue'
import BpmnViewer from '@/components/BpmnViewer.vue'

const router    = useRouter()
const loading   = ref(false)
const deployed  = ref<FlowDefinition[]>([])
const kw        = ref('')
const active    = ref('all')

// 预置模板（本地）。后端定义会按 key 合并 deployed 标记。
const templates = [
  {
    code: 'hr', label: '人事', icon: markRaw(User), color: '#3b82f6',
    flows: [
      { key: 'leave',              name: '请假申请',   icon: markRaw(Clock),       desc: '事假 / 病假 / 年假 / 婚假 / 产假',     monthCount: 24 },
      { key: 'overtime',           name: '加班申请',   icon: markRaw(Stopwatch),   desc: '工作日 / 周末加班登记',                  monthCount: 12 },
      { key: 'business-trip',      name: '出差申请',   icon: markRaw(Suitcase),    desc: '境内 / 境外，按日均预算自动核算',         monthCount: 8 },
      { key: 'attendance-appeal',  name: '考勤补登',   icon: markRaw(Tickets),     desc: '迟到 / 早退 / 缺卡 申诉',                monthCount: 5 },
      { key: 'transfer',           name: '调岗申请',   icon: markRaw(Coordinate),  desc: '部门 / 岗位调动',                       monthCount: 2 },
      { key: 'entry',              name: '入职申请',   icon: markRaw(Promotion),   desc: 'HR 发起，自动开账号 + 准备工位',          monthCount: 4 },
      { key: 'resignation',        name: '离职申请',   icon: markRaw(MagicStick),  desc: '主动 / 协议 / 被动 离职',                monthCount: 1 },
    ],
  },
  {
    code: 'fin', label: '财务', icon: markRaw(Wallet), color: '#10b981',
    flows: [
      { key: 'expense',         name: '费用报销',  icon: markRaw(Money),     desc: '差旅 / 招待 / 办公 / 交通 等',          monthCount: 47 },
      { key: 'loan',            name: '借款申请',  icon: markRaw(Wallet),    desc: '业务 / 差旅 / 备用金',                  monthCount: 6 },
      { key: 'payment',         name: '付款申请',  icon: markRaw(Money),     desc: '对外付款，按金额分级审批',              monthCount: 18 },
      { key: 'invoice',         name: '发票开具',  icon: markRaw(Files),     desc: '增值税 普通 / 专用',                    monthCount: 22 },
      { key: 'budget',          name: '预算申请',  icon: markRaw(Notebook),  desc: '部门年度预算',                          monthCount: 3 },
      { key: 'expense-writeoff', name: '费用核销', icon: markRaw(Money),     desc: '借款 / 预付 核销冲账',                  monthCount: 8 },
    ],
  },
  {
    code: 'adm', label: '行政', icon: markRaw(OfficeBuilding), color: '#f59e0b',
    flows: [
      { key: 'seal-apply',      name: '用印申请',  icon: markRaw(Stamp),     desc: '公章 / 合同章 / 财务章',                monthCount: 15 },
      { key: 'vehicle-apply',   name: '用车申请',  icon: markRaw(Van),       desc: '公务用车，含派车员 + 行车记录',         monthCount: 11 },
      { key: 'supply-apply',    name: '用品申领',  icon: markRaw(Box),       desc: '办公用品 + 低库存自动预警',             monthCount: 33 },
      { key: 'meal-apply',      name: '加班餐',    icon: markRaw(Box),       desc: '加班晚餐 / 周末工作餐',                 monthCount: 19 },
      { key: 'venue-apply',     name: '场地申请',  icon: markRaw(OfficeBuilding), desc: '会议室 / 多功能厅 长时占用',         monthCount: 4 },
      { key: 'repair-apply',    name: '维修申请',  icon: markRaw(Tools),     desc: '办公设备 / 设施 报修',                  monthCount: 7 },
      { key: 'cert-borrow',     name: '证照借用',  icon: markRaw(Document),  desc: '营业执照 / 资质证照 借用',             monthCount: 5 },
      { key: 'reception',       name: '接待申请',  icon: markRaw(ChatLineRound), desc: '商务接待 / 来访接待',               monthCount: 6 },
      { key: 'outing',          name: '外出登记',  icon: markRaw(Van),       desc: '因公外出 / 拜访登记',                  monthCount: 12 },
    ],
  },
  {
    code: 'biz', label: '业务', icon: markRaw(Setting), color: '#8b5cf6',
    flows: [
      { key: 'contract-approve', name: '合同审批',  icon: markRaw(Document),     desc: '业务 → 法务 → 财务 → 高层',         monthCount: 9 },
      { key: 'project-launch',   name: '项目立项',  icon: markRaw(Promotion),    desc: '部门 → 业务委员会',                 monthCount: 3 },
      { key: 'outgoing-doc',     name: '对外发文',  icon: markRaw(Files),        desc: '拟稿 → 核稿 → 签发 → 用印',         monthCount: 6 },
      { key: 'customer-contact', name: '客户对接',  icon: markRaw(ChatLineRound), desc: '客户接洽备案',                      monthCount: 14 },
      { key: 'task-assign',     name: '任务分派',  icon: markRaw(Setting),      desc: '跨部门 / 团队任务分派',             monthCount: 10 },
      { key: 'doc-filing',      name: '资料报备',  icon: markRaw(Files),        desc: '业务资料 / 文档报备',               monthCount: 7 },
    ],
  },
  {
    code: 'common', label: '通用', icon: markRaw(ChatLineRound), color: '#06b6d4',
    flows: [
      { key: 'request',          name: '通用请示',  icon: markRaw(ChatLineRound), desc: '主题 + 内容自由发起',               monthCount: 18 },
      { key: 'weekly-report',    name: '工作汇报',  icon: markRaw(Notebook),     desc: '周 / 月 / 季报',                    monthCount: 26 },
      { key: 'cross-dept-coop',  name: '跨部门协作', icon: markRaw(Share),       desc: '双方部门负责人并行会签',             monthCount: 5 },
      { key: 'matter-filing',    name: '事项报备',  icon: markRaw(Notebook),     desc: '一般事项 / 情况报备',               monthCount: 9 },
    ],
  },
]

async function loadDefinitions() {
  loading.value = true
  try {
    const list = await flowApi.listDefinitions()
    deployed.value = list || []
  } catch {
    deployed.value = []
  } finally {
    loading.value = false
  }
}

// 把后端 deployed 标记合并进模板；后端独有的也加入"通用"
const groupedCats = computed(() => {
  const deployedKeys = new Set(deployed.value.map(d => d.key))
  const cats = templates.map(c => ({
    ...c,
    flows: c.flows.map(f => ({ ...f, deployed: deployedKeys.has(f.key) })),
  }))
  // 模板里没有但后端有的，归入 common
  const known = new Set(templates.flatMap(c => c.flows.map(f => f.key)))
  const extras = deployed.value
    .filter(d => !known.has(d.key))
    .map(d => ({
      key: d.key,
      name: d.name || d.key,
      icon: markRaw(ChatLineRound),
      desc: d.description || `分类: ${d.category || 'biz'} · 版本 v${d.version}`,
      monthCount: 0,
      deployed: true,
    }))
  if (extras.length) {
    const common = cats.find(c => c.code === 'common')
    if (common) common.flows = [...extras, ...common.flows]
  }
  return cats
})

const filteredCats = computed(() => {
  let cats = groupedCats.value
  if (active.value !== 'all') cats = cats.filter(c => c.code === active.value)
  if (kw.value) {
    cats = cats
      .map(c => ({ ...c, flows: c.flows.filter(f => `${f.name}${f.desc}`.includes(kw.value)) }))
      .filter(c => c.flows.length > 0)
  }
  return cats
})

// ─── 发起 dialog ───

const dialogVisible = ref(false)
const submitting    = ref(false)
const curFlow       = ref<any>(null)
const dynamicSchema = ref<FormSchemaObj | null>(null)
const dynamicValue  = ref<Record<string, any>>({})
const curFormKey    = ref('')
const previewXml    = ref<string>('')
// 当前流程定义的 BPMN（用于发起时提取节点级"办结抄送" oa:cc，闭合方案B）。
const curBpmnXml    = ref<string>('')

// 从定义 BPMN 提取节点级"办结抄送"（P1 方案B：发起时一次性合并抄送）。
function extractCc(bpmnXml: string): { ccUserIds: number[]; ccRoleCodes: string[] } {
  const ccUserIds: number[] = []
  const ccRoleCodes: string[] = []
  const re = /<oa:cc\s+type="(role|user)"\s+value="([^"]*)"\s*\/>/g
  let m: RegExpExecArray | null
  while ((m = re.exec(bpmnXml)) !== null) {
    if (m[1] === 'user') { const n = Number(m[2]); if (!Number.isNaN(n)) ccUserIds.push(n) }
    else if (m[2]) ccRoleCodes.push(m[2])
  }
  return { ccUserIds, ccRoleCodes }
}
const startForm     = reactive({
  days:        1,
  reason:      '',
  rawVars:     '',
})

async function onStart(flow: any) {
  if (!flow.deployed) {
    ElMessage.warning('该流程尚未部署，请管理员先到「流程定义」部署 BPMN')
    return
  }
  curFlow.value = flow
  startForm.days = 1
  startForm.reason = ''
  startForm.rawVars = ''
  dynamicSchema.value = null
  dynamicValue.value = {}
  curFormKey.value = ''
  previewXml.value = ''
  curBpmnXml.value = ''
  // 拉 BPMN XML 给流转预览，并留作发起时提取 oa:cc
  flowApi.getDefinition(flow.key, { silent: true }).then(d => {
    previewXml.value = d?.bpmnXml || ''
    curBpmnXml.value = d?.bpmnXml || ''
  }).catch(() => {})
  // 尝试拉对应 formKey 的 active schema（约定 = processKey 或 processKey_v1）
  for (const candidate of [`${flow.key}_v1`, flow.key]) {
    try {
      const row = await formSchemaApi.active(candidate, { silent: true })
      dynamicSchema.value = JSON.parse(row.schemaJson)
      curFormKey.value = candidate
      // 初始化默认值
      const init: Record<string, any> = {}
      for (const f of dynamicSchema.value?.fields || []) {
        if (f.defaultValue !== undefined) init[f.key] = f.defaultValue
        else if (f.type === 'number') init[f.key] = f.min ?? 0
        else if (f.type === 'switch' || f.type === 'checkbox') init[f.key] = false
        else init[f.key] = ''
      }
      dynamicValue.value = init
      break
    } catch { /* 没有 active 就尝试下一个 */ }
  }
  dialogVisible.value = true
}

async function submitStart() {
  if (!curFlow.value) return
  submitting.value = true
  try {
    let vars: Record<string, any> = {}
    if (dynamicSchema.value) {
      vars = { ...dynamicValue.value }
    } else if (curFlow.value.key === 'leave') {
      vars = { days: startForm.days, reason: startForm.reason }
    } else if (startForm.rawVars) {
      try { vars = JSON.parse(startForm.rawVars) }
      catch { ElMessage.error('表单 JSON 不合法'); submitting.value = false; return }
    }
    // 提取定义里的"办结抄送"（方案B：发起时随实例一次性合并）。
    let bpmnXml = curBpmnXml.value
    if (!bpmnXml) {
      try { bpmnXml = (await flowApi.getDefinition(curFlow.value.key, { silent: true }))?.bpmnXml || '' } catch { bpmnXml = '' }
    }
    const { ccUserIds, ccRoleCodes } = extractCc(bpmnXml)
    const inst = await flowApi.startInstance({
      processKey:  curFlow.value.key,
      variables:   vars,
      ...(ccUserIds.length ? { ccUserIds } : {}),
      ...(ccRoleCodes.length ? { ccRoleCodes } : {}),
    })
    ElMessage.success(`已发起 (实例 ${inst.id?.slice(0, 8) ?? '?'})`)
    dialogVisible.value = false
    router.push('/flow/started')
  } catch {
    // 拦截器已提示
  } finally {
    submitting.value = false
  }
}

onActivated(loadDefinitions)
</script>

<style scoped lang="scss">
@use '@/styles/variables.scss' as *;

.apply-page { display: flex; flex-direction: column; gap: $sp-5; }

.filter-row {
  padding: $sp-4 $sp-5;
  display: flex; gap: $sp-4; align-items: center; flex-wrap: wrap;
}
.filter-row .grow { flex: 1; }
.muted { color: $text-tertiary; font-size: $fs-sm; }

.cat {
  background: $bg-card;
  border-radius: $radius-lg;
  padding: $sp-5;
  box-shadow: $shadow-sm;
  border: 1px solid $border-light;
}
.cat-title {
  display: flex; align-items: center; gap: $sp-2;
  font-size: $fs-md; font-weight: 600; color: $text-primary;
  margin-bottom: $sp-4;
}
.cat-count {
  margin-left: auto;
  color: $text-tertiary; font-size: $fs-xs; font-weight: 400;
}

.flow-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(260px, 1fr));
  gap: $sp-3;
}

.flow-card {
  background: linear-gradient(180deg, #fff 0%, color-mix(in srgb, var(--c) 4%, transparent) 100%);
  border: 1px solid $border-light;
  border-radius: $radius-md;
  padding: $sp-4;
  display: grid;
  grid-template-rows: auto 1fr auto;
  gap: $sp-3;
  transition: all $dur-base $ease;
  cursor: default;
  &:hover {
    transform: translateY(-2px);
    box-shadow: 0 12px 24px -8px color-mix(in srgb, var(--c) 25%, transparent);
    border-color: var(--c);
  }
}
.fc-icon {
  width: 40px; height: 40px;
  border-radius: $radius-md;
  display: grid; place-items: center;
  background: color-mix(in srgb, var(--c) 15%, transparent);
  color: var(--c);
}
.fc-title { font-weight: 600; color: $text-primary; display:flex; align-items:center; gap:$sp-2; }
.fc-desc  { color: $text-tertiary; font-size: $fs-xs; line-height: 1.55; margin-top: 4px; }
.fc-footer {
  display: flex; justify-content: space-between; align-items: center;
  padding-top: $sp-2; border-top: 1px dashed $border-light;
}
.fc-count { font-size: $fs-xs; color: $text-tertiary; }

.start-form .muted { margin-bottom: $sp-3; }
.preview { margin-bottom: $sp-4; padding-bottom: $sp-4; border-bottom: 1px dashed $border-light; }
.preview-title { font-size: $fs-sm; color: $text-tertiary; margin-bottom: $sp-2; }
</style>
