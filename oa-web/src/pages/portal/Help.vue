<template>
  <div class="help-page">
    <header class="page-header">
      <h2 class="page-title">
        使用手册
      </h2>
      <p class="page-subtitle">
        {{ app.appName }} 全功能操作指南 · v0.6 · 按需求十大模块逐条覆盖（菜单位置 + 操作步骤 + 截图）
      </p>
    </header>

    <div class="grid">
      <!-- 左侧目录：按模块分组 -->
      <nav class="oa-card toc">
        <div
          v-for="g in groups"
          :key="g.id"
          class="toc-group"
        >
          <div
            class="toc-group-title"
            @click="scrollTo(g.id)"
          >
            {{ g.title }}
          </div>
          <ul>
            <li
              v-for="d in g.docs"
              :key="d.id"
              @click="scrollTo(d.id)"
            >
              {{ d.title }}
            </li>
          </ul>
        </div>
      </nav>

      <!-- 右侧正文 -->
      <section class="doc-pane">
        <el-alert
          type="info"
          :closable="false"
          show-icon
          class="intro"
        >
          <template #title>
            本手册对照《OA 系统需求明细》十大模块逐条说明「在哪个菜单、如何操作」。截图取自真实运行界面；
            部分功能按角色权限显示，未看到对应菜单时请联系管理员授权。默认管理员 admin / Admin@123456。
          </template>
        </el-alert>

        <div
          v-for="g in groups"
          :id="g.id"
          :key="g.id"
          class="grp"
        >
          <h3 class="grp-title">
            {{ g.title }}
          </h3>
          <p
            v-if="g.intro"
            class="grp-intro"
          >
            {{ g.intro }}
          </p>

          <article
            v-for="d in g.docs"
            :id="d.id"
            :key="d.id"
            class="oa-card doc"
          >
            <div class="doc-head">
              <h4>{{ d.title }}</h4>
              <span
                v-if="d.menu"
                class="menu-chip"
              >📍 {{ d.menu }}</span>
            </div>
            <p
              v-if="d.desc"
              class="doc-desc"
            >
              {{ d.desc }}
            </p>
            <ol
              v-if="d.steps && d.steps.length"
              class="steps"
            >
              <li
                v-for="(s, i) in d.steps"
                :key="i"
                v-html="s"
              />
            </ol>
            <el-alert
              v-if="d.note"
              type="warning"
              :closable="false"
              class="doc-note"
            >
              <template #title>
                <span v-html="d.note" />
              </template>
            </el-alert>
            <figure
              v-if="d.shot"
              class="shot"
            >
              <img
                :src="`/help/${d.shot}.png`"
                :alt="d.title"
                loading="lazy"
                @error="onShotError"
              >
              <figcaption>图：{{ d.title }}</figcaption>
            </figure>
          </article>
        </div>
      </section>
    </div>
  </div>
</template>

<script setup lang="ts">
import { useAppStore } from '@/stores/app'

const app = useAppStore()

interface Doc {
  id: string
  title: string
  menu?: string
  desc?: string
  steps?: string[]
  note?: string
  shot?: string
}
interface Group {
  id: string
  title: string
  intro?: string
  docs: Doc[]
}

function scrollTo(id: string) {
  document.getElementById(id)?.scrollIntoView({ behavior: 'smooth', block: 'start' })
}
// 截图缺失时隐藏占位，避免裂图
function onShotError(e: Event) {
  const fig = (e.target as HTMLElement).closest('figure')
  if (fig) fig.style.display = 'none'
}

