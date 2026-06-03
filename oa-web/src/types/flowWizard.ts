// /home/karl/Working/TianXing/OA/oa-web/src/types/flowWizard.ts
// spec#2 P1 向导式建流程：共享契约类型（UI 与 BPMN 生成器共用，唯一权威定义）

/** 跳过条件：绑定表单字段 + 比较 + 值。空 = 该节点必经。 */
export interface WizardCondition {
  field: string
  op: 'gt' | 'ge' | 'lt' | 'le' | 'eq' | 'ne'
  value: string | number
}

/** 办结抄送：role=角色 code，user=用户 id（字符串）。 */
export interface WizardCc {
  type: 'role' | 'user'
  value: string
}

/** 单个审批节点。 */
export interface WizardNode {
  id: string                                                          // 前端生成的稳定 key（非 BPMN id）
  name: string                                                        // 如 "总经理审批"
  approverType: 'supervisor' | 'deptLeader' | 'topLeader' | 'role' | 'user'
  approverValue?: string                                             // role→角色 code；user→用户 id；其余留空
  mode: 'single' | 'and' | 'or'                                      // 单人 / 会签(全部通过) / 或签(一人即过)
  condition?: WizardCondition                                        // 跳过条件（空=必经）
  cc?: WizardCc[]                                                    // 办结抄送
  readonlyFields?: string[]                                          // 该节点只读的表单字段 key
}

/** 向导整体模型；也是草稿附存的 JSON（wizard_model 列）。 */
export interface FlowWizardModel {
  processKey: string
  name: string
  category: string
  formKey: string
  nodes: WizardNode[]
}
