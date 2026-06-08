# 使用手册（/help）随发版同步 实施计划

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 把使用手册（`oa-web/src/pages/portal/Help.vue`）同步到本期实现：修正过时内容、补齐缺失章节、以双实战案例讲透审批流"搭建+使用"，并全套重截截图。

**Architecture:** 手册是单文件数据驱动页——`Help.vue` 里 `groups: Group[]`（`Group{id,title,intro?,docs}`，`Doc{id,title,menu?,desc?,steps?:string[],note?,shot?}`），模板遍历渲染。本计划只改 `groups` 数据 + 少量样式 + 截图，**不动任何业务逻辑、无单元测试**。验证靠 vue-tsc 类型检查 + 起服务视觉核对 + 截图。

**Tech Stack:** Vue 3 + TS（`Help.vue`）、`pnpm`（`oa-web`）、Playwright（截图）、`scripts/oa-dev.sh`（起服务）。

---

## 工作约定（每个 Task 通用）

- **改前先读来源**：手册内容必须照着真实代码/页面写。每个 Task 列了"核对来源"，先读再写，别凭记忆。
- **验证命令**：`cd oa-web && pnpm vue-tsc --noEmit`（快，仅类型检查；`groups` 结构不合法/语法错会红）。阶段性可 `pnpm build` 全量。
- **`steps` 支持 HTML**：可用 `<strong>`、`<code>`；菜单路径放 `menu` 字段。
- **提交**：每个 Task 完成跑一次类型检查通过后提交。**只 `git add` 明确路径**（`oa-web/src/pages/portal/Help.vue` 等），**绝不 `git add -A`**（仓库有大量 `.omc/` 噪音）。Conventional Commits 中文信息。
- **分支**：`docs/help-manual-sync`（已建，设计稿已在其上）。

---

## 关键事实速查（审批流准确性基石 —— 已读代码核实）

**向导入口与流程**（`pages/flow/Definitions.vue`、`DesignerEntry.vue`、`FlowWizard.vue`）
- 「流程定义」页点「新建流程」→ 直接进**向导** `/flow/designer`（不再弹贴 XML 对话框）。编辑草稿 `/flow/designer/:id`。
- 向导顶部：**名称\*** + **绑定表单\***（下拉，显示中文表单名）+ **分类**（人事/行政/财务/业务/通用/未分类）。
- 竖向节点链：发起人 → 各审批节点 → 结束；节点间 `+` 插入，点节点编辑/删除。
- 顶部按钮：返回定义 / **保存草稿**（首存为"另存为草稿"）/ **发布**（需先有草稿）/ **转高级模式**（需 `flow.definition.write`）。
- 发布弹确认 → 部署到 Flowable 生成新版本。流程标识（processKey）**自动生成并隐藏**，用户不填。

**节点属性抽屉**（`components/flow/wizard/WizardNodeEditor.vue`，标题"节点属性"）
- **节点名称**（必填，placeholder"如 总经理审批"）
- **审批人类型**（必填下拉）：直接主管 / 部门负责人 / 顶级负责人 / 角色 / 指定人
  - 选「角色」→ 出现「审批角色」下拉
  - 选「指定人」→ 出现「审批人」+「选择」按钮（弹选人）
- **审批方式**（单选按钮）：单人 / 会签 / 或签
- **跳过条件**（勾选「设置跳过条件（不满足时跳过该节点）」）→ 出现 [字段下拉][比较下拉][值输入]
  - ⚠ **语义=进入条件：条件满足才走该节点，不满足则跳过**。
  - 比较项：大于 / 不小于 / 小于 / 不大于 / 等于 / 不等于
  - 例：「≥3 天才走部门经理」= 字段「请假天数」+ 比较「不小于」+ 值「3」
- **办结抄送**：[选角色加入抄送]+[加角色]、[加人员]（多选）→ 已选以标签显示
- **只读字段**：多选该节点不可编辑的表单字段
- 底部：取消 / 确定