const groups: Group[] = [
  {
    id: 'g-start',
    title: '一、快速上手',
    docs: [
      {
        id: 'd-login', title: '登录系统', menu: '浏览器打开系统地址',
        desc: '账号安全：密码加密存储，连续 5 次密码错误账号锁定 30 分钟（需求 §4.2 账号安全）。',
        steps: [
          '在浏览器（Chrome / Edge / 火狐 / 360）打开系统地址，进入登录页。',
          '输入<strong>用户名</strong>与<strong>密码</strong>，默认管理员 <code>admin / Admin@123456</code>。',
          '点击「登录」进入系统；也可点击「企业微信 / 钉钉登录」走单点登录（见集成对接）。',
        ],
        shot: 'login',
      },
      {
        id: 'd-portal', title: '首页工作台', menu: '工作台',
        desc: '登录后默认进入工作台，集中展示待办、已办、我发起、通知公告、待开会议、逾期任务、常用流程、快捷应用与流程趋势。',
        steps: [
          '查看顶部 KPI 卡片：待办 / 我发起 / 已审批 / 通知数。',
          '「常用流程 / 快捷应用」区可点击直达；右上角支持自定义快捷入口。',
          '下方折线图为流程发起 / 完成趋势，点击卡片可跳转对应列表。',
        ],
        shot: 'portal',
      },
      {
        id: 'd-logout', title: '退出登录', menu: '右上角头像 → 退出登录',
        steps: ['点击右上角头像，选择「退出登录」，确认后安全退出，登录凭证立即失效。'],
      },
    ],
  },
  {
    id: 'g-sys',
    title: '二、系统基础（需求 §3.1）',
    intro: '保障系统稳定运行与基础参数统一配置。',
    docs: [
      {
        id: 'd-config', title: '基础参数配置', menu: '系统管理 → 系统参数',
        desc: '支持企业 Logo、系统名称、登录页背景、版权信息、办公时间、节假日、时区、语言包等自定义，支持批量修改与一键初始化。',
        steps: [
          '进入「系统管理 → 系统参数」，在「品牌设置」页签维护 Logo / 系统名称 / 登录页背景 / 版权（保存后登录页与页脚即时生效）。',
          '「办公时间 / 时区」页签设置标准上下班时间与时区；「节假日」页签新增 / 删除节假日。',
          '需要批量调整多项参数时，勾选后点「批量保存」；点「一键初始化」可将品牌参数复位为默认值。',
          '语言包：在偏好设置切换中文 / 英文（i18n 框架已接入，可用语言由 <code>sys.i18n.locales</code> 配置）。',
        ],
        shot: 'configs',
      },
      {
        id: 'd-account', title: '账号管理', menu: '组织管理 → 用户管理',
        desc: '员工账号新增、启用 / 禁用、注销、密码重置；账号有效期与密码复杂度由系统参数控制。',
        steps: [
          '进入「组织管理 → 用户管理」，点「新增用户」填写账号 / 姓名 / 部门 / 角色后保存。',
          '在用户行操作列可「启用 / 禁用」「重置密码」「删除」；禁用后该账号无法登录。',
          '所有账号操作自动写入操作日志（见下）。',
        ],
        shot: 'users',
      },
      {
        id: 'd-log', title: '日志管理', menu: '系统管理 → 日志中心',
        desc: '全程记录登录、操作、审批、文件、权限变更、配置修改等日志，可按时间 / 人员 / 操作类型检索，日志永久留存不可篡改。',
        steps: [
          '进入「系统管理 → 日志中心」，按操作人 / 模块 / 关键词 / 时间段筛选。',
          '登录审计单列（sys_log_login），记录登录成功 / 失败与锁定。',
        ],
        shot: 'logs',
      },
      {
        id: 'd-notify', title: '消息中心', menu: '通知中心 / 右上角铃铛',
        desc: '整合审批通知、待办、公告、会议、任务消息，支持站内信、角标提醒、已读 / 未读 / 批量已读、消息置顶、按类型筛选；可扩展短信 / 邮件 / 企业微信 / 钉钉渠道。',
        steps: [
          '右上角<strong>铃铛</strong>显示未读角标，点击查看最近通知；点单条跳转详情并标记已读。',
          '进入「通知中心」可按「全部 / 未读」+「类型（流程 / 公告 / 系统 / 待办）」筛选。',
          '对重要通知点「置顶」，置顶项带 📌 始终排在前；点「全部已读」一键清未读。',
          '多渠道下发：管理员在集成对接配置邮件 / 短信 / 企微 / 钉钉后，系统消息可同步外发。',
        ],
        shot: 'notifications',
      },
      {
        id: 'd-pref', title: '个性化设置', menu: '右上角头像 → 偏好设置',
        desc: '自定义工作台快捷入口、消息提醒方式、主题皮肤、字体大小等。',
        steps: [
          '头像菜单 →「偏好设置」，切换<strong>主题</strong>（浅色 / 深色 / 跟随系统）。',
          '调整<strong>字体大小</strong>（小 / 标准 / 大），保存后全局即时生效并跨设备保留。',
          '设置默认侧边栏折叠、列表每页条数、是否接收通知。',
        ],
        shot: 'preferences',
      },
    ],
  },
  {
    id: 'g-org',
    title: '三、组织权限（需求 §3.2）',
    intro: '适配多层级、多分支机构架构，精细化权限管控。',
    docs: [
      {
        id: 'd-company', title: '组织架构管理', menu: '组织管理 → 公司管理 / 部门管理',
        desc: '集团 / 子公司 / 部门 / 小组多级架构搭建，支持新增、修改、删除、排序、停用、可视化展示与人员归属调整。',
        steps: [
          '「公司管理」维护集团 / 子公司层级；「部门管理」以树形展示部门，支持<strong>拖拽调整层级</strong>。',
          '在部门树上新增 / 改名 / 删除 / 设负责人；人员归属在「用户管理」调整。',
        ],
        shot: 'depts',
      },
      {
        id: 'd-position', title: '岗位管理', menu: '组织管理 → 岗位管理',
        desc: '自定义岗位类别 / 名称 / 职责，支持一岗多人、一人多岗、岗位层级划分，绑定岗位权限，人员异动时权限自动刷新。',
        steps: [
          '进入「组织管理 → 岗位管理」，点「新增岗位」填写编码 / 名称 / 类别 / 职责 / 层级（可选上级岗位）。',
          '点岗位行「人员」：为岗位指派多名成员（<strong>一岗多人</strong>），同一员工也可加入多个岗位（<strong>一人多岗</strong>）。',
          '点「权限」：勾选该岗位绑定的权限点。员工入岗即获得岗位权限、离岗即回收（<strong>异动自动刷新</strong>，无需手动操作）。',
        ],
        shot: 'positions',
      },
      {
        id: 'd-role', title: '角色权限管理', menu: '组织管理 → 角色管理',
        desc: '预设超级管理员 / 管理层 / 部门负责人 / 普通员工 / 行政 / 财务等角色；支持自定义角色、菜单 / 操作 / 字段 / 流程权限分配与批量授权。',
        steps: [
          '「角色管理」新增角色，设置数据范围；点「权限」勾选菜单 / 接口权限点（在「系统管理 → 权限点」查看全部权限码）。',
          '在「用户管理」为用户分配角色；用户有效权限 = 角色权限 ∪ 岗位权限。',
        ],
        shot: 'roles',
      },
      {
        id: 'd-scope', title: '数据权限管控', menu: '角色管理 → 数据范围',
        desc: '按人员 / 部门 / 层级设置数据查看范围：本人仅看本人、部门负责人看本部门、分管领导看管辖范围（含下级）、高管看全量。',
        steps: [
          '在「角色管理」为角色设置<strong>数据范围</strong>：本人 / 本部门 / 本部门及下级 / 本公司 / 全部 / 自定义。',
          '该范围自动作用于用户列表、资产台账等数据列表——例如「本人」范围的员工查资产仅见名下数据。',
        ],
        shot: 'roles',
      },
      {
        id: 'd-audit', title: '权限审计', menu: '系统管理 → 权限审计',
        desc: '权限变更记录查询、异常权限预警；普通账号被授予超级管理员等高危操作自动标红预警。',
        steps: [
          '进入「系统管理 → 权限审计」，查看角色授权 / 角色属性变更 / 用户角色分配的全部变更记录。',
          '勾选「仅看异常」筛出预警项；顶部红色角标提示当前异常预警数量。',
        ],
        shot: 'perm-audit',
      },
    ],
  },
  {
    id: 'g-portal',
    title: '四、门户工作台（需求 §3.3）',
    docs: [
      {
        id: 'd-announce', title: '公告资讯', menu: '公告中心',
        desc: '企业公告 / 部门通知 / 新闻资讯 / 制度文件发布，支持置顶、权限可见范围、阅读统计。',
        steps: [
          '进入「公告中心」浏览公告列表，点标题查看详情。',
          '管理员可发布公告并设置可见范围与置顶。',
        ],
        shot: 'announcements',
      },
      {
        id: 'd-bigscreen-entry', title: '数据大屏', menu: '流程审批 → 数据大屏',
        desc: '1920×1080 暗色可视化大屏，SSE 5 秒实时刷新核心办公运营指标。',
        steps: ['进入「流程审批 → 数据大屏」全屏展示集团办公运营 KPI，适合大屏轮播。'],
        shot: 'bigscreen',
      },
    ],
  },
  {
    id: 'g-flow',
    title: '五、流程审批（核心，需求 §3.4）',
    intro: '高灵活度可视化流程引擎，覆盖全类型办公审批。',
    docs: [
      {
        id: 'd-apply', title: '发起流程', menu: '流程审批 → 流程目录',
        desc: '按行政 / 财务 / 业务 / 通用 / 人事分类，覆盖请假、报销、借款、付款、用印、用车、立项、请示等 30 个预置流程。',
        steps: [
          '进入「流程审批 → 流程目录」，按分类选择流程（如「财务 → 借款申请」）。',
          '填写动态表单后点「提交」发起；系统自动生成 businessKey 并进入审批。',
          '可在「我发起的」跟踪进度，在「我的请假 / 报销 / 加班 / 其他业务记录」查看分类台账。',
        ],
        shot: 'apply',
      },
      {
        id: 'd-todo', title: '处理待办（审批动作全集）', menu: '流程审批 → 我的待办',
        desc: '支持同意、驳回（退回任意节点 / 发起人）、撤回、转办、委托、加签、终止等全部流转动作。',
        steps: [
          '在「我的待办」打开任务，查看表单与流转图。',
          '执行操作：<strong>同意</strong>（流转下一节点）/<strong>拒绝</strong>/<strong>转办</strong>（交他人）/<strong>加签</strong>（临时增审批人）/<strong>退回</strong>（选历史节点）/<strong>撤回</strong>/<strong>终止</strong>。',
          '审批人规则支持指定人 / 角色 / 岗位 / 部门负责人 / 直属上级 / 汇报对象等动态解析。',
        ],
        note: '审批节点支持<strong>超时提醒</strong>（如请假主管 24h 未审自动提醒）与离岗自动转代理人（委托）。',
        shot: 'todo',
      },
      {
        id: 'd-cc', title: '抄送给我', menu: '流程审批 → 抄送给我',
        desc: '流程抄送节点会把相关单据抄送给你，仅供知会，无需审批。',
        steps: ['进入「抄送给我」查看被抄送的流程，点击可查看详情。'],
        shot: 'cc',
      },
      {
        id: 'd-detail', title: '流程详情与全程追溯', menu: '任意流程列表 → 查看',
        desc: '每笔流程记录发起时间、审批人、审批意见、流转节点、操作日志、附件，支持溯源。',
        steps: [
          '在任意流程列表点「查看」进入详情。',
          '查看<strong>流转图高亮</strong>（当前节点）、<strong>审批历史时间线</strong>、表单数据与附件。',
        ],
        shot: 'started',
      },
      {
        id: 'd-designer', title: '可视化流程设计器', menu: '流程审批 → 流程定义 → 设计器',
        desc: '拖拽式搭建流程，支持串行、并行、分支 / 条件跳转、会签、或签、抄送、驳回、撤回、加签、转办、委托、终止、子流程、调用外部服务节点等全部流转模式。',
        steps: [
          '进入「流程定义」，点「设计器」打开 bpmn-js 画布。',
          '从左侧拖拽节点（任务 / 网关 / 事件）连线编排；双击节点配置审批人（候选人下拉）、表单、字段权限。',
          '支持<strong>并行网关</strong>（如跨部门协作双部门并行会签）、条件分支、或签（多人任一办理）等。',
          '点「保存草稿」暂存，点「发布」部署到流程引擎生效。',
        ],
        shot: 'designer',
      },
      {
        id: 'd-form', title: '表单设计器', menu: '流程审批 → 表单管理',
        desc: '可视化拖拽生成表单，支持多字段类型、多版本管理，与流程节点的字段权限（只读 / 可编辑）联动。',
        steps: [
          '进入「表单管理」，新建或编辑表单，进入「表单设计器」拖拽字段。',
          '保存后在流程节点通过 formKey 引用；支持多版本并存。',
        ],
        shot: 'forms',
      },
      {
        id: 'd-delegate', title: '委托管理', menu: '流程审批 → 委托管理',
        desc: '审批人离岗 / 不在岗时，可将指定流程的待办自动转交代理人，按流程类型 + 时间窗生效。',
        steps: [
          '进入「委托管理」点「新增委托」，选择代理人、流程类型与起止时间。',
          '生效期内，你的对应待办将自动解析到代理人处理。',
        ],
        shot: 'delegates',
      },
      {
        id: 'd-presets', title: '预设核心审批流程清单', menu: '流程审批 → 流程目录',
        desc: '系统预置 30 个流程，覆盖需求列举的全部类别（按目录分类发起即可）：',
        steps: [
          '<strong>人事类</strong>：入职、离职、调岗、转正、请假、加班、出差、考勤补登、薪酬调整、奖惩申请。',
          '<strong>行政类</strong>：印章使用（联动诺慧签电子签章）、用车、办公用品申领、场地申请、维修申请、加班餐、证照借用、接待申请、外出登记。',
          '<strong>财务类</strong>：费用报销、借款、付款、发票开具、预算、费用核销。',
          '<strong>业务类</strong>：合同审批、项目立项与变更、任务分派、客户对接、资料报备、对外发文。',
          '<strong>通用类</strong>：通用请示、工作汇报、事项报备、跨部门协作（并行会签）。',
        ],
        shot: 'apply',
      },
    ],
  },
  {
    id: 'g-doc',
    title: '六、公文管理（需求 §3.5）',
    docs: [
      {
        id: 'd-doc-out', title: '发文管理', menu: '公文管理 → 发文管理（页签）',
        desc: '公文拟稿、核稿、签发、发文全流程；文号自动生成、模板自定义。',
        steps: [
          '进入「公文管理 → 发文/收文」，在「发文」页签点「拟稿」，填写标题 / 类型 / 正文（<strong>文号自动生成</strong>，如 天行发〔2026〕001号）。',
          '点「签发」改为已发状态。',
        ],
        shot: 'doc',
      },
      {
        id: 'd-doc-in', title: '收文管理', menu: '公文管理 → 收文/督办（页签）',
        desc: '外部来文登记、拟办、批阅、办结，全程流转记录可追溯。',
        steps: [
          '在「收文」页签点「登记」录入来文（来源 / 类型 / 承办部门 / 督办截止）。',
          '对来文「拟办」（指派承办人 + 拟办意见）→「批阅」（批阅意见）；状态自动流转。',
          '点「流转记录」查看登记→拟办→批阅→办结的全程追溯。',
        ],
        shot: 'doc',
      },
      {
        id: 'd-doc-archive', title: '公文归档', menu: '公文管理 → 归档台账',
        desc: '办结公文自动归档，按年份 / 公文类型 / 部门分类存储，支持检索与台账导出。',
        steps: [
          '收文「办结」后<strong>自动归档</strong>（状态 archived）。',
          '在「归档台账」按年份 / 类型 / 部门检索；点「导出 CSV」下载台账（UTF-8，Excel 可直接打开）。',
        ],
        shot: 'doc-archive',
      },
      {
        id: 'd-doc-urge', title: '公文督办', menu: '公文管理 → 收文/督办（页签顶部预警）',
        desc: '未办结公文自动提醒，督办进度跟踪与逾期统计。',
        steps: [
          '「收文/督办」页签顶部黄色横幅提示待办结收文数量；逾期项可通过督办逾期统计接口汇总。',
          '系统对临近 / 超期来文自动推送站内提醒。',
        ],
        shot: 'doc',
      },
    ],
  },
  {
    id: 'g-office',
    title: '七、行政办公（需求 §3.6）',
    intro: '入口：行政办公（/office），各功能以页签切换。',
    docs: [
      {
        id: 'd-meeting', title: '会议管理', menu: '行政办公 → 会议室 / 会议',
        desc: '会议室预约、会议发起、参会邀请、签到、纪要，含会议室占用冲突检测与重复预约拦截。',
        steps: [
          '在「会议室」查看资源，「会议」页签点「预约」选择会议室 / 时间 / 参会人。',
          '若时间与已有预约<strong>冲突，系统自动拦截</strong>并提示。',
        ],
        shot: 'office',
      },
      {
        id: 'd-seal', title: '印章管理', menu: '行政办公 → 印章管理',
        desc: '印章台账登记、用印申请 / 审批、借用 / 归还登记、用印记录溯源（用印文件 + 人员 + 时间）。',
        steps: [
          '「印章管理」页签登记印章台账（名称 / 类型 / 保管人）。',
          '点「借用」登记借用人 / 用途（印章状态转借出，并发占用自动拦截）；用毕点「归还」。',
          '点「记录」查看该印章全部借用 / 归还溯源；用印申请走「流程目录 → 用印申请」并联动诺慧签电子签章。',
        ],
        shot: 'office-seal',
      },
      {
        id: 'd-vehicle', title: '车辆管理', menu: '行政办公 → 车辆管理',
        desc: '车辆档案、用车 / 派车、行车记录、油耗登记、保养 / 年检到期预警。',
        steps: [
          '「车辆管理」页签录入车辆档案（车牌 / 品牌 / 下次保养 / 下次年检）。',
          '登记「行车记录」（用车人 / 目的地 / 起止里程 / 油耗）；用车申请走「流程目录 → 用车申请」。',
          '点「预警」查看保养 / 年检临近到期的车辆。',
        ],
        shot: 'office-vehicle',
      },
      {
        id: 'd-supply', title: '办公用品管理', menu: '行政办公 → 办公用品',
        desc: '物资入库、申领、出库、库存盘点、低库存预警、部门领用统计。',
        steps: [
          '「办公用品」页签维护物资与库存；点「申领」扣减库存。',
          '低于阈值的物资进入<strong>低库存预警</strong>列表。',
        ],
        shot: 'office',
      },
      {
        id: 'd-attendance', title: '考勤管理', menu: '人事协同 → 员工档案 → 考勤管理（页签）',
        desc: '上下班打卡（Web / 移动端）、月度考勤报表、考勤异常申诉与审批。',
        steps: [
          '在「人事协同 → 员工档案」页下方切到「考勤管理」页签。',
          '点「我要打卡」完成上班 / 下班打卡（当日上下班合并为一条记录）。',
          '选月份查看「月度报表」按状态汇总出勤天数；对异常发起申诉，管理员审批。',
        ],
        shot: 'hr',
      },
      {
        id: 'd-task', title: '日程任务', menu: '行政办公 → 个人日程 / 任务看板',
        desc: '个人日程规划、团队任务分派、进度更新、验收、逾期提醒、跨部门协作，可关联审批单与文档。',
        steps: [
          '「日程」页签登记个人日程；「任务」页签分派任务（指派人 / 截止 / 优先级）。',
          '承办人更新<strong>进度</strong>（0–100%，自动推进状态），完成后发起人「验收」转完成。',
          '「逾期任务」汇总超期未完成项并提醒。',
        ],
        shot: 'office-task',
      },
    ],
  },
  {
    id: 'g-hr',
    title: '八、人事协同（需求 §3.7）',
    intro: '入口：人事协同 → 员工档案（/hr/employees），含合同 / 培训 / 奖惩页签。',
    docs: [
      {
        id: 'd-emp', title: '员工档案', menu: '人事协同 → 员工档案',
        desc: '员工基础信息、入职资料、岗位、合同、奖惩、培训记录统一归档，支持批量导入导出；身份证等敏感信息列表脱敏。',
        steps: [
          '进入「人事协同 → 员工档案」，点「新增员工」录入信息；列表中身份证<strong>自动脱敏</strong>（前 6 后 4）。',
          '点员工行查看其合同 / 培训 / 奖惩等关联记录。',
        ],
        shot: 'hr',
      },
      {
        id: 'd-contract', title: '合同管理', menu: '人事协同 → 员工档案 → 员工行「合同」',
        desc: '劳动 / 合作合同录入、到期提醒、续签申请、合同归档、台账统计。',
        steps: [
          '在员工档案列表点员工行「合同」打开合同抽屉，录入合同（类型 / 起止 / 编号）；系统对 90 天内到期合同在顶部<strong>到期提醒</strong>。',
          '在合同抽屉点「续签」生成续签合同（原合同自动归档、新合同关联续签链）。',
        ],
        shot: 'hr',
      },
      {
        id: 'd-train', title: '培训管理', menu: '人事协同 → 员工档案 → 培训管理（页签）',
        desc: '培训计划发布、报名、签到、资料上传、考核、记录留存。',
        steps: [
          '「培训」页签发布培训计划。',
          '员工「报名」（防重复）→ 现场「签到」→ 录入「考核」成绩（≥60 分通过）；名单与成绩留档。',
        ],
        shot: 'hr',
      },
      {
        id: 'd-reward', title: '奖惩管理', menu: '人事协同 → 员工档案 → 奖惩管理（页签）',
        desc: '员工奖惩申请、审批、记录归档、数据统计分析。',
        steps: [
          '「奖惩」页签新增奖惩（待审批）→ 管理员「审批」生效。',
          '查看奖惩按类型（奖励 / 惩罚）统计；归档采用软删保留可追溯。',
        ],
        shot: 'hr',
      },
    ],
  },
  {
    id: 'g-asset',
    title: '九、资产管理（需求 §3.8）',
    docs: [
      {
        id: 'd-asset', title: '资产台账', menu: '资产管理 → 资产台账',
        desc: '资产分类、编号、规格型号、采购信息、归属部门、使用人、存放位置全信息登记。',
        steps: [
          '进入「资产管理 → 资产台账」，点「新增」录入资产；支持按关键词 / 状态 / 分类检索。',
        ],
        shot: 'asset',
      },
      {
        id: 'd-asset-flow', title: '资产流转', menu: '资产台账 → 流转',
        desc: '领用、归还、调拨、借用、维修、报废、盘点全流程线上记录，含状态机校验与流转时间线。',
        steps: [
          '在资产行点「流转」，选择动作：领用 / 归还 / 调拨 / 借用 / 维修 / 报废 / <strong>盘点</strong>，填写使用人 / 部门。',
          '系统按状态机校验合法性（如在用资产不可再次领用）；点「时间线」查看全部流转记录。',
        ],
        shot: 'asset',
      },
      {
        id: 'd-asset-alert', title: '资产预警', menu: '资产台账 → 预警横幅',
        desc: '资产闲置（≥90 天）、保修到期、维修保养到期预警。',
        steps: ['资产台账顶部<strong>预警横幅</strong>实时显示：闲置 / 保修将到期 / 维修保养将到期的数量。'],
        shot: 'asset',
      },
      {
        id: 'd-asset-stat', title: '资产统计', menu: '资产台账 → 统计卡片',
        desc: '资产总量、部门分布、状态占比（在用 / 闲置 / 报废）、折旧损耗统计。',
        steps: ['台账顶部统计卡片展示总数 / 总价值 / 在用 / 闲置；统计接口含部门分布与折旧。'],
        shot: 'asset',
      },
    ],
  },
  {
    id: 'g-report',
    title: '十、数据报表（需求 §3.9）',
    docs: [
      {
        id: 'd-dashboard', title: '数据报表看板', menu: '流程审批 → 数据报表',
        desc: '流程发起量、审批完成率 / 通过率、各部门 / 个人效率，4 KPI + 多 ECharts 图表。',
        steps: ['进入「流程审批 → 数据报表」查看 KPI 与趋势图（发起量 / 完成率 / Top 申请人等）。'],
        shot: 'dashboard',
      },
      {
        id: 'd-report-custom', title: '自定义报表与导出', menu: '数据报表 → 自定义 / 导出',
        desc: '整合全量数据的跨域总览、流程超时 / 积压率、自定义维度报表与 Excel / CSV 导出。',
        steps: [
          '跨域总览整合资产 / 人事 / 公文 / 集成等全量计数；超时率统计未结流程占比。',
          '自定义报表按「域 + 维度」（如 资产按状态）分组汇总，并支持<strong>导出 CSV</strong>。',
        ],
        shot: 'dashboard',
      },
      {
        id: 'd-bigscreen', title: '数据大屏', menu: '流程审批 → 数据大屏',
        desc: '可视化大屏直观呈现企业整体办公运营情况，SSE 实时刷新。',
        steps: ['进入「数据大屏」全屏展示；支持集团 / 子公司 / 部门多级视图。'],
        shot: 'bigscreen',
      },
    ],
  },
  {
    id: 'g-integ',
    title: '十一、集成对接（需求 §3.10）',
    intro: '入口：集成对接（/integ）。第三方按「可插拔适配器 + 自包含默认」，填凭据即切真实。',
    docs: [
      {
        id: 'd-sso', title: '单点登录 SSO', menu: '登录页 → 企业微信 / 钉钉登录；集成对接 → SSO 绑定',
        desc: '与企业微信 / 钉钉 / 官网 / 财务 / CRM / ERP 等单点登录免登。',
        steps: [
          '登录页点「企业微信 / 钉钉登录」发起 OAuth；首次需先用账号密码登录后在「SSO 绑定」绑定外部账号。',
          '已绑定用户后续可直接免登进入系统。',
        ],
        shot: 'integ',
      },
      {
        id: 'd-openapi', title: '第三方接口 / 开放 API', menu: '集成对接 → 开放应用',
        desc: '开放标准 API，AppKey/Secret + sha256 签名校验 + nonce 防重放 + 调用计量；支持数据双向同步。',
        steps: [
          '「开放应用」点「新增」生成 AppKey / AppSecret（Secret 仅创建时返回一次，请妥善保存）。',
          '第三方按签名规则调用开放 API；可在「Webhook 订阅」配置事件回调。',
        ],
        shot: 'integ',
      },
      {
        id: 'd-msg', title: '消息对接', menu: '集成对接 → 多通道通知',
        desc: 'OA 消息同步至企业微信 / 钉钉 / 短信 / 邮箱；站内信真实下发，外部渠道配好凭据后真实外呼。',
        steps: [
          '「多通道通知」选择渠道（站内 / 邮件 / 短信 / 企微 / 钉钉）发送测试，查看发送流水。',
          '管理员在系统配置 <code>[notify]</code> 各渠道凭据并启用后，对应渠道切换为真实发送。',
        ],
        shot: 'integ',
      },
      {
        id: 'd-esign', title: '电子签章（诺慧签）', menu: '流程目录 → 用印申请；集成对接 → 电子签章',
        desc: '印章使用联动诺慧签电子签章，默认 mock 可演示，配置凭据后接真实签章。',
        steps: [
          '用印申请审批通过后可触发电子签章；签章流水可在集成对接查看。',
          '配置 <code>[esign] provider=nuohuiqian</code> + 凭据后切换真实诺慧签。',
        ],
        shot: 'integ',
      },
      {
        id: 'd-file', title: '文件存储对接', menu: '各业务页 → 附件上传',
        desc: '附件 / 扫描件统一上传下载，默认本地存储，可对接阿里云 OSS / 腾讯云 COS / S3 / MinIO。',
        steps: [
          '在公文扫描件、培训资料、用印文件等处点「上传附件」直传，列表可下载 / 删除。',
          '管理员在系统配置 <code>[storage] kind</code> 切换云存储后端。',
        ],
      },
    ],
  },
]
</script>

