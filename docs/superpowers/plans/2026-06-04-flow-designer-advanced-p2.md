# 流程设计器高级模式打磨(spec#2 P2)实施计划

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 把高级模式 bpmn-js 画布(Designer.vue+BpmnModeler.vue)打磨到可交付:右侧面板术语全中文化+节点类型中文、审批人改选人/选角色组件(代替填${...}、反解现有表达式)、网关/连线条件可视化表单编辑(绑表单字段下拉/可手填、SpEL防注入)、隐藏XML导入导出与命名空间黑话、processKey校验+分类下拉、关键操作二次确认。

**Architecture:** 仅改 Designer.vue + BpmnModeler.vue + 从 useBpmnGenerator 导出复用 spelStr/OP_MAP 等;复用 spec#1 UserPicker/useUserNames + org roleOptions + P1 formSchemaApi。不碰向导(P1)/后端。

**Tech Stack:** Vue3.4+TS+Element Plus+bpmn-js(moddle)。

**关键决策与纪律:**
- 条件字段来源=绑表单优先+可手填兼容(Designer 顶栏可选绑表单→字段下拉;否则手填)。
- SpEL 防注入:条件值/角色code 嵌入 ${} 前 spelStr 单引号转义(与生成器一致);**写入 moddle FormalExpression.body 用裸运算符(OP_RAW),moddle 自行 XML 转义,勿双重转义**。
- 审批人/条件打开节点时反解现有表达式回选择器,反解失败退化为高级文本框(不丢数据)。
- 本仓 git 在 main;每任务 Conventional Commits 真实提交;前端无单测→pnpm build(vue-tsc严格)+手测/Playwright+端到端(高级模式画带条件流程→发布→发起)+smoke 359/0;起服务 dangerouslyDisableSandbox。

---

## 汇编后去重裁定(执行者必读 —— 两阶段都改 BpmnModeler.vue 同一处,以下为最终口径,遇冲突按此)

1. **`defineProps` 统一为 `{ initialXml?: string; formFields?: FormField[] }`** —— **去掉 `boundFormKey`**(原 Task 2 多写的那个)。是否走"字段下拉 vs 手填"由 `formFields?.length` 判定(空=手填)。Designer 顶栏只需 `:form-fields` 下传(Task 8),不传 `:bound-form-key`。Task 9 因此**不再重复改 defineProps**,仅核对 Designer 已正确下传 `:form-fields`。
2. **`import type { FormField } from '@/components/DynamicForm.vue'` 只加一次**(在 Task 2);Task 9 不重复加。
3. **工具栏"导入/导出 XML 收进『更多』下拉" 只做一次**(在 Task 2);Task 10 不再重复造"更多"下拉,Task 10 仅保留 Task 2 未覆盖的部分(隐藏/移除 targetNamespace 黑话、"空白模板"/"发布"二次确认、发布措辞去黑话)。
4. **Task 4 Step 4 以其末尾结论为准**:条件值用本地 `spelStr` 包装防双重转义、运算符用 `OP_RAW`(裸),**不要** import `renderConditionValue`(那是字符串模板路径、会预转义实体,与 moddle 写入冲突)。
5. 全程**一个实现子代理顺序做完 12 Task**(P2 仅 2 文件 + 1 helper 导出,集中改 BpmnModeler.vue),天然避免跨单元同文件冲突。

---

## 阶段A — 共享helper导出 + BpmnModeler面板(术语/类型/选人/条件编辑)

> **阶段说明:** 本阶段含从 `useBpmnGenerator` 导出可复用 helper 的 Task(`spelStr`/`OP_MAP`,并新增 `OP_LABELS`/`OP_RAW`/`RAW_TO_OP`/`renderConditionValue` 导出)。BpmnModeler 经 `defineProps` 接收 Designer 顶栏下传的 `boundFormKey?: string` 与 `formFields?: FormField[]`(`FormField` from `@/components/DynamicForm.vue`,字段含 `.key`/`.label`):非空→条件/只读字段走 `el-select`,空→退化手填。**关键纪律:写入 moddle `FormalExpression.body` 用裸运算符 `OP_RAW`,由 moddle 序列化时自行 XML 转义,切勿在面板里预先转义实体(否则双重转义)。**

---

### Task 1
**Files:** Modify /home/karl/Working/TianXing/OA/oa-web/src/composables/useBpmnGenerator.ts (export reusable helpers, currently `spelStr` line 23 / `OP_MAP` line 30 / `renderConditionValue` line 35 are module-private)

- [ ] **Step 1:** Export the three helpers BpmnModeler will reuse (避免在面板里重复实现 SpEL 转义,防注入口径与生成器一致). Change `function spelStr` → `export function spelStr`, `const OP_MAP` → `export const OP_MAP`, `function renderConditionValue` → `export function renderConditionValue`. Exact edits:
  - `function spelStr(s: unknown): string {` → `export function spelStr(s: unknown): string {`
  - `const OP_MAP: Record<WizardCondition['op'], string> = {` → `export const OP_MAP: Record<WizardCondition['op'], string> = {`
  - `function renderConditionValue(value: string | number): string {` → `export function renderConditionValue(value: string | number): string {`
- [ ] **Step 2:** Add an op→中文 label map + a *plain* (non-XML-entity) SpEL operator map for use **inside conditionExpression body** written via moddle (moddle re-escapes XML itself, so the panel must NOT pre-escape `>`/`<` to entities, unlike the string templating path). Append after `OP_MAP` definition:
```ts
/** 比较符中文 label（高级模式条件下拉用）。 */
export const OP_LABELS: Record<WizardCondition['op'], string> = {
  gt: '大于', ge: '不小于', lt: '小于', le: '不大于', eq: '等于', ne: '不等于',
}
/** 裸 SpEL 运算符（不转 XML 实体）——写入 moddle FormalExpression.body 时用，moddle 序列化时自行转义。 */
export const OP_RAW: Record<WizardCondition['op'], string> = {
  gt: '>', ge: '>=', lt: '<', le: '<=', eq: '==', ne: '!=',
}
/** 把裸 SpEL 运算符反查回 op key（反解 conditionExpression 用）。 */
export const RAW_TO_OP: Record<string, WizardCondition['op']> = {
  '>': 'gt', '>=': 'ge', '<': 'lt', '<=': 'le', '==': 'eq', '!=': 'ne',
}
```
- [ ] **Step 3:** Verify nothing broke: `cd /home/karl/Working/TianXing/OA/oa-web && pnpm exec vue-tsc --noEmit 2>&1 | head -20`. 期望:无新增错误(与改前一致)。Commit: `git add oa-web/src/composables/useBpmnGenerator.ts && git commit -m "feat(flow-designer): export spelStr/OP maps + add OP_LABELS/OP_RAW/RAW_TO_OP for advanced panel reuse"`

