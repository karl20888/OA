# 流程设计器双模式重构（spec#2）设计文档

- 日期：2026-06-03
- 关联：承接 spec#1（`2026-06-03-flow-approval-ux-revamp-design.md` §10 蓝图占位）。spec#1 已完成（审批抽屉/真抄送/姓名/工作台等,14 提交在 main）。
- 范围：本 spec 分两阶段——**P1 向导式建流程（即做）** + **P2 高级模式打磨（后续）**。先 plan+实现 P1,P2 作蓝图,随后单独 plan。
- 背景：spec#1 调研确认现有流程设计器（`Designer.vue`+`BpmnModeler.vue`）是"工程师 demo 级"——满屏 `assignee`/`${candidate.role('hr')}` 黑话、无法配条件分支、中英混合 20+ 处,普通行政人员无法自助建流程。用户决策:普通用户走**向导**(彻底不见 BPMN 画布),管理员可切**高级模式**(bpmn-js 画布,打磨后)。

---

## 1. 目标与非目标

### 目标
**P1 向导**:让不懂 BPMN 的行政人员在"竖向流程构建器"里自助搭出可用的审批流并发布:
1. 竖向流程构建器 UI（钉钉/飞书式）:发起人 → 逐级审批节点 → 结束,节点间"+"插入,点节点右侧编辑。
2. 每级审批节点支持:审批人(直接主管/部门负责人/顶级负责人/角色/指定人 5 类)、审批方式(单人/会签/或签)、跳过条件(绑定表单字段 + 比较 + 值)、办结抄送(人/角色)、字段只读。
3. 绑定已有表单(formKey),其字段驱动"跳过条件"下拉。
4. **BPMN 生成器**(前端):向导模型 → 合法 BPMN 2.0 XML(含 DI 布局),走现有草稿/发布。
5. 发布后端到端可用:真部署 → 流程目录可发起 → 推送到正确审批人。

**P2 高级模式**:把现有 bpmn-js 画布打磨到可交付:术语全中文化、审批人选人/选角色组件(生成 `${candidate.*}`)、网关/连线条件表单编辑、隐藏 XML 导入导出与命名空间黑话、processKey 校验、分类下拉、关键操作二次确认。

### 非目标
- 向导 MVP **不做**:定时提醒(boundaryEvent timer)、真 if/else 多路径分支、并行网关、服务任务/委托——这些只在高级模式(bpmn-js)里手工配。
- 不改 Flowable 引擎能力;不做 BPMN→向导反解(向导→高级单向)。
- 不改 spec#1 已交付的审批/抄送/列表。

---

## 2. 现状关键事实（来自 spec#1 调研，已二次确认）

- **候选人解析器**（`oa-flow-service/.../extension/CandidateResolverBean.java`,`@Component("candidate")`）已提供 5 个 SpEL 方法,向导审批人 5 类一一对应:
  - `candidate.supervisor(applicantId)` 直接主管 / `deptLeader(applicantId)` 部门负责人 / `topLeader(applicantId)` 顶级负责人 → `flowable:assignee`
  - `candidate.role('hr')` 角色(逗号分隔多候选) → `flowable:candidateUsers`
  - `candidate.user(id)` 指定人 → `flowable:assignee`
