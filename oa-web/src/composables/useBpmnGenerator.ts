// /home/karl/Working/TianXing/OA/oa-web/src/composables/useBpmnGenerator.ts
// spec#2 P1 BPMN 生成器：FlowWizardModel → 合法 BPMN 2.0 XML（含 bpmndi DI）。
// 纯字符串/模板拼装 + 转义；生成后用 bpmn-js 自带 moddle 解析校验合法性。
import type { FlowWizardModel, WizardCondition, WizardNode } from '@/types/flowWizard'

// ───────────────────────── 工具 ─────────────────────────

/** XML 文本/属性转义。注意 ${...} 表达式里的 > < 也必须转义成实体。 */
function esc(s: unknown): string {
  return String(s ?? '')
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;')
    .replace(/'/g, '&apos;')
}

/**
 * SpEL 字符串字面量转义：把值里的单引号翻倍（SpEL 用 '' 表示字面单引号）。
 * 必须在嵌入 `'...'` SpEL 字面量「之前」调用，再交给 esc() 做 XML 转义；
 * 否则自由文本(条件值/角色code)里的 ' 会击穿 SpEL 字面量，致条件恒真/越权(运行期注入)。
 */
export function spelStr(s: unknown): string {
  return String(s ?? '').replace(/'/g, "''")
}

const PROCESS_KEY_RE = /^[a-zA-Z][a-zA-Z0-9_-]*$/

/** op → SpEL 运算符（用 XML 实体，因将嵌入 ${...} 文本节点/属性）。 */
export const OP_MAP: Record<WizardCondition['op'], string> = {
  gt: '&gt;', ge: '&gt;=', lt: '&lt;', le: '&lt;=', eq: '==', ne: '!=',
}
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

/**
 * 数值不加引号；字符串加单引号（值本身仍走 esc）。
 * 有意取舍：用正则识别「数字样式字符串」(如文本框输入的 "5000") 也按数字渲染，
 * 这样「金额 > 5000」即便用户在文本输入框里填，仍生成 ${amount > 5000} 数值比较；
 * 若改成 typeof-only，"5000" 会退化成 ${amount > '5000'} 字符串比较致误判，故不改。
 */
export function renderConditionValue(value: string | number): string {
  const isNum = typeof value === 'number' || /^-?\d+(\.\d+)?$/.test(String(value).trim())
  return isNum ? String(value).trim() : `'${esc(spelStr(String(value)))}'`
}

/** 生成 conditionExpression 文本：${field op value}。 */
function conditionExpr(c: WizardCondition): string {
  return `\${${esc(c.field)} ${OP_MAP[c.op]} ${renderConditionValue(c.value)}}`
}

/** 单人审批的 assignee 表达式（supervisor/deptLeader/topLeader/user）。 */
function singleAssigneeExpr(n: WizardNode): string {
  switch (n.approverType) {
    case 'supervisor': return '${candidate.supervisor(applicantId)}'
    case 'deptLeader': return '${candidate.deptLeader(applicantId)}'
    case 'topLeader':  return '${candidate.topLeader(applicantId)}'
    case 'user':       return `\${candidate.user(${n.approverValue ?? ''})}`
    default:           return ''
  }
}

/** multiInstance collection 表达式（会签/或签用，后端契约新增的 *List 方法）。 */
function collectionExpr(n: WizardNode): string {
  switch (n.approverType) {
    case 'supervisor': return '${candidate.supervisorList(applicantId)}'
    case 'deptLeader': return '${candidate.deptLeaderList(applicantId)}'
    case 'topLeader':  return '${candidate.topLeaderList(applicantId)}'
    case 'user':       return `\${candidate.userList(${n.approverValue ?? ''})}`
    case 'role':       return `\${candidate.roleList('${spelStr(n.approverValue ?? '')}')}`
    default:           return ''
  }
}

// ───────────────────────── 校验 ─────────────────────────

/** 校验向导模型；返回中文错误数组，空数组=通过。 */
export function validateModel(m: FlowWizardModel): string[] {
  const errs: string[] = []
  if (!m.processKey?.trim()) errs.push('流程标识（processKey）不能为空')
  else if (!PROCESS_KEY_RE.test(m.processKey.trim())) errs.push('流程标识只能用英文字母开头，含字母/数字/下划线/连字符（防中文导致部署失败）')
  if (!m.name?.trim()) errs.push('流程名称不能为空')
  if (!m.formKey?.trim()) errs.push('请选择绑定的表单')
  if (!Array.isArray(m.nodes) || m.nodes.length === 0) errs.push('至少需要一个审批节点')

  ;(m.nodes || []).forEach((n, i) => {
    const tag = `第 ${i + 1} 个节点（${n.name || '未命名'}）`
    if (!n.name?.trim()) errs.push(`${tag}：节点名称不能为空`)
    if (!n.approverType) errs.push(`${tag}：未选择审批人类型`)
    if ((n.approverType === 'role' || n.approverType === 'user') && !n.approverValue?.trim()) {
      errs.push(`${tag}：${n.approverType === 'role' ? '请选择审批角色' : '请指定审批人'}`)
    }
    if (n.condition) {
      if (!n.condition.field?.trim()) errs.push(`${tag}：跳过条件未选择表单字段`)
      if (!OP_MAP[n.condition.op]) errs.push(`${tag}：跳过条件比较符非法`)
      if (n.condition.value === '' || n.condition.value === undefined || n.condition.value === null) {
        errs.push(`${tag}：跳过条件未填写比较值`)
      }
    }
    (n.cc || []).forEach((c, j) => {
      if (!c.value?.trim()) errs.push(`${tag}：第 ${j + 1} 个抄送对象未选择`)
    })
  })
  return errs
}

// ───────────────────────── 生成 ─────────────────────────

interface DiShape { id: string; w: number; h: number; x: number; y: number; cy: number }

/** 单个 userTask 的 XML（含 extensionElements: oa:fieldPerm / oa:cc，及会签/或签 multiInstance）。 */
function buildUserTask(n: WizardNode, idx: number, formKey: string): string {
  const id = `node_${idx}`
  const multi = n.mode === 'and' || n.mode === 'or'
  const lines: string[] = []

  let attrs = `id="${id}" name="${esc(n.name)}" flowable:formKey="${esc(formKey)}"`
  if (!multi) {
    if (n.approverType === 'role') {
      attrs += ` flowable:candidateUsers="${esc(`\${candidate.role('${spelStr(n.approverValue ?? '')}')}`)}"`
    } else {
      attrs += ` flowable:assignee="${esc(singleAssigneeExpr(n))}"`
    }
  } else {
    // 会签/或签：assignee 取 multiInstance 的逐实例变量
    attrs += ` flowable:assignee="${esc('${assignee_var}')}"`
  }
  lines.push(`    <userTask ${attrs}>`)

  const ro = n.readonlyFields ?? []
  const cc = n.cc ?? []
  if (ro.length || cc.length) {
    lines.push('      <extensionElements>')
    for (const f of ro) lines.push(`        <oa:fieldPerm field="${esc(f)}" mode="readonly"/>`)
    for (const c of cc) lines.push(`        <oa:cc type="${esc(c.type)}" value="${esc(c.value)}"/>`)
    lines.push('      </extensionElements>')
  }

  if (multi) {
    const completion = n.mode === 'and'
      ? esc('${nrOfCompletedInstances == nrOfInstances}')   // 会签：全部完成
      : esc('${nrOfCompletedInstances >= 1}')               // 或签：一人即过
    lines.push(`      <multiInstanceLoopCharacteristics isSequential="false" flowable:collection="${esc(collectionExpr(n))}" flowable:elementVariable="assignee_var">`)
    lines.push(`        <completionCondition>${completion}</completionCondition>`)
    lines.push('      </multiInstanceLoopCharacteristics>')
  }

  lines.push('    </userTask>')
  return lines.join('\n')
}

/** 向导模型 → BPMN 2.0 XML 字符串（含 DI）。同步生成，非法不在此抛错（交由 validateBpmnXml）。 */
function renderBpmn(m: FlowWizardModel): string {
  const nodes = m.nodes
  const proc: string[] = []
  const flows: { id: string; src: string; tgt: string; cond?: string }[] = []
  let flowIdx = 0
  const addFlow = (src: string, tgt: string, cond?: string): string => {
    const id = `f${flowIdx++}`
    flows.push({ id, src, tgt, cond })
    return id
  }

  const nodeId = (i: number) => `node_${i}`
  const gwId = (i: number) => `gw_${i}`
  // 到达节点 i 的"入口元素"：有条件→其网关，否则→节点本身；越界→end
  const entryRef = (i: number) => (i >= nodes.length ? 'end' : (nodes[i].condition ? gwId(i) : nodeId(i)))

  proc.push('    <startEvent id="start" name="发起" flowable:initiator="applicantUsername"/>')

  // 入边归"前驱"所有：条件节点负责 gw->node / gw->skip / node->next；
  // 普通节点仅当其前驱"非条件节点"时才补一条 prev->node（否则前驱已连过来，避免重复连线）。
  let prevRef = 'start'
  let prevWasConditioned = false
  for (let i = 0; i < nodes.length; i++) {
    const n = nodes[i]
    const nextEntry = entryRef(i + 1)
    if (n.condition) {
      // 先占位，待 default flow(跳过分支) id 确定后回填 default 属性
      const gwPushIdx = proc.length
      proc.push('')
      if (!prevWasConditioned) addFlow(prevRef, gwId(i))     // 前驱 → 网关
      addFlow(gwId(i), nodeId(i), conditionExpr(n.condition)) // 命中条件 → 节点
      const skipFlowId = addFlow(gwId(i), nextEntry)         // 不命中 → 跳过到下一入口（=default，无 conditionExpression）
      proc[gwPushIdx] = `    <exclusiveGateway id="${gwId(i)}" name="${esc(n.name)}条件" default="${skipFlowId}"/>`
      proc.push(buildUserTask(n, i, m.formKey))
      addFlow(nodeId(i), nextEntry)                           // 审批完成 → 下一入口
      prevRef = nodeId(i)
      prevWasConditioned = true
    } else {
      if (!prevWasConditioned) addFlow(prevRef, nodeId(i))
      proc.push(buildUserTask(n, i, m.formKey))
      prevRef = nodeId(i)
      prevWasConditioned = false
    }
  }
  if (nodes.length === 0) addFlow('start', 'end')
  else if (!prevWasConditioned) addFlow(prevRef, 'end')      // 末节点若为条件节点，其 node->end 已连
  proc.push('    <endEvent id="end" name="结束"/>')

  const flowXml = flows.map((f) =>
    f.cond
      ? `    <sequenceFlow id="${f.id}" sourceRef="${f.src}" targetRef="${f.tgt}"><conditionExpression xsi:type="tFormalExpression">${f.cond}</conditionExpression></sequenceFlow>`
      : `    <sequenceFlow id="${f.id}" sourceRef="${f.src}" targetRef="${f.tgt}"/>`,
  )

  // ── 线性 DI 布局：从左到右，元素中线对齐 ──
  const Y = 160, TASK_W = 110, TASK_H = 70, EV = 36, GW = 50, GAP = 70
  const shapes: DiShape[] = []
  let x = 150
  const place = (id: string, w: number, h: number) => {
    const y = Y + (TASK_H - h) / 2
    shapes.push({ id, w, h, x, y, cy: y + h / 2 })
    x += w + GAP
  }
  place('start', EV, EV)
  for (let i = 0; i < nodes.length; i++) {
    if (nodes[i].condition) place(gwId(i), GW, GW)
    place(nodeId(i), TASK_W, TASK_H)
  }
  place('end', EV, EV)
  const byId = Object.fromEntries(shapes.map((s) => [s.id, s]))

  const diShapes = shapes.map((s) =>
    `      <bpmndi:BPMNShape id="Shape_${s.id}" bpmnElement="${s.id}"><omgdc:Bounds x="${s.x}" y="${s.y}" width="${s.w}" height="${s.h}"/></bpmndi:BPMNShape>`)
  const diEdges = flows.map((f) => {
    const a = byId[f.src]; const b = byId[f.tgt]
    if (!a || !b) return ''
    return `      <bpmndi:BPMNEdge id="Edge_${f.id}" bpmnElement="${f.id}"><omgdi:waypoint x="${a.x + a.w}" y="${a.cy}"/><omgdi:waypoint x="${b.x}" y="${b.cy}"/></bpmndi:BPMNEdge>`
  }).filter(Boolean)

  return `<?xml version="1.0" encoding="UTF-8"?>
<definitions xmlns="http://www.omg.org/spec/BPMN/20100524/MODEL"
             xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"
             xmlns:flowable="http://flowable.org/bpmn"
             xmlns:oa="http://tianxing-oa.com/bpmn"
             xmlns:bpmndi="http://www.omg.org/spec/BPMN/20100524/DI"
             xmlns:omgdc="http://www.omg.org/spec/DD/20100524/DC"
             xmlns:omgdi="http://www.omg.org/spec/DD/20100524/DI"
             targetNamespace="http://tianxing-oa.com/processes">
  <process id="${esc(m.processKey)}" name="${esc(m.name)}" isExecutable="true">
${proc.join('\n')}
${flowXml.join('\n')}
  </process>
  <bpmndi:BPMNDiagram id="BPMNDiagram_${esc(m.processKey)}">
    <bpmndi:BPMNPlane id="BPMNPlane_${esc(m.processKey)}" bpmnElement="${esc(m.processKey)}">
${diShapes.join('\n')}
${diEdges.join('\n')}
    </bpmndi:BPMNPlane>
  </bpmndi:BPMNDiagram>
</definitions>`
}

/**
 * 用 bpmn-js 自带 moddle 解析校验合法性（headless：不挂 DOM、不渲染）。
 * 致命解析错误会 throw；未注册命名空间（flowable:/oa:）按现网范本一样宽容放行。
 * 注意：不直接 import 'bpmn-moddle'（非 oa-web 直接依赖，vite/vue-tsc 解析不到）。
 */
async function validateBpmnXml(xml: string): Promise<void> {
  // 动态 import，避免在不需要校验时把 bpmn-js 全量打进首屏
  const { default: BpmnModeler } = await import('bpmn-js/lib/Modeler')
  const headless = new BpmnModeler()
  try {
    await headless.importXML(xml) // 失败抛异常；warnings 不致命
  } finally {
    try { headless.destroy() } catch { /* ignore */ }
  }
}

/**
 * 主入口：向导模型 → BPMN XML。先 validateModel；再渲染；再 moddle 解析校验。任一不过则抛错。
 */
export async function generateBpmn(m: FlowWizardModel): Promise<string> {
  const errs = validateModel(m)
  if (errs.length) throw new Error('流程配置不合法：\n' + errs.join('\n'))
  const xml = renderBpmn(m)
  try {
    await validateBpmnXml(xml)
  } catch (e: unknown) {
    const msg = e instanceof Error ? e.message : String(e)
    throw new Error('生成的 BPMN 未通过解析校验：' + msg)
  }
  return xml
}

/** 同步版（不做 moddle 校验，仅 validateModel + 渲染）。预览/草稿暂存等无需异步场景用。 */
export function generateBpmnSync(m: FlowWizardModel): string {
  const errs = validateModel(m)
  if (errs.length) throw new Error('流程配置不合法：\n' + errs.join('\n'))
  return renderBpmn(m)
}

export function useBpmnGenerator() {
  return { validateModel, generateBpmn, generateBpmnSync }
}