<style scoped lang="scss">
@use '@/styles/variables.scss' as *;

.help-page { display: flex; flex-direction: column; gap: $sp-5; }
.grid { display: grid; grid-template-columns: 240px 1fr; gap: $sp-5; align-items: start; }
@media (max-width: 980px) { .grid { grid-template-columns: 1fr; } .toc { display: none; } }

.toc {
  padding: $sp-3;
  position: sticky; top: $sp-4;
  max-height: calc(100vh - 120px); overflow-y: auto;
  .toc-group { margin-bottom: $sp-3; }
  .toc-group-title {
    font-size: $fs-sm; font-weight: 600; color: $text-primary;
    padding: $sp-2 $sp-2; cursor: pointer; border-radius: $radius-sm;
    &:hover { background: $bg-hover; color: var(--brand-primary); }
  }
  ul { list-style: none; margin: 0 0 0 $sp-2; padding: 0; }
  li {
    padding: 4px $sp-2; border-radius: $radius-sm;
    font-size: $fs-xs; color: $text-secondary; cursor: pointer;
    transition: all $dur-fast $ease;
    &:hover { background: $bg-hover; color: var(--brand-primary); }
  }
}

.doc-pane { display: flex; flex-direction: column; gap: $sp-5; }
.intro :deep(.el-alert__title) { line-height: 1.7; font-weight: 400; }