- **BPMN 结构范本**（`leave.bpmn20.xml`）:`startEvent(flowable:initiator="applicantUsername")` → `userTask(flowable:assignee/candidateUsers, flowable:formKey, oa:fieldPerm extensionElements)` → `exclusiveGateway` + `sequenceFlow/conditionExpression ${days >= 3}` → `endEvent`;含 `bpmndi:BPMNDiagram` 图形坐标。命名空间 `flowable=http://flowable.org/bpmn`、`oa=http://tianxing-oa.com/bpmn`。
- **发布链路**(spec#1 已记):前端 `draftApi.create/update/publish` 或 `flowApi.deploy(name,category,bpmnXml)` → Rust `/flow/drafts*` 或 `/flow/definitions/deploy` → Java `/deployments`。**生成的 bpmnXml 直接喂这条链即可,无需新后端。**
- **可复用件**:spec#1 的 `components/flow/UserPicker.vue`(选人)、`composables/useUserNames.ts`;org `/roles`(list_roles,选角色下拉);`formSchemaApi.list/active`(选表单+取字段 schema);`BpmnViewer.vue`(只读预览高亮)。
- **现有设计器文件**:`oa-web/src/pages/flow/Designer.vue`(顶栏 meta + 嵌 BpmnModeler)、`components/BpmnModeler.vue`(画布+节点属性面板,P2 打磨对象)。

---

## 3. 架构:两模式 + 入口/权限

- 路由 `flow/designer`(及 `flow/designer/:id` 编辑草稿):**默认渲染向导**(`FlowWizard.vue`)。
- 有流程设计权限者(如 `flow.definition.write`/管理员,沿用现有门控)显示「**高级模式**」切换按钮 → 渲染现有 `Designer.vue`/`BpmnModeler.vue`(P2 打磨版)。普通用户无此按钮、彻底不见画布。
- **向导→高级 单向**:向导可"转高级模式继续编辑"(把生成的 bpmnXml 交给画布);画布改过后不提供"转回向导"(避免不可靠反解)。一次性提示用户该约束。
- 向导与高级**共用同一草稿载体**(`flow_definition_draft.bpmn_xml`):向导保存草稿 = 存生成的 bpmnXml(+ 可选存向导模型 JSON 以便继续用向导编辑,见 §4 持久化)。

---

## 4. 向导数据模型（FlowWizardModel）

前端 TS 类型(也是草稿里附存的 JSON,便于"再次用向导编辑"):
```ts
interface WizardCondition { field: string; op: 'gt'|'ge'|'lt'|'le'|'eq'|'ne'; value: string|number }
interface WizardCc { type: 'role'|'user'; value: string }            // role=角色code, user=用户id
interface WizardNode {
  id: string                                                          // 前端生成,稳定key
  name: string                                                        // "总经理审批"
  approverType: 'supervisor'|'deptLeader'|'topLeader'|'role'|'user'
  approverValue?: string                                             // role→角色code; user→用户id; 其余空
  mode: 'single'|'and'|'or'                                          // 单人/会签(全部)/或签(一人)
  condition?: WizardCondition                                        // 跳过条件(空=必经)
  cc?: WizardCc[]
  readonlyFields?: string[]                                          // 表单字段key
}
interface FlowWizardModel {
  processKey: string; name: string; category: string; formKey: string
  nodes: WizardNode[]
}
```
- 校验:processKey 必填且 `^[a-zA-Z][a-zA-Z0-9_-]*$`(英文起头,防中文致部署失败);name 必填;formKey 必选;至少 1 个审批节点;condition.field 必须属于所绑表单字段。
- 持久化:草稿表新增可选列 `wizard_model TEXT`(存 FlowWizardModel JSON);若存在则向导加载它继续编辑,否则只有 bpmnXml(高级模式编辑过)→ 向导入口禁用/提示"已转高级"。

---

## 5. BPMN 生成器（前端,技术核心）`composables/useBpmnGenerator.ts`

输入 FlowWizardModel,输出 BPMN 2.0 XML 字符串(仿 leave.bpmn20.xml 格式),纯前端字符串/模板拼装 + 转义:

**节点序列**:start → (按 nodes 顺序) → end。线性主链。
- **start**:`<startEvent id="start" name="发起" flowable:initiator="applicantUsername"/>`。
- **每个审批节点**:`<userTask id="node_{i}" name="{name}" flowable:formKey="{formKey}" {assignee|candidateUsers}>`:
  - supervisor/deptLeader/topLeader/user → `flowable:assignee="${candidate.{type}(applicantId)}"`(user 用 `candidate.user({value})`)。
  - role → `flowable:candidateUsers="${candidate.role('{value}')}"`。
  - **只读字段** → `<extensionElements>` 内逐个 `<oa:fieldPerm field="{f}" mode="readonly"/>`。
  - **会签/或签** → `<multiInstanceLoopCharacteristics isSequential="false" flowable:collection="${candidate.list(...)}" flowable:elementVariable="assignee_var">`(assignee 改用 `${assignee_var}`);会签 `completionCondition ${nrOfCompletedInstances == nrOfInstances}`、或签 `${nrOfCompletedInstances >= 1}`。(实现细节:需在 candidate bean 加 `list(...)` 返回 List 供 collection;见 §8 后端微调。)
- **跳过条件**:若节点带 condition,在其前插 `exclusiveGateway gw_{i}` + 两条流:命中 `${ {field} {op符} {value} }` → 该节点;否则 → 跳到下一节点(或 end)。op 映射 `gt→>`,`ge→>=`…,数值不加引号、字符串加引号。
- **抄送**:节点不进 BPMN 主链(Flowable 不原生抄送);改为在节点 `<extensionElements>` 标 `<oa:cc type="role|user" value="..."/>`,由 spec#1 的事件回流/办结钩子读取写 `flow_cc`(P1 先生成标记 + 在 complete 时落 cc;若回流改动大,P1 可先只支持"发起时抄送",节点级抄送降级为 P1.5——**设计取 节点级抄送标记入 XML,落地由 flow_cc 消费**,详见 §8)。
- **DI 布局**:线性从左到右,node x = 150 + i·180,y 固定;gateway 内联在节点前。生成 `bpmndi:BPMNDiagram` 保证预览/高级模式有图(参照 `scripts/gen_bpmn_di.py` 的布局思路,前端 JS 版)。

**正确性保障**:生成后用 bpmn-moddle(bpmn-js 自带)`fromXML` 解析一遍校验合法性,失败则报错不发布。

---

## 6. 竖向流程构建器 UI `pages/flow/FlowWizard.vue` + 子组件

- 顶部:基本信息(名称、流程标识 processKey、绑定表单下拉[formSchemaApi.list]、分类下拉)。
- 主体:竖向链 `发起人 → [节点卡]…→ 结束`,节点间「+」插入(`components/flow/wizard/WizardChain.vue` + `WizardNodeCard.vue`);条件以节点上方的"仅当 X"标签呈现。
- 右侧/弹层:选中节点的属性编辑(`WizardNodeEditor.vue`):审批人(类型下拉 + role→角色下拉/user→UserPicker)、审批方式(单人/会签/或签 段选)、跳过条件(字段下拉[来自绑定表单]+ 比较 + 值)、办结抄送(UserPicker/角色多选)、只读字段(表单字段多选)。
- 底部:保存草稿 / 发布(调生成器 → draftApi/deploy)/ 转高级模式。
- 复用:`UserPicker`、org 角色列表、formSchema 字段。

---

## 7. P2 高级模式打磨（蓝图,后续 plan）

对 `BpmnModeler.vue`/`Designer.vue`:① 术语全中文化(类型 `bpmn:UserTask`→"审批节点"、`assignee`→"指定审批人"、`candidateUsers`→"候选审批人"、字段标签去英文);② 审批人改**选人/选角色组件**(UserPicker+角色下拉,自动生成 `${candidate.*}`,不再让用户填表达式);③ **网关/连线条件表单编辑**(选中网关/连线 → 字段+比较+值表单 → 生成 conditionExpression);④ 隐藏 XML 导入导出 + targetNamespace 等黑话;⑤ processKey 格式校验、分类下拉、空白模板/发布二次确认;⑥ 节点类型中文名展示。

---

## 8. 后端改动（尽量小）

- **候选人 `list(...)` 方法**（会签/或签 multiInstance 的 collection 需要 List）:`CandidateResolverBean` 加 `supervisorList/roleList/...` 返回 `List<String>`(P1 若 multiInstance 用 candidateUsers+无 collection 的简化会签则可免;最终实现时定)。
- **节点级抄送落地**:flow_cc 写入目前在 `start_instance`(发起时)。节点级"办结抄送"需在任务 complete 后按 `oa:cc` 标记写 flow_cc——在 Java complete 事件或 Rust outbox 消费处读 BPMN 的 `oa:cc` 扩展。**P1 范围裁定**:若改动可控则做节点级;否则 P1 先支持流程级抄送(发起时),节点级抄送移 P1.5。plan 阶段据 complete 链路实际复杂度定。
- **草稿表 `wizard_model` 列**:加迁移(SQLite 真源 + 跑 sqlite2mysql.py + touch oa-infra,见 [迁移内嵌需重编oa-infra])。
- org 角色下拉:复用现有 `/roles`(已存在,无需新增)。

---

## 9. 测试与验收

- **端到端(关键,不止 build)**:向导建一个"金额>5000 走总经理(或签) + 否则直批 + 抄送财务"的流程 → 发布 → 流程目录发起 → 验证条件分流走对节点 + 或签语义 + 抄送落 flow_cc。
- 生成器单测:给定 FlowWizardModel → 生成 XML 能被 bpmn-moddle 解析、关键元素(gateway/condition/multiInstance/assignee 表达式/formKey/DI)齐全。
- `pnpm build`(vue-tsc 严格) + `oa-dev.sh smoke` 不回归(基线 359/0)+ 浏览器截图(向导构建器 + 生成流程的只读预览 + 发起验证)。
- 双轨:新迁移过 sqlite2mysql.py;若动 Java/Rust 跑 cargo/mvn + fmt/clippy。

---

## 10. 风险与权衡

- **multiInstance(会签/或签)BPMN 生成**是最易错点:需正确的 collection/elementVariable/completionCondition;plan 阶段先用 leave 之外的最小样例验证 Flowable 接受。必要时 P1 先支持单人+或签(candidateUsers 抢办),会签(multiInstance)移 P1.5。
- **节点级抄送**落地依赖 complete 链路改动,范围在 plan 阶段据实裁定(见 §8)。
- **DI 布局**:线性场景简单;有跳过网关时坐标要避让,JS 版布局需测几个形状。
- 向导生成的 processKey 重复/版本:沿用现有 deploy 版本机制(同 key 重发 version+1)。
- 单向约束需向用户明示(转高级后向导入口禁用)。