**发起**（`pages/flow/Apply.vue`，菜单「流程目录」）
- 顶部搜索 + 分类筛选（全部/人事/财务/行政/业务/通用）+「✓ N 个真流程已部署」。
- 流程卡：图标/名称/【已部署|未部署】标签/描述/本月 N 笔/「发起」按钮（**未部署则禁用**，提示"请管理员先到流程定义部署"）。
- 「发起」→ 弹「发起流程」：流转预览图 + 动态表单（或回退内置：请假=请假天数+原因，提示"≥ 3 天会走部门负责人审批"；其它=JSON）。
- 提交 → "已发起(实例 xxxx)" → 跳「我发起的」。

**审批动作**（`components/flow/ApprovalDrawer.vue`，右侧抽屉 58%）
- 抽屉含：概要 / 📝表单数据(只读) / 🗺️流程图(当前节点高亮) / 🕘流转历史(时间线) / 💬审批意见。
- 底部操作栏（act 模式 + 按权限显示）：**同意 / 拒绝 / 转办 / 加签 / 退回**（退回弹历史节点下拉）。
- ⚠ **撤回 / 终止不在审批抽屉**：撤回是对自己「我发起的」运行中实例的动作（核对 `pages/flow/Started.vue` + `composables/useTaskActions.ts` 确认入口与文案），手册需据实区分，勿把它们写进"待办抽屉动作"。

**预置流程清单（32 个，`Apply.vue` templates 权威）** —— 更新 `d-presets` 用：
- 人事：请假申请、加班申请、出差申请、考勤补登、调岗申请、入职申请、离职申请
- 财务：费用报销、借款申请、付款申请、发票开具、预算申请、费用核销
- 行政：用印申请、用车申请、用品申领、加班餐、场地申请、维修申请、证照借用、接待申请、外出登记
- 业务：合同审批、项目立项、对外发文、客户对接、任务分派、资料报备
- 通用：通用请示、工作汇报、跨部门协作（并行会签）、事项报备

**菜单路径权威**（`config/menu.ts`）：流程审批下 = 我的待办/我发起的/抄送给我/流程目录/流程定义/表单管理/我的请假/我的报销/我的加班/其他业务记录/我的已审批/数据报表/数据大屏/委托管理/流程服务。

---

## 阶段 1：审批流章节重写（核心，先做）

`g-flow` 组（`Help.vue` 约 320–401 行）：title 改「五、流程审批（核心，需求 §3.4）」不变，intro 不变。**两个实战案例 doc 插在组首**，再校准既有条目。

### Task 1.1：校准 g-flow 既有条目（去黑话 + 据实修正）

**Files:** Modify `oa-web/src/pages/portal/Help.vue`（`g-flow.docs` 内既有条目）

**核对来源（先读）:** `pages/flow/Apply.vue`（发起/预置清单）、`components/flow/ApprovalDrawer.vue`（动作）、`pages/flow/Started.vue` + `composables/useTaskActions.ts`（撤回/终止入口）、`pages/flow/Definitions.vue`（新建进向导）、`pages/flow/Delegates.vue`（委托）。

- [ ] **Step 1：改 `d-todo`（处理待办）动作集据实**

把 `desc` 改为：`支持同意、拒绝、转办、加签、退回（退回到历史节点）等审批动作；撤回 / 终止见「我发起的」。`
`steps` 第 2 条改为（按 ApprovalDrawer 实际 5 动作）：
```
'在「我的待办」点任务打开<strong>右侧审批抽屉</strong>，看概要 / 表单 / 流程图高亮 / 流转历史 / 审批意见。',
'底部操作：<strong>同意</strong>（流转下一节点）/<strong>拒绝</strong>/<strong>转办</strong>（交他人，弹选人）/<strong>加签</strong>（临时加审批人）/<strong>退回</strong>（选历史节点回退）。',
'审批人由设计时的规则动态解析：直接主管 / 部门负责人 / 顶级负责人 / 角色 / 指定人。',
```
`note` 保留超时提醒+委托的说明。