---

### Task 2
**Files:** Modify /home/karl/Working/TianXing/OA/oa-web/src/components/BpmnModeler.vue (toolbar template lines 3-65; props block lines 235-237; node "类型" label line 83-88)

- [ ] **Step 1:** Add props so the Designer-shard can pass the bound form + its fields (mirrors `WizardNodeEditor`'s `formFields: FormField[]`). Replace lines 235-237:
```ts
import type { FormField } from '@/components/DynamicForm.vue'

const props = defineProps<{
  initialXml?: string
  /** 顶栏"绑定表单"的 formKey（Designer 顶栏选；空=未绑定，条件/审批字段退化为手填）。 */
  boundFormKey?: string
  /** 绑定表单的字段列表（驱动条件字段下拉 / 只读字段下拉）；空数组=手填。 */
  formFields?: FormField[]
}>()
```
(Note: `props` was previously unused as a named binding except `props.initialXml` in the watch — keep `watch(() => props.initialXml, ...)` intact at line 299.)
- [ ] **Step 2:** 中文化工具栏 + 隐藏工程师黑话。Replace the 导入/导出 XML buttons (lines 11-22) so they move to an unobtrusive "更多" dropdown instead of top-level black-box buttons. Replace lines 11-22:
```html
        <el-dropdown
          style="margin-left:8px"
          @command="onMoreCmd"
        >
          <el-button :icon="MoreFilled">
            更多<el-icon class="el-icon--right"><ArrowDown /></el-icon>
          </el-button>
          <template #dropdown>
            <el-dropdown-menu>
              <el-dropdown-item command="import">
                导入 BPMN 文件
              </el-dropdown-item>
              <el-dropdown-item command="export">
                导出 BPMN 文件
              </el-dropdown-item>
            </el-dropdown-menu>
          </template>
        </el-dropdown>
```
Remove the now-orphaned `<el-button :icon="Upload">` / `<el-button :icon="Download">` (they were lines 11-22, replaced above). Keep "空白模板" button but add 二次确认 (Task 5).
- [ ] **Step 3:** Add the dropdown handler + import the new icons. In the icon import (lines 230-233) add `MoreFilled, ArrowDown` to the list. Add handler near `loadTemplate` (line 461):
```ts
function onMoreCmd(cmd: string) {
  if (cmd === 'import') fileInput.value?.click()
  else if (cmd === 'export') downloadXml()
}
```
Update the file input accept label nothing else changes. The two old `@click="fileInput?.click()"` / `@click="downloadXml"` button handlers are removed by Step 2.
- [ ] **Step 4:** 节点"类型"中文映射. Add a type→中文 map in `<script setup>` after `const isUserTask = computed(...)` (line 256):
```ts
const BPMN_TYPE_LABELS: Record<string, string> = {
  'bpmn:StartEvent': '开始',
  'bpmn:EndEvent': '结束',
  'bpmn:UserTask': '审批节点',
  'bpmn:ServiceTask': '系统任务',
  'bpmn:ScriptTask': '脚本任务',
  'bpmn:ExclusiveGateway': '分支网关',
  'bpmn:ParallelGateway': '并行网关',
  'bpmn:InclusiveGateway': '包容网关',
  'bpmn:SequenceFlow': '流转线',
  'bpmn:Process': '流程',
  'bpmn:SubProcess': '子流程',
  'bpmn:IntermediateCatchEvent': '中间事件',
  'bpmn:BoundaryEvent': '边界事件',
}
function bpmnTypeLabel(t: string | undefined): string {
  return (t && BPMN_TYPE_LABELS[t]) || t || '—'
}
const isGateway = computed(() => selected.value?.type === 'bpmn:ExclusiveGateway')
const isSequenceFlow = computed(() => selected.value?.type === 'bpmn:SequenceFlow')
```
- [ ] **Step 5:** Show the 中文 type. Replace the 类型 form-item input binding (line 85): `:model-value="selected.type"` → `:model-value="bpmnTypeLabel(selected.type)"`. 期望:选中节点时"类型"显示"审批节点/分支网关/流转线"等中文。
- [ ] **Step 6:** `cd /home/karl/Working/TianXing/OA/oa-web && pnpm exec vue-tsc --noEmit 2>&1 | head -20` 期望无报错。Commit: `git add oa-web/src/components/BpmnModeler.vue && git commit -m "feat(flow-designer): advanced-mode terminology zh-CN + bpmnTypeLabel map + tuck XML import/export into 更多 menu"`

---

### Task 3
**Files:** Modify /home/karl/Working/TianXing/OA/oa-web/src/components/BpmnModeler.vue (UserTask approver panel template lines 101-185; state refs lines 246-254; syncSelection lines 320-336; preset handlers lines 379-389)

- [ ] **Step 1:** Add approver-picker state + role options + parsed/raw advanced fallback refs. After `const previewing = ref(false)` (line 254) add:
```ts
import { orgApi, type RoleOption } from '@/api/org'
import { useUserNames } from '@/composables/useUserNames'
import { spelStr } from '@/composables/useBpmnGenerator'
import UserPicker from '@/components/flow/UserPicker.vue'

const { nameOf } = useUserNames()
const roleOptions = ref<RoleOption[]>([])
orgApi.roleOptions().then(rs => { roleOptions.value = rs }).catch(() => { roleOptions.value = [] })
function roleNameOf(code: string): string {
  return roleOptions.value.find(r => r.value === code)?.label || code
}

// 审批人选择器状态（反解 flowable:assignee/candidateUsers → 选择器）
type ApproverType = 'supervisor' | 'deptLeader' | 'topLeader' | 'role' | 'user' | 'custom'
const approverType = ref<ApproverType>('supervisor')
const approverRole = ref('')          // role code
const approverUserId = ref('')        // user id
const approverPickerVisible = ref(false)
const approverPickerModel = ref<string | string[] | null>(null)
const approverCustomExpr = ref('')    // 反解失败时的高级表达式兜底（不丢数据）

const APPROVER_OPTIONS: { label: string; value: ApproverType }[] = [
  { label: '直接主管', value: 'supervisor' },
  { label: '部门负责人', value: 'deptLeader' },
  { label: '顶级负责人', value: 'topLeader' },
  { label: '指定角色', value: 'role' },
  { label: '指定人员', value: 'user' },
  { label: '高级表达式', value: 'custom' },
]
```
(`import` statements must be hoisted to the top import block with the other imports, not mid-file — place them alongside lines 228-233. The `ref`/`const` declarations stay in script body.)
- [ ] **Step 2:** Reverse-parse existing expression on selection. In `syncSelection` (lines 320-336), after `selectedFormKey ...` line (331) and before `assigneePreset.value = ''` (332), insert a call:
```ts
  parseApprover(
    bo.get?.('flowable:assignee') || bo['flowable:assignee'] || '',
    bo.get?.('flowable:candidateUsers') || bo['flowable:candidateUsers'] || '',
  )
```
Then add the parser function (after `collectReadonlyFields`, ~line 350):
```ts
/** 反解 flowable:assignee / candidateUsers 表达式 → 选择器状态；失败退化 custom 兜底不丢数据。 */
function parseApprover(assignee: string, candidate: string) {
  approverRole.value = ''
  approverUserId.value = ''
  approverCustomExpr.value = ''
  approverPickerModel.value = null
  const a = (assignee || '').trim()
  const c = (candidate || '').trim()
  // role：candidateUsers="${candidate.role('code')}"
  const role = c.match(/candidate\.role\s*\(\s*'((?:[^']|'')*)'\s*\)/)
  if (c && role) { approverType.value = 'role'; approverRole.value = role[1].replace(/''/g, "'"); return }
  // 三类主管
  if (/candidate\.supervisor\s*\(/.test(a)) { approverType.value = 'supervisor'; return }
  if (/candidate\.deptLeader\s*\(/.test(a)) { approverType.value = 'deptLeader'; return }
  if (/candidate\.topLeader\s*\(/.test(a)) { approverType.value = 'topLeader'; return }
  // user：assignee="${candidate.user(123)}"
  const user = a.match(/candidate\.user\s*\(\s*(\d+)\s*\)/)
  if (a && user) { approverType.value = 'user'; approverUserId.value = user[1]; return }
  // 无值=默认直接主管；有值但无法解析=高级表达式兜底
  if (!a && !c) { approverType.value = 'supervisor'; return }
  approverType.value = 'custom'
  approverCustomExpr.value = a || c
}
```
- [ ] **Step 3:** Replace the裸 assignee/candidateUsers panel block. Replace the entire `<template v-if="isUserTask">` inner approver region — lines 102-185 (the `assignee 预设` / `assignee (单人)` / `candidateUsers 角色` / `candidateUsers (多人)` form-items) — with the picker-driven UI:
```html
            <el-form-item label="审批人">
              <el-select
                v-model="approverType"
                style="width:100%"
                @change="onApproverTypeChange"
              >
                <el-option
                  v-for="o in APPROVER_OPTIONS"
                  :key="o.value"
                  :label="o.label"
                  :value="o.value"
                />
              </el-select>
            </el-form-item>
            <el-form-item
              v-if="approverType === 'role'"
              label="选择角色"
            >
              <el-select
                v-model="approverRole"
                filterable
                style="width:100%"
                placeholder="选择审批角色"
                @change="applyApprover"
              >
                <el-option
                  v-for="r in roleOptions"
                  :key="r.value"
                  :label="r.label"
                  :value="r.value"
                />
              </el-select>
            </el-form-item>
            <el-form-item
              v-else-if="approverType === 'user'"
              label="选择人员"
            >
              <el-input
                :model-value="approverUserId ? nameOf(approverUserId) : ''"
                readonly
                placeholder="未选择"
              >
                <template #append>
                  <el-button @click="approverPickerVisible = true">
                    选择
                  </el-button>
                </template>
              </el-input>
            </el-form-item>
            <el-form-item
              v-else-if="approverType === 'custom'"
              label="审批人表达式"
            >
              <el-input
                v-model="approverCustomExpr"
                placeholder="如 ${candidate.supervisor(applicantId)}"
                @input="applyApprover"
              />
              <div class="help">
                高级用法：直接填 Flowable 候选人表达式（仅当上方下拉无法满足时使用）
              </div>
            </el-form-item>
            <el-form-item>
              <el-button
                size="small"
                :loading="previewing"
                @click="previewAssignee"
              >
                预览实际审批人
              </el-button>
            </el-form-item>
            <el-form-item label="关联表单">
              <el-input
                v-model="selectedFormKey"
                placeholder="如 leave_v1"
                @input="onFormKeyChange"
              />
              <div class="help">
                此节点使用的表单标识；不填则继承流程默认表单
              </div>
            </el-form-item>
```
- [ ] **Step 4:** Add the apply/type-change/pick handlers + UserPicker. Add after `parseApprover` (these write the businessObject via existing `modeling().updateProperties`; SpEL 单引号转义复用 `spelStr`):
```ts
function onApproverTypeChange() {
  approverRole.value = ''
  approverUserId.value = ''
  approverCustomExpr.value = ''
  applyApprover()
}
/** 选择器状态 → flowable:assignee / candidateUsers（互斥写：role 写 candidateUsers 并清 assignee，反之亦然）。 */
function applyApprover() {
  if (!selected.value) return
  let assignee: string | undefined
  let candidate: string | undefined
  switch (approverType.value) {
    case 'supervisor': assignee = '${candidate.supervisor(applicantId)}'; break
    case 'deptLeader': assignee = '${candidate.deptLeader(applicantId)}'; break
    case 'topLeader':  assignee = '${candidate.topLeader(applicantId)}'; break
    case 'user':       assignee = approverUserId.value ? `\${candidate.user(${approverUserId.value})}` : undefined; break
    case 'role':       candidate = approverRole.value ? `\${candidate.role('${spelStr(approverRole.value)}')}` : undefined; break
    case 'custom':     {
      const e = approverCustomExpr.value.trim()
      // custom 落到 assignee（多数候选人表达式都是单人指派）；为空则清两者
      assignee = e || undefined
      break
    }
  }
  modeling()?.updateProperties(selected.value, {
    'flowable:assignee': assignee,
    'flowable:candidateUsers': candidate,
  })
}
function onApproverPicked(v: string | string[]) {
  approverUserId.value = Array.isArray(v) ? (v[0] || '') : v
  applyApprover()
}
```
- [ ] **Step 5:** Mount UserPicker. Just before the closing `</div>` of `.modeler-wrapper` (after the `</aside>`+`</div>` body block, before final `</div>` near template line 218-219), add:
```html
    <UserPicker
      v-model="approverPickerModel"
      :visible="approverPickerVisible"
      title="选择审批人"
      @update:visible="approverPickerVisible = $event"
      @confirm="onApproverPicked"
    />
```
- [ ] **Step 6:** Delete now-dead code: `selectedAssignee`/`selectedCandidateUsers`/`assigneePreset`/`candidateRolePreset` refs (lines 248,249,251,252) and their handlers `onAssigneeChange`/`onCandidateChange`/`onAssigneePreset`/`onCandidateRolePreset` (lines 366-389) — but **keep** `previewAssignee` and fix it to read from the new state. In `previewAssignee` (line 396) replace `const expr = selectedAssignee.value || selectedCandidateUsers.value` with:
```ts
  const bo = selected.value?.businessObject || {}
  const expr = (bo.get?.('flowable:assignee') || bo['flowable:assignee'] || bo.get?.('flowable:candidateUsers') || bo['flowable:candidateUsers'] || '')
```
- [ ] **Step 7:** `cd /home/karl/Working/TianXing/OA/oa-web && pnpm exec vue-tsc --noEmit 2>&1 | head -25`. 期望无报错（特别确认所有删掉的 ref 不再被模板引用）。Commit: `git add oa-web/src/components/BpmnModeler.vue oa-web/src/composables/useBpmnGenerator.ts && git commit -m "feat(flow-designer): approver picker/role-select replaces raw \${...} input; reverse-parse existing expr w/ custom fallback"`

---

### Task 4
**Files:** Modify /home/karl/Working/TianXing/OA/oa-web/src/components/BpmnModeler.vue (add gateway/sequenceFlow condition editor — new template block + state + read/write via moddle)

- [ ] **Step 1:** Add condition-editor state. After the approver state from Task 3, add:
```ts
import { OP_LABELS, OP_RAW, RAW_TO_OP, renderConditionValue } from '@/composables/useBpmnGenerator'
import type { WizardCondition } from '@/types/flowWizard'

const condField = ref('')
const condOp = ref<WizardCondition['op']>('gt')
const condValue = ref('')
const condRawExpr = ref('')     // 反解失败兜底：原始 ${...} 文本
const condParseFailed = ref(false)
const OP_OPTIONS: { label: string; value: WizardCondition['op'] }[] =
  (Object.keys(OP_LABELS) as WizardCondition['op'][]).map(k => ({ label: OP_LABELS[k], value: k }))
```
(Hoist the two `import` lines to the top import block.)
- [ ] **Step 2:** Reverse-parse conditionExpression on selection. In `syncSelection`, after the `parseApprover(...)` call, add:
```ts
  if (el.type === 'bpmn:SequenceFlow') parseCondition(bo)
```
Add the parser (reads `bo.conditionExpression.body`, e.g. `${days >= 3}`; field 来源:绑表单则下拉、否则手填):
```ts
/** 反解 sequenceFlow conditionExpression → 字段/比较/值；失败退化为原始表达式文本框。 */
function parseCondition(bo: any) {
  condField.value = ''
  condOp.value = 'gt'
  condValue.value = ''
  condRawExpr.value = ''
  condParseFailed.value = false
  const body: string = (bo?.conditionExpression?.body || bo?.conditionExpression?.get?.('body') || '').trim()
  if (!body) return
  // 形如 ${field op value}，op ∈ > >= < <= == !=，value 数值或 '字符串'
  const m = body.match(/^\$\{\s*([A-Za-z_]\w*)\s*(>=|<=|==|!=|>|<)\s*(.+?)\s*\}$/)
  if (!m) { condParseFailed.value = true; condRawExpr.value = body; return }
  condField.value = m[1]
  condOp.value = RAW_TO_OP[m[2]] || 'gt'
  let raw = m[3].trim()
  const str = raw.match(/^'((?:[^']|'')*)'$/)   // 字符串字面量去引号 + 反 SpEL 转义
  condValue.value = str ? str[1].replace(/''/g, "'") : raw
}
```
- [ ] **Step 3:** Add the condition editor template block. Insert immediately after the `</template>` that closes `v-if="isUserTask"` (was line 207), still inside `<el-form>`:
```html
          <template v-if="isSequenceFlow">
            <el-divider style="margin:12px 0">
              流转条件
            </el-divider>
            <template v-if="!condParseFailed">
              <el-form-item label="字段">
                <el-select
                  v-if="formFields && formFields.length"
                  v-model="condField"
                  filterable
                  clearable
                  placeholder="选择表单字段"
                  style="width:100%"
                  @change="applyCondition"
                >
                  <el-option
                    v-for="f in formFields"
                    :key="f.key"
                    :label="f.label || f.key"
                    :value="f.key"
                  />
                </el-select>
                <el-input
                  v-else
                  v-model="condField"
                  placeholder="字段名（未绑定表单，手填，如 days）"
                  @input="applyCondition"
                />
              </el-form-item>
              <el-form-item label="比较">
                <el-select
                  v-model="condOp"
                  style="width:100%"
                  @change="applyCondition"
                >
                  <el-option
                    v-for="o in OP_OPTIONS"
                    :key="o.value"
                    :label="o.label"
                    :value="o.value"
                  />
                </el-select>
              </el-form-item>
              <el-form-item label="值">
                <el-input
                  v-model="condValue"
                  placeholder="如 3 或 已通过"
                  @input="applyCondition"
                />
                <div class="help">
                  纯数字按数值比较；其它按文本比较（自动加引号）。留空字段=无条件（默认流转）
                </div>
              </el-form-item>
            </template>
            <el-form-item
              v-else
              label="条件表达式"
            >
              <el-input
                v-model="condRawExpr"
                type="textarea"
                :rows="2"
                @input="applyRawCondition"
              />
              <div class="help">
                现有条件无法用表单解析，已退化为原始表达式编辑（不会丢失原配置）
              </div>
              <el-button
                size="small"
                style="margin-top:6px"
                @click="condParseFailed = false"
              >
                改用简单条件
              </el-button>
            </el-form-item>
          </template>
          <template v-if="isGateway">
            <el-divider style="margin:12px 0">
              分支网关
            </el-divider>
            <div class="help">
              在画布上选中本网关「向外的箭头」即可为每条分支设置流转条件。
            </div>
          </template>
```
- [ ] **Step 4:** Add the write handlers (build/clear `conditionExpression` via moddle; 数值不加引号、字符串加引号且 SpEL 转义,复用 `renderConditionValue`):
```ts
/** 字段/比较/值 → conditionExpression ${field op value}；字段空=清空条件（默认流转线）。 */
function applyCondition() {
  if (!selected.value || !modeler) return
  const f = condField.value.trim()
  if (!f) { clearCondition(); return }
  const valExpr = condValue.value === '' ? "''" : renderConditionValue(condValue.value)
  const body = `\${${f} ${OP_RAW[condOp.value]} ${valExpr}}`
  writeConditionBody(body)
}
/** 兜底原始表达式直接写入（不解析）。 */
function applyRawCondition() {
  if (!condRawExpr.value.trim()) { clearCondition(); return }
  writeConditionBody(condRawExpr.value.trim())
}
function writeConditionBody(body: string) {
  const moddle = modeler.get('moddle')
  const expr = moddle.create('bpmn:FormalExpression', { body })
  modeling()?.updateProperties(selected.value, { conditionExpression: expr })
}
function clearCondition() {
  modeling()?.updateProperties(selected.value, { conditionExpression: undefined })
}
```
Note: `renderConditionValue` already returns entity-escaped output via `esc()`; but moddle re-escapes XML on serialize, so pass the **SpEL-escaped raw** value instead. Use this local wrapper rather than `renderConditionValue` to avoid double-escaping — replace the `valExpr` line in `applyCondition` with:
```ts
  const v = condValue.value
  const isNum = /^-?\d+(\.\d+)?$/.test(String(v).trim())
  const valExpr = v === '' ? "''" : (isNum ? String(v).trim() : `'${spelStr(String(v))}'`)
```
and drop the `renderConditionValue` import from this task (keep only `OP_LABELS, OP_RAW, RAW_TO_OP` in the Step 1 import). 期望:写入 body 形如 `${days >= 3}` 或 `${status == '已通过'}`,moddle 序列化后实体转义正确。
- [ ] **Step 5:** `cd /home/karl/Working/TianXing/OA/oa-web && pnpm exec vue-tsc --noEmit 2>&1 | head -25`. 期望无报错。Commit: `git add oa-web/src/components/BpmnModeler.vue oa-web/src/composables/useBpmnGenerator.ts && git commit -m "feat(flow-designer): visual condition editor for gateway/sequenceFlow (field/op/value) w/ reverse-parse + raw fallback"`

---

### Task 5
**Files:** Modify /home/karl/Working/TianXing/OA/oa-web/src/components/BpmnModeler.vue (.help style missing in scss lines 483-496; fieldPerm divider/label lines 194-206; loadTemplate confirm line 461)

- [ ] **Step 1:** 字段权限黑话改人话. Replace lines 194-206 (the `字段权限 (oa:fieldPerm)` divider + `readonly 字段` form-item + `complete 任务时...4xx` help) with friendly wording + 绑表单则字段下拉、否则手填:
```html
            <el-divider style="margin: 12px 0">
              本节点只读字段
            </el-divider>
            <el-form-item label="只读字段（审批人不可修改）">
              <el-select
                v-if="formFields && formFields.length"
                v-model="readonlyFieldsList"
                multiple
                clearable
                collapse-tags
                collapse-tags-tooltip
                placeholder="选择此节点不允许修改的表单字段"
                style="width:100%"
                @change="onFieldPermChange"
              >
                <el-option
                  v-for="f in formFields"
                  :key="f.key"
                  :label="f.label || f.key"
                  :value="f.key"
                />
              </el-select>
              <el-input
                v-else
                v-model="readonlyFieldsCsv"
                placeholder="字段名，用逗号分隔（如 days,reason）"
                @change="onFieldPermChange"
              />
              <div class="help">
                勾选的字段在本节点审批时只读、不可改动；留空表示均可修改。
              </div>
            </el-form-item>
```
- [ ] **Step 2:** Add `readonlyFieldsList` ref synced with CSV (so both dropdown and手填走同一落地). After `const readonlyFieldsCsv = ref('')` (line 253) add:
```ts
const readonlyFieldsList = ref<string[]>([])
```
In `syncSelection`, after `readonlyFieldsCsv.value = collectReadonlyFields(bo).join(',')` (line 335), add `readonlyFieldsList.value = collectReadonlyFields(bo)`. In `onFieldPermChange` (line 430), change the first line to read from whichever is active:
```ts
  const src = (props.formFields && props.formFields.length)
    ? readonlyFieldsList.value
    : readonlyFieldsCsv.value.split(',').map(s => s.trim()).filter(Boolean)
  const fields = src
```
(remove the old `const fields = readonlyFieldsCsv.value.split(...)` line).
- [ ] **Step 3:** 空白模板二次确认 + 发布措辞. Replace `loadTemplate` (line 461):
```ts
async function loadTemplate() {
  try {
    await ElMessageBox.confirm('将清空当前画布并载入空白模板，未保存内容会丢失。继续？', '新建空白流程', { type: 'warning' })
  } catch { return }
  await setXml(BLANK_TEMPLATE)
}
```
- [ ] **Step 4:** Add `.help` style (referenced since line 203/204 but never defined — currently inherits nothing). In the `<style scoped>` block, after `.muted {...}` (line 495) add:
```scss
.help { color: #94a3b8; font-size: 12px; line-height: 1.5; margin-top: 4px; }
```
- [ ] **Step 5:** `cd /home/karl/Working/TianXing/OA/oa-web && pnpm exec vue-tsc --noEmit 2>&1 | head -20`. 期望无报错。Commit: `git add oa-web/src/components/BpmnModeler.vue && git commit -m "feat(flow-designer): humanize readonly-field wording (dropdown when form bound) + blank-template confirm + .help style"`

---

### Task 6
**Files:** Verify — no file changes unless a build error surfaces. /home/karl/Working/TianXing/OA/oa-web (full build) + smoke

- [ ] **Step 1:** Full strict build: `cd /home/karl/Working/TianXing/OA/oa-web && pnpm build 2>&1 | tail -30`. 期望:`vue-tsc --noEmit` 通过 + `vite build` 成功(无 TS 错、无未使用变量报错)。若报"declared but never used"(删 ref 残留)→回到对应 Task 清理。
- [ ] **Step 2:** Confirm Designer-shard will pass `boundFormKey`/`formFields` — grep to verify the prop contract is honored once both shards land: `cd /home/karl/Working/TianXing/OA && grep -n "BpmnModeler\|boundFormKey\|formFields\|:form-fields\|:bound-form-key" oa-web/src/pages/flow/Designer.vue`. 期望:Designer 传 `:bound-form-key`/`:form-fields`(由 Designer 分片负责);若未传,本组件 props 可选、退化手填,build 不受影响。记录现状到最终汇报(不阻塞本分片)。
- [ ] **Step 3:** Smoke 不回归: `cd /home/karl/Working/TianXing/OA && ./scripts/oa-dev.sh restart && ./scripts/oa-dev.sh smoke 2>&1 | tail -20` (起服务用 `dangerouslyDisableSandbox`). 期望:359/0 全过(本分片纯前端组件,不应动 smoke 计数)。
- [ ] **Step 4:** 浏览器手测/截图(Playwright 或手动)关键路径:进入 `/flow/designer` → 高级模式 → ① 选中审批节点:类型显"审批节点"、审批人下拉 5+1 类、选"指定角色"出真实角色名下拉、选"指定人员"弹 UserPicker;② 画一条带网关的分支、选中出向箭头:字段/比较/值表单可填、生成 `${field op value}`;③ processKey 中文即提示(由 Designer 分片校验)。截图存证,汇报附路径。

## 阶段B — Designer顶栏(processKey校验/分类下拉/绑表单/隐藏黑话/确认)

> **阶段说明:** 本阶段只增删 Designer 顶栏/工具栏/prop 接线,不实现选人/条件逻辑(那归阶段A)。Designer 向 BpmnModeler 下传 `formFields` prop 供阶段A 的条件编辑字段下拉消费;两阶段对 `BpmnModeler.vue` 同一处 `defineProps` 的改动需合并(保留 `initialXml`+`formFields`,去重 `FormField` import)。

---

### Task 7
**Files:** Modify `/home/karl/Working/TianXing/OA/oa-web/src/pages/flow/Designer.vue`(顶栏 meta 区,行 43-77 + script 106-111 + 142-144)

- [ ] **Step 1:** 在 `<script setup>` 顶部 import 区(行 88-94 之后)加入分类常量与表单类型,与 FlowWizard 同款。把 `import { draftApi, flowApi } from '@/api/flow'`(行 94)替换为:
```ts
import { draftApi, flowApi, formSchemaApi } from '@/api/flow'
import type { FormField, FormSchemaObj } from '@/components/DynamicForm.vue'

const CATEGORY_OPTIONS = [
  { label: '人事', value: 'hr' },
  { label: '财务', value: 'fin' },
  { label: '行政', value: 'adm' },
  { label: '业务', value: 'biz' },
  { label: '通用', value: 'common' },
]
const PROCESS_KEY_RE = /^[a-zA-Z][a-zA-Z0-9_-]*$/
```
期望:`pnpm build` 不报 import/类型缺失。

- [ ] **Step 2:** 把 meta 区分类输入(行 63-68 的 `el-input v-model="meta.category"`)改为下拉:
```vue
        <el-form-item label="分类">
          <el-select
            v-model="meta.category"
            style="width:140px"
          >
            <el-option
              v-for="c in CATEGORY_OPTIONS"
              :key="c.value"
              :label="c.label"
              :value="c.value"
            />
          </el-select>
        </el-form-item>
```
期望:分类为中文下拉,默认"业务",无裸 `biz` 文本框。

- [ ] **Step 3:** processKey label 改"流程标识(英文)"并补禁改提示(行 48-55)。替换为:
```vue
        <el-form-item label="流程标识(英文)">
          <el-input
            v-model="meta.processKey"
            placeholder="字母开头，如 my-flow"
            :disabled="!!draftId"
            style="width:200px"
          >
            <template
              v-if="draftId"
              #suffix
            >
              <el-tooltip content="草稿已建，流程标识不可再改">
                <el-icon><Lock /></el-icon>
              </el-tooltip>
            </template>
          </el-input>
        </el-form-item>
```
并在图标 import(行 91 `from '@element-plus/icons-vue'`)追加 `Lock`:`import { Document, Promotion, Back, Lock } from '@element-plus/icons-vue'`。
期望:草稿态 processKey 灰显且有锁提示。

- [ ] **Step 4:** 名称 label 已是"名称 *"(行 56),把它改纯中文 `名称`(去 `*`,与分类风格一致;必填仍由 saveDraft 校验)。改 `<el-form-item label="名称 *">` → `<el-form-item label="名称">`。期望:label 无黑话星号(可保留,但统一)。

- [ ] **Step 5:** 在 `saveDraft`(行 141-144)的必填校验后加 processKey 格式校验,仅新建时校验(草稿态禁改无需):
```ts
async function saveDraft() {
  if (!meta.processKey || !meta.name) {
    ElMessage.error('流程标识与名称必填'); return
  }
  if (!draftId.value && !PROCESS_KEY_RE.test(meta.processKey)) {
    ElMessage.error('流程标识须字母开头，仅含字母/数字/下划线/连字符（不能有中文或空格）'); return
  }
  saving.value = true
```
期望:输入"我的流程"或带空格时点保存被 ElMessage 阻断、不发请求。

### Task 8
**Files:** Modify `/home/karl/Working/TianXing/OA/oa-web/src/pages/flow/Designer.vue`(顶栏 meta 区 + script,新增"绑定表单"下拉并下传 formFields)

- [ ] **Step 1:** 在 meta 表单"名称"与"分类"之间(改后的名称 form-item 之后)加可选绑定表单下拉:
```vue
        <el-form-item label="绑定表单(可选)">
          <el-select
            v-model="meta.formKey"
            filterable
            clearable
            placeholder="不绑定则条件字段手填"
            style="width:200px"
            @change="onFormKeyChange"
          >
            <el-option
              v-for="k in formKeyOptions"
              :key="k"
              :label="k"
              :value="k"
            />
          </el-select>
        </el-form-item>
```
期望:顶栏出现"绑定表单(可选)"可清空下拉。

- [ ] **Step 2:** `meta` reactive(行 106-111)加 `formKey` 字段:
```ts
const meta = reactive({
  processKey: '',
  name:       '',
  category:   'biz',
  remark:     '',
  formKey:    '',
})
```
期望:类型完整,无 TS 报错。

- [ ] **Step 3:** 在 script 中加表单候选与字段加载逻辑(放在 `meta` 定义之后)。复用 FlowWizard 同款 `formKeyOptions`/`formFields`/`loadFormKeys`/`loadFormFields`/`onFormKeyChange`:
```ts
const formKeyOptions = ref<string[]>([])
const formFields = ref<FormField[]>([])

async function loadFormKeys() {
  try {
    const list = await formSchemaApi.list()
    formKeyOptions.value = Array.from(new Set((list || []).map(s => s.formKey)))
  } catch {
    formKeyOptions.value = []
  }
}

async function loadFormFields(formKey: string) {
  formFields.value = []
  if (!formKey) return
  try {
    const row = await formSchemaApi.active(formKey, { silent: true })
    const schema = JSON.parse(row.schemaJson) as FormSchemaObj
    formFields.value = schema.fields || []
  } catch {
    formFields.value = []
  }
}

function onFormKeyChange(k: string) {
  loadFormFields(k)
}
```
期望:`pnpm build` 通过。

- [ ] **Step 4:** 在 `onMounted`(行 180-188)起始处调用 `loadFormKeys()`,并在 `loadDraft`/`loadDeployed` 还原 formKey 后加载字段。把 `onMounted` 改为:
```ts
onMounted(async () => {
  await loadFormKeys()
  const id  = route.params.id
  const key = route.query.key as string | undefined
  if (id && id !== 'new') {
    await loadDraft(Number(id))
  } else if (key) {
    await loadDeployed(key)
  }
  if (meta.formKey) await loadFormFields(meta.formKey)
})
```
注:`loadDraft`/`loadDeployed` 当前不读 formKey;若 draft 含 wizardModel(从向导转来)可后续解析,本片仅保证手选 formKey 即时生效,转高级保留向导 formKey 由 modeler-panel/解析分片处理。
期望:打开页面下拉有真实 formKey 列表;选中后 formFields 被填充。

- [ ] **Step 5:** 把 `formFields` 下传 BpmnModeler(行 79-84):
```vue
    <div class="oa-card modeler">
      <BpmnModeler
        ref="modelerRef"
        :initial-xml="initialXml"
        :form-fields="formFields"
      />
    </div>
```
期望:prop 接线完成;BpmnModeler 未声明该 prop 时 Vue 仅 attr 透传不报错,Task 9 补声明。

### Task 9
**Files:** Modify `/home/karl/Working/TianXing/OA/oa-web/src/components/BpmnModeler.vue`(defineProps 行 235-237,与 modeler-panel 分片合并)

- [ ] **Step 1:** 把 `defineProps`(行 235-237)扩展为接收 `formFields`(供条件编辑字段来源,modeler-panel 分片消费):
```ts
import type { FormField } from '@/components/DynamicForm.vue'

const props = defineProps<{
  initialXml?: string
  formFields?: FormField[]
}>()
```
注:`FormField` import 若 modeler-panel 分片已加则去重保留一处。`props.formFields` 由 modeler-panel 分片在条件/选人面板里读取(无则为空数组 → 退化手填)。
期望:Designer 下传不再产生未声明 prop 透传;`pnpm build` 通过。

### Task 10
**Files:** Modify `/home/karl/Working/TianXing/OA/oa-web/src/components/BpmnModeler.vue`(工具栏行 3-65 + loadTemplate 行 461 + BLANK_TEMPLATE 行 258-275)

- [ ] **Step 1:** 把"导入 XML/导出 XML"从主工具栏(行 11-22 的两个 `el-button`)移出 `el-button-group`,改为收进"更多"下拉(普通管理员默认看不到一堆 XML 黑话)。先把第一个 button-group(行 4-23)缩为仅"空白模板":
```vue
      <el-button-group>
        <el-button
          :icon="Document"
          @click="loadTemplate"
        >
          空白模板
        </el-button>
      </el-button-group>
```
期望:工具栏首组只剩"空白模板"。

- [ ] **Step 2:** 在缩放 button-group(行 38-57)之后、隐藏 file input(行 58-64)之前,插入"更多"下拉收纳导入/导出:
```vue
      <el-dropdown
        style="margin-left:8px"
        trigger="click"
      >
        <el-button :icon="MoreFilled">
          更多
        </el-button>
        <template #dropdown>
          <el-dropdown-menu>
            <el-dropdown-item @click="fileInput?.click()">
              <el-icon><Upload /></el-icon> 导入 XML 文件
            </el-dropdown-item>
            <el-dropdown-item @click="downloadXml">
              <el-icon><Download /></el-icon> 导出 XML 文件
            </el-dropdown-item>
          </el-dropdown-menu>
        </template>
      </el-dropdown>
```
并在图标 import(行 230-233)追加 `MoreFilled`:`Document, Upload, Download, Back, Right, ZoomIn, ZoomOut, FullScreen, MoreFilled`。
期望:导入/导出收进"更多"菜单,主栏不再直摆 XML 黑话;功能仍可用(高级用户可达)。

- [ ] **Step 3:** 移除 BLANK_TEMPLATE 中面向工程师的 `targetNamespace` 黑话展示影响 —— 它在模板字符串内不显示给用户,保留 XML 合法性即可(Flowable/bpmn-js 需要命名空间)。**不删 targetNamespace 属性**(删了 importXML/部署会异常),仅确认它不出现在任何用户可见 label/输入框。检索确认无 UI 暴露:
```bash
grep -n "targetNamespace" /home/karl/Working/TianXing/OA/oa-web/src/components/BpmnModeler.vue
```
期望:仅出现在 BLANK_TEMPLATE 字符串(行 264 附近),无 form-item/label 暴露;无需改动即满足"隐藏黑话"。

- [ ] **Step 4:** "空白模板"加二次确认(避免误清画布)。把 `loadTemplate`(行 461)改为:
```ts
async function loadTemplate() {
  try {
    await ElMessageBox.confirm('将清空当前画布并载入空白模板，未保存内容会丢失。继续？', '新建空白', { type: 'warning' })
  } catch { return }
  await setXml(BLANK_TEMPLATE)
}
```
注:`ElMessageBox` 已在行 228 import,无需新增。
期望:点"空白模板"先弹确认,取消则不清画布。

### Task 11
**Files:** Modify `/home/karl/Working/TianXing/OA/oa-web/src/pages/flow/Designer.vue`(发布按钮文案行 37-39 + publish 确认行 166-178)

- [ ] **Step 1:** 发布按钮文案(行 38)"发布到 Flowable"改"发布/启用流程":
```vue
        <el-button
          type="success"
          :icon="Promotion"
          :loading="publishing"
          :disabled="!draftId"
          @click="publish"
        >
          发布/启用流程
        </el-button>
```
期望:按钮文案去掉 "Flowable" 黑话。

- [ ] **Step 2:** publish 确认文案(行 169-170)去黑话(Designer 已有 confirm,仅改措辞):
```ts
    await ElMessageBox.confirm(
      `将发布并启用流程 [${meta.name || meta.processKey}]，会生成新版本并对发起人开放。继续？`, '发布/启用流程', { type: 'warning' },
    )
```
期望:发布弹窗为人话,无 "部署到 Flowable" 黑话。

- [ ] **Step 3:** 顶栏副标题(行 11-13)去 BPMN/Flowable 黑话,改面向管理员措辞:
```vue
        <p class="page-subtitle">
          高级模式：自由编排审批流程图，可保存草稿或发布启用
        </p>
```
期望:副标题无 "BPMN 2.0 / Flowable" 黑话。

### Task 12 (验证 + 提交)
**Files:** none(构建 + git)

- [ ] **Step 1:** 类型/构建验证(vue-tsc 严格):
```bash
cd /home/karl/Working/TianXing/OA/oa-web && pnpm build 2>&1 | tail -20
```
期望:`vue-tsc --noEmit` 与 `vite build` 均 0 退出,无类型错误。若 modeler-panel 分片尚未合并,Task 9 的 `formFields` prop 声明保证 Designer 下传不报错。

- [ ] **Step 2:** 启服务手测(dangerouslyDisableSandbox 起后台),Playwright/浏览器看顶栏:分类中文下拉、绑定表单下拉有真实 formKey、processKey 输中文点保存被阻断、草稿态 processKey 锁定提示、工具栏"更多"收纳导入导出、空白模板/发布二次确认:
```bash
/home/karl/Working/TianXing/OA/scripts/oa-dev.sh start
```
期望:UI 表现符合上述各点;截图存档(高级模式顶栏中文化 + 工具栏)。

- [ ] **Step 3:** smoke 不回归:
```bash
/home/karl/Working/TianXing/OA/scripts/oa-dev.sh smoke 2>&1 | tail -15
```
期望:359/0 全过(本分片纯前端,不应影响 smoke 断言)。

- [ ] **Step 4:** 精确提交(Conventional Commits,只 add 本分片改动文件):
```bash
cd /home/karl/Working/TianXing/OA && git add oa-web/src/pages/flow/Designer.vue oa-web/src/components/BpmnModeler.vue && git commit -m "feat(flow-designer): 高级模式顶栏/工具栏中文化与双模式接线(spec#2 P2)

- processKey 改流程标识(英文)+格式校验+草稿禁改提示
- 分类改下拉(复用 P1 CATEGORY_OPTIONS,默认业务)
- 顶栏加可选绑定表单下拉,formFields 下传 BpmnModeler 供条件编辑
- 工具栏导入/导出 XML 收进更多下拉,空白模板/发布二次确认
- 发布到 Flowable→发布/启用流程,去 BPMN/Flowable 黑话"
```
期望:仅这两个文件入提交;commit 成功。

---

---

## 执行建议

- **先做阶段A**:其首个 Task 即从 `useBpmnGenerator` 导出共享 helper(`spelStr`/`OP_MAP`/`renderConditionValue` 改 `export` + 新增 `OP_LABELS`/`OP_RAW`/`RAW_TO_OP`),后续选人/条件面板才能复用;阶段A 同时在 `BpmnModeler.vue` 的 `defineProps` 落地 `formFields?: FormField[]`(及 `boundFormKey?`)的 prop 定义。
- **再做阶段B**:阶段B 顶栏"绑定表单"下拉把 `formFields` 下传 BpmnModeler,**依赖阶段A 已声明的 prop 定义**(两阶段改同一处 `defineProps`,合并保留 `initialXml`+`formFields`、去重 `FormField` import,勿重复声明)。
- **每阶段末**:`cd /home/karl/Working/TianXing/OA/oa-web && pnpm build`(vue-tsc 严格 + vite build,确认无类型错/无未使用变量残留)。
- **全部完成后端到端验证**:起服务(`dangerouslyDisableSandbox`)→ `/flow/designer` 高级模式画一条"金额>5000走总经理"的条件分流流程(网关 + 带条件出向箭头 + 审批人选总经理角色/人员)→ 保存草稿 → 发布/启用 → 发起一笔验证按条件分流;最后 `./scripts/oa-dev.sh smoke` 确认 359/0 不回归。
