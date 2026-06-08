<template>
  <div class="help-page">
    <header class="page-header">
      <h2 class="page-title">
        使用手册
      </h2>
      <p class="page-subtitle">
        {{ app.appName }} 全功能操作指南 · 按《OA 系统需求明细》十大模块逐条覆盖（菜单位置 + 操作步骤 + 截图，随发版同步维护）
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
        desc: '账号安全：密码加密存储、支持图形验证码，连续 5 次密码错误账号锁定 30 分钟（需求 §4.2 账号安全）。',
        steps: [
          '在浏览器（Chrome / Edge / 火狐 / 360）打开系统地址，进入登录页。',
          '输入<strong>用户名</strong>与<strong>密码</strong>，默认管理员 <code>admin / Admin@123456</code>。',
          '若管理员开启了<strong>图形验证码</strong>（系统设置 → 安全策略），按图输入验证码，看不清可点图片刷新。',
          '点击「登录」进入系统；也可点击「企业微信 / 钉钉登录」走单点登录（见集成对接）。',
        ],
        shot: 'login',
      },
      {
        id: 'd-portal', title: '首页工作台', menu: '工作台',
        desc: '登录后默认进入工作台：顶部可切换门户视角，下方为可自由拖拽的栅格卡片（待办 / 我发起 / 抄送 / 通知 / 重要提醒 / 流程趋势 / 统计等）。',
        steps: [
          '<strong>门户切换</strong>：Hero 区切换<strong>个人 / 部门 / 子公司 / 集团</strong>门户，按口径聚焦对应卡片（记住上次选择）。',
          '<strong>编辑布局</strong>：点「编辑布局」进入编辑态——拖动卡片标题栏移动、拖右下角缩放、从右侧<strong>素材库</strong>拖入或点击添加、点 ✕ 移除。',
          '点「保存」固化为个人布局（跨设备保留）；点「恢复默认」一键还原。',
        ],
        shot: 'workbench-grid',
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
        id: 'd-config', title: '基础参数配置', menu: '系统管理 → 系统设置',
        desc: 'schema 驱动的友好配置页（不露参数键），分组维护品牌形象、办公规则、安全策略、区域语言；支持图片上传、时段选择，保存即时生效。',
        steps: [
          '进入「系统管理 → 系统设置」，<strong>品牌形象</strong>：系统名称 / 企业 Logo / 登录页背景（上传图片）/ 版权（保存后登录页与页脚即时生效）。',
          '<strong>办公规则</strong>：用时段选择器设标准上下班时间、选择时区。',
          '<strong>安全策略</strong>：开关<strong>登录验证码</strong>、设密码最小长度与复杂度（大写 / 小写 / 数字 / 特殊字符）。',
          '<strong>区域语言</strong>：勾选可用语言包（中文已就绪，其余逐步提供）。',
          '更底层的原始参数仍可在「系统管理 → 系统参数」（高级）按键值维护。',
        ],
        shot: 'settings',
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
        desc: '自定义主题、语言、侧边栏、列表每页条数与通知偏好；工作台布局在工作台「编辑布局」单独配置。',
        steps: [
          '头像菜单 →「偏好设置」，切换<strong>主题</strong>（浅色 / 跟随系统 / 深色，保存即时生效、全站随之切换）。',
          '设置<strong>默认折叠侧边栏</strong>、列表<strong>每页条数</strong>、是否<strong>接收通知</strong>，点「保存」。',
          '语言默认简体中文（英文等逐步提供）。',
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
      {
        id: 'd-orgchart', title: '组织架构图', menu: '组织管理 → 组织架构图',
        desc: '按公司可视化部门层级架构（含负责人），并留痕人员调动记录。',
        steps: [
          '进入「组织管理 → 组织架构图」，右上角选择公司，查看部门层级树（节点可展开 / 折叠、滚轮缩放、拖拽平移；节点标注「部门（负责人）」）。',
          '下方「人员调动记录」表按时间倒序展示调动方向（原部门 → 新部门）、操作人与原因，便于追溯。',
        ],
        shot: 'orgchart',
      },
    ],
  },
  {
    id: 'g-portal',
    title: '四、门户工作台（需求 §3.3）',
    docs: [
      {
        id: 'd-announce', title: '公告资讯', menu: '公告中心',
        desc: '企业公告 / 部门通知 / 制度文件发布，支持分类筛选、置顶、可见范围（全体 / 本部门）、阅读 / 点赞 / 评论统计。',
        steps: [
          '进入「公告中心」按分类筛选或搜索，点公告打开<strong>详情抽屉</strong>（自动计阅读数）。',
          '在详情里<strong>点赞</strong>、<strong>发表评论</strong>；右侧栏看「置顶」与「本月热门」。',
          '管理员（有配置权限）点「发布公告」，设分类 / 正文 / 可见范围 / 置顶。',
        ],
        shot: 'announcements',
      },
      {
        id: 'd-bigscreen-entry', title: '数据大屏', menu: '流程审批 → 数据大屏',
        desc: '1920×1080 暗色可视化大屏，SSE 5 秒实时刷新核心办公运营指标。',
        steps: ['进入「流程审批 → 数据大屏」全屏展示集团办公运营 KPI，适合大屏轮播。'],
        shot: 'bigscreen',
      },
      {
        id: 'd-knowledge', title: '知识库', menu: '公文管理 → 知识库',
        desc: '企业制度 / 办公模板 / 培训资料 / 行业文档分类归档，支持检索、在线预览、下载与可见 / 下载权限管控。',
        steps: [
          '进入「公文管理 → 知识库」，左侧<strong>分类树</strong>可新建 / 编辑 / 删除分类。',
          '右侧按分类或<strong>标题 / 摘要</strong>检索；点「上传文档」选分类 / 填标题摘要 / 选文件，设<strong>可见范围</strong>（全员 / 登录可见）与<strong>下载权限</strong>。',
          '列表对文档可<strong>预览 / 下载 / 删除</strong>。',
        ],
        shot: 'knowledge',
      },
    ],
  },
  {
    id: 'g-flow',
    title: '五、流程审批（核心，需求 §3.4）',
    intro: '高灵活度可视化流程引擎，覆盖全类型办公审批。',
    docs: [
      {
        id: 'd-build-leave',
        title: '★ 实战一（入门）：从零搭一条「请假审批流」',
        menu: '流程审批 → 流程定义 → 新建流程',
        desc: '场景：员工请假 → ① 直属主管审批（必经）→ ② 部门经理审批（仅 ≥3 天才需要，<3 天自动跳过）→ 办结抄送 HR。一个案例打通串行、条件分支、抄送、全流转动作。',
        steps: [
          '<strong>第 1 步｜进设计器</strong>：「流程定义 →『草稿』页签」点<strong>新建流程</strong>，自动进入向导（无需懂 BPMN）。',
          '<strong>第 2 步｜填基本信息</strong>：名称填「请假申请」，绑定表单选「请假单」，分类选「人事」。',
          '<strong>第 3 步｜加第①级</strong>：点 <code>+</code>，节点名「直属主管审批」，审批人类型选<strong>直接主管</strong>，审批方式<strong>单人</strong>，点确定。',
          '<strong>第 4 步｜加第②级（条件分支）</strong>：再点 <code>+</code>，节点名「部门经理审批」，审批人选<strong>部门负责人</strong>；勾选「设置跳过条件」，填<strong>字段「请假天数」/ 比较「不小于」/ 值「3」</strong>——这样 ≥3 天才走部门经理，<3 天自动跳过。',
          '<strong>第 5 步｜（可选）会签 / 或签</strong>：若某级要多人共同审批，把审批方式改<strong>会签</strong>（全部通过才过）或<strong>或签</strong>（任一通过即过）。',
          '<strong>第 6 步｜办结抄送</strong>：在末级节点「办结抄送」处「加角色」选 <strong>HR</strong>，办结后自动抄送 HR 知会。',
          '<strong>第 7 步｜保存并发布</strong>：点<strong>保存草稿</strong>→<strong>发布</strong>，确认后部署到引擎生效。',
          '<strong>第 8 步｜员工发起</strong>：「流程目录 → 人事 → 请假申请」点「发起」，填请假天数 / 原因，提交（≥3 天会自动走到部门经理）。',
          '<strong>第 9 步｜主管审批</strong>：主管在「我的待办」打开<strong>审批抽屉</strong>，点<strong>同意</strong>流转下一级（或拒绝 / 转办 / 加签 / 退回）。',
          '<strong>第 10 步｜看进度与追溯</strong>：发起人在「我发起的」查看<strong>流程图高亮</strong> + <strong>审批时间线</strong>；HR 在「抄送给我」收到这条流程。',
        ],
        note: '提示：审批人是<strong>动态解析</strong>的——张三提交走张三的主管，李四提交走李四的主管，<strong>同一条流程对所有人通用</strong>，不必为每个部门各建一条。',
        shot: 'wizard-leave',
      },
      {
        id: 'd-build-expense',
        title: '★ 实战二（进阶）：自定义「费用报销分级审批流」',
        menu: '流程审批 → 流程定义 → 新建流程',
        desc: '场景：不同人报销、按金额走不同层级领导。靠两招——审批人选「直接主管 / 部门负责人」按提交人自动解析（不同人走各自上级）；每级挂金额「进入条件」（不同金额走不同领导）。',
        steps: [
          '<strong>第 1–2 步｜建流程</strong>：「流程定义 → 新建流程」，名称「费用报销」，绑定表单选「报销单」，分类「财务」。',
          '<strong>第 3 步｜①直属主管（必经）</strong>：审批人<strong>直接主管</strong>，单人，不设条件——谁提交就走谁的主管。',
          '<strong>第 4 步｜②部门负责人</strong>：审批人<strong>部门负责人</strong>；勾选跳过条件「<strong>金额 / 不小于 / 1000</strong>」——满 1000 才走，小额不惊动。',
          '<strong>第 5 步｜③财务经理</strong>：审批人<strong>角色＝财务经理</strong>；条件「<strong>金额 / 不小于 / 5000</strong>」。',
          '<strong>第 6 步｜④总经理</strong>：审批人<strong>顶级负责人</strong>；条件「<strong>金额 / 不小于 / 20000</strong>」。',
          '<strong>第 7 步｜办结抄送财务</strong>：末级「加角色」选「财务」，办结自动抄送存档。',
          '<strong>第 8 步｜保存并发布</strong>。之后同一条流程<strong>按金额自动分流</strong>：800 元 → 仅主管；3000 → 主管 + 部门负责人；8000 → 再到财务经理；5 万 → 直到总经理。',
          '<strong>第 9 步｜多人把关</strong>：若大额需财务与总经理共同审批，把该级方式设<strong>会签</strong>（都通过才过）或<strong>或签</strong>（任一即过）。',
        ],
        note: '<strong>何时转高级模式</strong>：向导是「一条主干 + 每级按条件跳过」，覆盖绝大多数分级审批。若要<strong>真正的并行分支</strong>（如法务、财务两路同时会签再汇聚）、多条完全不同的支路、调用外部系统节点，点右上「转高级模式」用画布画并行 / 排他网关（<strong>向导 → 高级单向不可逆</strong>，转前先存草稿）。',
        shot: 'wizard-expense',
      },
      {
        id: 'd-apply', title: '发起流程', menu: '流程审批 → 流程目录',
        desc: '按人事 / 财务 / 行政 / 业务 / 通用分类，覆盖请假、报销、借款、付款、用印、用车、立项、请示等 30+ 个预置流程。',
        steps: [
          '进入「流程审批 → 流程目录」，按分类或关键词找到流程（如「财务 → 费用报销」）。',
          '点流程卡的「发起」（<strong>未部署的流程按钮置灰</strong>，需管理员先到「流程定义」部署）。',
          '在弹窗填写表单后点「提交」，进入审批并自动跳到「我发起的」。',
          '可在「我发起的」跟踪进度，在「我的请假 / 报销 / 加班 / 其他业务记录」查看分类台账。',
        ],
        shot: 'apply',
      },
      {
        id: 'd-todo', title: '处理待办（审批抽屉）', menu: '流程审批 → 我的待办',
        desc: '点开待办弹出右侧审批抽屉，支持同意、拒绝、转办、加签、退回（到历史节点）等动作；撤回自己发起的流程见「我发起的」。',
        steps: [
          '在「我的待办」点任务，打开<strong>右侧审批抽屉</strong>：概要 / 表单数据（只读）/ 流程图（当前节点高亮）/ 流转历史 / 审批意见。',
          '底部操作：<strong>同意</strong>（可填审批意见，流转下一节点）/<strong>拒绝</strong>（须填原因）/<strong>转办</strong>（选人接办）/<strong>加签</strong>（临时加审批人，可多选）/<strong>退回</strong>（选历史节点回退）。',
          '审批人由设计时规则<strong>动态解析</strong>：直接主管 / 部门负责人 / 顶级负责人 / 角色 / 指定人。',
        ],
        note: '审批节点支持<strong>超时提醒</strong>与离岗自动转代理人（见委托管理）；<strong>撤回</strong>在「我发起的」对进行中流程操作。',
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
        id: 'd-designer', title: '流程设计器（向导 / 高级双模式）', menu: '流程审批 → 流程定义 → 新建流程',
        desc: '普通用户用「向导」竖向逐级配置即可（无需懂 BPMN）；管理员可「转高级模式」用 bpmn-js 画布画并行 / 排他网关等复杂拓扑。手把手搭建见上方两个实战案例。',
        steps: [
          '进入「流程定义 →『草稿』页签」点<strong>新建流程</strong>，默认进入<strong>向导</strong>：填名称、绑定表单、选分类。',
          '竖向点 <code>+</code> 逐级添加审批节点；每个节点设审批人（5 类）/ 审批方式（单人 / 会签 / 或签）/ 跳过条件 / 办结抄送 / 只读字段。',
          '点<strong>保存草稿</strong>→<strong>发布</strong>部署到引擎（流程标识自动生成，无需填写）。',
          '需要并行分支、多支路、外部服务节点等复杂拓扑时，点右上<strong>转高级模式</strong>（bpmn-js 画布，术语已全中文化；<strong>向导 → 高级单向不可逆</strong>，转前先存草稿）。',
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
        desc: '系统预置 30+ 个流程，覆盖需求列举的全部类别（按目录分类发起即可）：',
        steps: [
          '<strong>人事类</strong>：请假申请、加班申请、出差申请、考勤补登、调岗申请、入职申请、离职申请。',
          '<strong>财务类</strong>：费用报销、借款申请、付款申请、发票开具、预算申请、费用核销。',
          '<strong>行政类</strong>：用印申请（联动诺慧签电子签章）、用车申请、用品申领、加班餐、场地申请、维修申请、证照借用、接待申请、外出登记。',
          '<strong>业务类</strong>：合同审批、项目立项、对外发文、客户对接、任务分派、资料报备。',
          '<strong>通用类</strong>：通用请示、工作汇报、跨部门协作（并行会签）、事项报备。',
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
        desc: '公文拟稿、提交审批、签发、发文全流程；文号自动生成、可走审批流转。',
        steps: [
          '进入「公文管理 → 发文/收文」，在「发文」页签点「拟稿发文」，填写标题 / 类型 / 正文（<strong>文号自动生成</strong>，如 天行发〔2026〕001号）。',
          '草稿可点「<strong>提交审批</strong>」走流程审批（与流程引擎联动，状态随审批推进）；审定后点「签发」改为已发状态。',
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
        desc: '车辆档案、用车申请、派车指派、行车记录、油耗登记、保养 / 年检到期预警。',
        steps: [
          '「车辆管理」页签录入车辆档案（车牌 / 品牌 / 下次保养 / 下次年检）。',
          '用车申请走「流程目录 → 用车申请」；审批通过后进入<strong>待派车</strong>列表，点「派车」<strong>指派车辆 + 司机</strong>，自动生成行车记录。',
          '补充「行车记录」（目的地 / 起止里程 / 油耗）；点「预警」查看保养 / 年检临近到期的车辆。',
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
        desc: '资产闲置（≥90 天）、保修到期、维修保养到期、报废到期预警。',
        steps: ['资产台账顶部<strong>预警横幅</strong>实时显示：闲置 / 保修将到期 / 维修保养将到期 / <strong>报废将到期</strong>的数量。'],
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