- [ ] **Step 2：改 `d-designer`（流程设计器）为"向导为主 + 高级模式"**

`title` 改 `流程设计器（向导 / 高级双模式）`；`menu` 改 `流程审批 → 流程定义 → 新建流程`；
`desc`：`普通用户用「向导」竖向逐级配置即可（无需懂 BPMN）；管理员可「转高级模式」用 bpmn-js 画布画并行 / 排他网关等复杂拓扑。`
`steps`：
```
'进入「流程定义」点<strong>新建流程</strong>，默认进入<strong>向导</strong>：填名称、绑定表单、选分类。',
'竖向点 <code>+</code> 逐级添加审批节点；每个节点设审批人（5 类）/ 审批方式（单人 / 会签 / 或签）/ 跳过条件 / 办结抄送 / 只读字段。',
'点<strong>保存草稿</strong>→<strong>发布</strong>部署到引擎（流程标识自动生成，无需填写）。',
'需要并行分支、多支路、外部服务节点等复杂拓扑时，点右上<strong>转高级模式</strong>（bpmn-js 画布，术语已全中文化；<strong>向导 → 高级单向不可逆</strong>，转前先存草稿）。',
```
`shot: 'designer'`（向导截图，阶段 4 重截）。

- [ ] **Step 3：更新 `d-apply`（发起流程）步骤**

`steps` 据 Apply.vue 校准：未部署流程「发起」禁用、提交后跳「我发起的」。`desc` 的"30 个预置流程"改"30+ 个预置流程"。

- [ ] **Step 4：更新 `d-presets`（预设清单）按 32 个据实**

用上方"预置流程清单"5 类 32 项重写 `steps` 五条（人事/行政/财务/业务/通用），通用类标注"跨部门协作（并行会签）"。

- [ ] **Step 5：类型检查 + 提交**

```bash
cd oa-web && pnpm vue-tsc --noEmit   # Expected: 无报错
cd .. && git add oa-web/src/pages/portal/Help.vue
git commit -m "docs(help): 校准流程审批既有条目（待办动作/设计器双模式/预设32流程据实）"
```

### Task 1.2：新增「实战一·请假审批流」doc

**Files:** Modify `oa-web/src/pages/portal/Help.vue`（在 `g-flow.docs` 数组**最前面**插入）

- [ ] **Step 1：插入完整 doc 对象**

```js
{
  id: 'd-build-leave',
  title: '★ 实战一（入门）：从零搭一条「请假审批流」',
  menu: '流程审批 → 流程定义 → 新建流程',
  desc: '场景：员工请假 → ① 直属主管审批（必经）→ ② 部门经理审批（仅 ≥3 天才需要，<3 天自动跳过）→ 办结抄送 HR。一个案例打通串行、条件分支、抄送、全流转动作。',
  steps: [
    '<strong>第 1 步｜进设计器</strong>：「流程定义」点<strong>新建流程</strong>，自动进入向导（无需懂 BPMN）。',
    '<strong>第 2 步｜填基本信息</strong>：名称填「请假申请」，绑定表单选「请假单」，分类选「人事」。',
    '<strong>第 3 步｜加第①级</strong>：点 <code>+</code>，节点名「直属主管审批」，审批人类型选<strong>直接主管</strong>，审批方式<strong>单人</strong>，点确定。',
    '<strong>第 4 步｜加第②级（条件分支）</strong>：再点 <code>+</code>，节点名「部门经理审批」，审批人选<strong>部门负责人</strong>；勾选「设置跳过条件」，填<strong>字段「请假天数」/ 比较「不小于」/ 值「3」</strong>——这样 ≥3 天才走部门经理，<3 天自动跳过。',
    '<strong>第 5 步｜（可选）会签 / 或签</strong>：若某级要多人共同审批，把审批方式改<strong>会签</strong>（全部通过才过）或<strong>或签</strong>（任一通过即过）。',
    '<strong>第 6 步｜办结抄送</strong>：在末级节点「办结抄送」处「加角色」选 <strong>HR</strong>，办结后自动抄送 HR 知会。',
    '<strong>第 7 步｜保存并发布</strong>：点<strong>保存草稿</strong>→<strong>发布</strong>，确认后部署到引擎生效。',
    '<strong>第 8 步｜员工发起</strong>：「流程目录 → 人事 → 请假申请」点「发起」，填请假天数 / 原因，提交（≥3 天会自动走到部门经理）。',
    '<strong>第 9 步｜主管审批</strong>：主管在「我的待办」打开<strong>审批抽屉</strong>，点<strong>同意</strong>流转下一级（或拒绝 / 转办 / 加签 / 退回）。',
    '<strong>第 10 步｜看进度与追溯</strong>：发起人在「我发起的」查看<strong>流程图高亮</strong>+<strong>审批时间线</strong>；HR 在「抄送给我」收到这条流程。',
  ],
  note: '提示：审批人是<strong>动态解析</strong>的——张三提交走张三的主管，李四提交走李四的主管，<strong>同一条流程对所有人通用</strong>，不必为每个部门各建一条。',
  shot: 'wizard-leave',
}
```