.grp { scroll-margin-top: $sp-4; }
.grp-title {
  font-size: $fs-lg; font-weight: 700; color: $text-primary;
  margin: 0 0 $sp-2; padding-bottom: $sp-2; border-bottom: 2px solid var(--brand-primary);
}
.grp-intro { color: $text-tertiary; font-size: $fs-sm; margin: 0 0 $sp-3; }

.doc {
  padding: $sp-4 $sp-5; margin-bottom: $sp-4; scroll-margin-top: $sp-4;
  .doc-head { display: flex; align-items: center; gap: $sp-3; flex-wrap: wrap; }
  h4 { margin: 0; font-size: $fs-md; color: $text-primary; }
  .menu-chip {
    font-size: $fs-xs; color: var(--brand-primary);
    background: var(--brand-primary-bg, #eef2ff); padding: 2px 10px; border-radius: $radius-full;
  }
  .doc-desc { color: $text-secondary; line-height: 1.8; margin: $sp-2 0; }
  .steps {
    margin: $sp-2 0; padding-left: 1.4em; color: $text-secondary;
    li { line-height: 1.9; margin: 2px 0; }
  }
  .doc-note { margin: $sp-2 0; }
  .shot {
    margin: $sp-3 0 0; padding: 0;
    img {
      width: 100%; max-width: 920px; border: 1px solid $border-light;
      border-radius: $radius-md; box-shadow: 0 2px 12px rgba(0,0,0,.06); display: block;
    }
    figcaption { font-size: $fs-xs; color: $text-tertiary; margin-top: 6px; text-align: center; }
  }
  :deep(code) {
    background: $bg-hover; padding: 1px 6px; border-radius: $radius-sm;
    font-family: monospace; color: var(--brand-primary);
  }
}
</style>