- [ ] **Step 2：类型检查 + 提交**

```bash
cd oa-web && pnpm vue-tsc --noEmit
cd .. && git add oa-web/src/pages/portal/Help.vue
git commit -m "docs(help): 新增审批流实战一·请假（向导从零搭建11步）"
```

### Task 1.3：新增「实战二·费用报销分级审批流」doc + 向导边界

**Files:** Modify `oa-web/src/pages/portal/Help.vue`（紧接实战一之后插入）

**核对来源（先读）:** 报销表单字段 —— `flowApi`/`formSchemaApi` 对应 `expense`/`expense_v1` 的 active schema（确认"金额"字段 key 与中文 label，验收用过 `amount`）；角色 —— `org` 角色列表确认"财务经理 / 总经理"是否存在及其 code（不存在则在案例里注明"示例角色，按贵司角色调整"）。

- [ ] **Step 1：插入完整 doc 对象**（条件均为"进入条件：满足才走"）

```js
{
  id: 'd-build-expense',
  title: '★ 实战二（进阶）：自定义「费用报销分级审批流」',
  menu: '流程审批 → 流程定义 → 新建流程',
  desc: '场景：不同人报销、按金额走不同层级领导。靠两招——审批人选「直接主管 / 部门负责人」按提交人自动解析（不同人走各自上级）；每级挂金额「进入条件」（不同金额走不同领导）。',
  steps: [
    '<strong>第 1–2 步｜建流程</strong>：「流程定义 → 新建流程」，名称「费用报销」，绑定表单选「报销单」，分类「财务」。',
    '<strong>第 3 步｜①直属主管（必经）</strong>：审批人<strong>直接主管</strong>，单人，不设条件——谁提交就走谁的主管。',
    '<strong>第 4 步｜②部门负责人</strong>：审批人<strong>部门负责人</strong>；跳过条件「<strong>金额 / 不小于 / 1000</strong>」——满 1000 才走，小额不惊动。',
    '<strong>第 5 步｜③财务经理</strong>：审批人<strong>角色＝财务经理</strong>；条件「<strong>金额 / 不小于 / 5000</strong>」。',
    '<strong>第 6 步｜④总经理</strong>：审批人<strong>顶级负责人</strong>；条件「<strong>金额 / 不小于 / 20000</strong>」。',
    '<strong>第 7 步｜办结抄送财务</strong>：末级「加角色」选「财务」，办结自动抄送存档。',
    '<strong>第 8 步｜保存并发布</strong>。之后同一条流程<strong>按金额自动分流</strong>：800 元→仅主管；3000→主管+部门负责人；8000→再到财务经理；5 万→直到总经理。',
    '<strong>第 9 步｜多人把关</strong>：若大额需财务与总经理共同审批，把该级方式设<strong>会签</strong>（都通过才过）或<strong>或签</strong>（任一即过）。',
  ],
  note: '<strong>何时转高级模式</strong>：向导是"一条主干 + 每级按条件跳过"，覆盖绝大多数分级审批。若要<strong>真正的并行分支</strong>（如法务、财务两路同时会签再汇聚）、多条完全不同的支路、调用外部系统节点，点右上「转高级模式」用画布画并行 / 排他网关（<strong>向导 → 高级单向不可逆</strong>，转前先存草稿）。',
  shot: 'wizard-expense',
}
```

- [ ] **Step 2：类型检查 + 提交**

```bash
cd oa-web && pnpm vue-tsc --noEmit
cd .. && git add oa-web/src/pages/portal/Help.vue
git commit -m "docs(help): 新增审批流实战二·报销分级（动态审批人+金额进入条件+向导边界）"
```

---

## 阶段 2：修正过时 / 错误内容

### Task 2.1：登录章节补验证码（`d-login`）

**Files:** Modify `oa-web/src/pages/portal/Help.vue`（`g-start.docs` 的 `d-login`）
**核对来源:** `pages/login/*.vue` 或登录页（确认验证码控件文案、是否默认开启、`sys.login.captcha` 开关键名）、设计稿 §4.2。

- [ ] **Step 1**：`d-login.steps` 增一条：`若开启了<strong>图形验证码</strong>，按提示输入验证码（连续多次密码错误会触发账号锁定 30 分钟，需求 §4.2 账号安全）。`；`desc` 末补"支持图形验证码"。`shot: 'login'`（重截含验证码）。
- [ ] **Step 2**：`pnpm vue-tsc --noEmit` → `git commit -m "docs(help): 登录章节补图形验证码"`

### Task 2.2：基础参数配置入口改【系统设置】（`d-config`）

**Files:** Modify `Help.vue`（`g-sys.docs` 的 `d-config`）
**核对来源:** `config/menu.ts`（`/system/settings` = 系统设置、`/system/configs` = 系统参数）、`config/settingsSchema.ts`、`pages/system/Settings.vue`（确认分组：品牌/办公时间/时区/上传等）。

- [ ] **Step 1**：`menu` 改 `系统管理 → 系统设置`；`desc`/`steps` 改为 schema 驱动友好页（Logo / 系统名 / 登录背景 / 版权 / 办公时间时段 / 时区，图片上传，保存即时生效）；末补一条："更底层的原始参数在「系统管理 → 系统参数」（高级）。" `shot: 'settings'`（新图）。
- [ ] **Step 2**：`pnpm vue-tsc --noEmit` → `git commit -m "docs(help): 基础参数配置入口改为系统设置友好页"`

### Task 2.3：个性化设置删字体 + 补深色（`d-pref`）

**Files:** Modify `Help.vue`（`g-sys.docs` 的 `d-pref`）
**核对来源:** `pages/system/Preferences.vue`（确认现存开关项）、`stores/app.ts`、记忆 [[pref-fontsize-switch-removed]]/[[dark-mode-real-fix]]。

- [ ] **Step 1**：删除"字体大小（小 / 标准 / 大）"相关文字；`steps` 保留并强调主题（浅色 / 深色 / 跟随系统，**深色模式本期已真正可用、全站随之切换**）、侧边栏默认折叠、列表每页条数、是否接收通知。`shot: 'preferences'`。
- [ ] **Step 2**：`pnpm vue-tsc --noEmit` → `git commit -m "docs(help): 个性化设置去掉已下线的字体大小、补深色模式"`

### Task 2.4：工作台补栅格+多门户、公告补互动（`d-portal`、`d-announce`）

**Files:** Modify `Help.vue`（`g-start.d-portal`、`g-portal.d-announce`）
**核对来源:** `pages/portal/Workbench.vue`（栅格拖拽/素材库/卡片增删）、多门户切换控件（`Workbench.vue` 或门户切换组件）、`pages/portal/Announcements.vue` + `api/*`（评论/点赞/阅读）、记忆 [[workbench-grid-dashboard]]。

- [ ] **Step 1（d-portal）**：`steps` 增"右上角可<strong>切换门户视角</strong>（集团 / 子公司 / 部门 / 个人）"、"进入<strong>编辑布局</strong>可拖拽卡片、从<strong>素材库</strong>增删组件并保存为个人布局"。
- [ ] **Step 2（d-announce）**：`desc`/`steps` 增"支持<strong>评论 / 点赞 / 阅读统计</strong>"，说明在公告详情页互动。`shot: 'announcements'`。
- [ ] **Step 3**：`pnpm vue-tsc --noEmit` → `git commit -m "docs(help): 工作台补栅格自定义+多门户、公告补互动"`

---

## 阶段 3：新增缺失章节

### Task 3.1：组织架构图（`g-org` 新增 `d-orgchart`）

**核对来源:** `config/menu.ts`（`/org/orgchart`）、`pages/org/*`（组织架构图页，echarts）、记忆"组织架构图echarts+人员调动留痕"。

- [ ] **Step 1**：在 `g-org.docs` 末加 doc：`id:'d-orgchart', title:'组织架构图', menu:'组织管理 → 组织架构图'`，desc/steps 写可视化组织树浏览、人员归属一目了然、人员调动留痕。`shot:'orgchart'`。
- [ ] **Step 2**：`pnpm vue-tsc --noEmit` → commit `docs(help): 新增组织架构图章节`

### Task 3.2：知识库（`g-portal` 新增 `d-knowledge`）

**核对来源:** `api/kb.ts`、`config/menu.ts`（`/doc/knowledge`）、`pages/doc/*`（知识库页）。

- [ ] **Step 1**：在 `g-portal.docs` 加 doc：`id:'d-knowledge', title:'知识库', menu:'公文管理 → 知识库'`，desc/steps 写制度/模板/培训/文档分类检索、在线预览、下载（据 kb.ts 实际能力写）。`shot:'knowledge'`。
- [ ] **Step 2**：`pnpm vue-tsc --noEmit` → commit `docs(help): 新增知识库章节`

### Task 3.3：发文审批化（更新 `d-doc-out`）

**核对来源:** `pages/doc/*`（发文页与 Flowable 联动）、记忆 [[flow-definition-dejargon-done]] 同源的发文审批化提交 `64c2909`。

- [ ] **Step 1**：`d-doc-out` 补一条 step：发文可走审批流转（拟稿→核稿→签发联动流程引擎），台账状态随审批推进。`shot:'doc'`。
- [ ] **Step 2**：`pnpm vue-tsc --noEmit` → commit `docs(help): 发文管理补审批化说明`

### Task 3.4：派车流程（更新 `d-vehicle`）

**核对来源:** `pages/office/*`（车辆/派车）、提交 `de4b741` P3-D 派车。

- [ ] **Step 1**：`d-vehicle` 补：用车申请审批通过后，由派车员<strong>派车指派</strong>（指定车辆/司机），再登记行车记录。`shot:'office-vehicle'`。
- [ ] **Step 2**：`pnpm vue-tsc --noEmit` → commit `docs(help): 车辆管理补派车指派`

### Task 3.5：资产报废预警（更新 `d-asset-alert`）

**核对来源:** `pages/asset/*`（资产台账预警横幅）、提交 `5c7682b` 资产报废预警。

- [ ] **Step 1**：`d-asset-alert` 的 desc/steps 补"<strong>报废预警</strong>"（达报废年限/状态的资产预警），与闲置/保修/维修并列。`shot:'asset'`。
- [ ] **Step 2**：`pnpm vue-tsc --noEmit` → commit `docs(help): 资产预警补报废预警`

---

## 阶段 4：全套重截截图

**核对来源:** 先找上次截图脚本 —— `grep -rl "help" scripts/ oa-web/` 找 Playwright 脚本（记忆 [[help-manual-and-screenshots]] 截过 32 张）；确认输出目录（手册 `img src="/help/{shot}.png"` → 通常 `oa-web/public/help/`）。

### Task 4.1：起服务 + 整理截图脚本

- [ ] **Step 1**：起服务（**须 `dangerouslyDisableSandbox`**，见记忆 [[bash-background-services-need-no-sandbox]]）：`./scripts/oa-dev.sh start`，等健康检查通过。
- [ ] **Step 2**：定位/复用上次截图脚本；补齐新 `shot` 清单：
  - 审批流：`wizard-leave`、`wizard-expense`、`designer`（向导）、`todo`（审批抽屉）、`apply`、`started`、`cc`
  - 新增：`settings`、`orgchart`、`knowledge`、`preferences`(深色)、`workbench-grid`、`announcements`(互动)、`office-vehicle`(派车)、`asset`(报废)
  - 重截全部现有：`login`(含验证码)、`portal`、`users`、`logs`、`notifications`、`depts`、`positions`、`roles`、`perm-audit`、`bigscreen`、`forms`、`delegates`、`doc`、`doc-archive`、`office`、`office-seal`、`office-task`、`hr`、`dashboard`、`integ`
- [ ] **Step 3**：commit 脚本改动 `docs(help): 截图脚本扩展新章节`

### Task 4.2：跑截图 + 核对 + 补漏

- [ ] **Step 1**：跑脚本生成 `public/help/*.png`；逐张核对清晰、无误登录态、深色项确为深色。
- [ ] **Step 2**：手册逐条对照截图是否存在；缺的补截（`onShotError` 会自动隐藏裂图，但目标是齐全）。
- [ ] **Step 3**：`./scripts/oa-dev.sh stop`；commit 截图 `docs(help): 全套重截手册截图（含审批流向导分步）`

---

## 阶段 5：收尾与验收

### Task 5.1：副标题 / 版本口径 + 全册对照需求自查

**Files:** Modify `Help.vue`（顶部 `page-subtitle`）

- [ ] **Step 1**：副标题版本号按当前口径更新（如 `v0.6` → 现行）。
- [ ] **Step 2**：对照设计稿 §4 覆盖表逐项核对：§3.1–§3.10 + §4.2 每个功能点都能在手册找到对应 doc，列出遗漏并补。
- [ ] **Step 3**：commit `docs(help): 副标题口径更新 + 需求逐点覆盖自查补漏`

### Task 5.2：全量构建 + smoke 核对 + 汇总

- [ ] **Step 1**：`cd oa-web && pnpm build`（vue-tsc 严格 + vite build）→ Expected: 成功。
- [ ] **Step 2**：核对 smoke 是否断言了 Help 页内容/计数：`grep -n "help\|手册\|使用手册" scripts/oa-dev.sh`；若改动触及断言字符串，同步 README 计数（见 CLAUDE.md 自引用断言脆点）。必要时 `./scripts/oa-dev.sh smoke`。
- [ ] **Step 3**：`git log --oneline` 汇总本分支提交；向用户汇报完成情况、建议合并/PR（参考 superpowers:finishing-a-development-branch）。

---

## Self-Review 结论（写计划时已自查）

- **Spec 覆盖**：设计稿 §5 修正→阶段2；§6 审批流双案例→阶段1（Task1.2/1.3 给完整内容）；§7 新增章节→阶段3；§8 截图→阶段4；§9 口径→各 Task"核对来源 + 如实标注"；§10 验收→阶段5。无遗漏。
- **占位符**：审批流双案例给完整 doc 对象；其余 Task 给完整骨架 + 明确"核对来源"文件，无 TODO 式占位。
- **一致性**：跳过条件统一为"进入条件 / 不小于"口径（已与代码、设计稿对齐）；`shot` id 在阶段1引用、阶段4截取，命名一致（`wizard-leave`/`wizard-expense`/`settings`/`orgchart`/`knowledge`）。
