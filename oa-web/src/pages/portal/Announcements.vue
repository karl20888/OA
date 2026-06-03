<template>
  <div class="ann-page">
    <header class="page-header">
      <h2 class="page-title">
        公告中心
      </h2>
      <p class="page-subtitle">
        企业公告 · 部门通知 · 制度文件
      </p>
    </header>

    <div class="layout">
      <main class="ann-main">
        <div class="oa-card filter">
          <el-radio-group
            v-model="cat"
            size="default"
          >
            <el-radio-button value="all">
              全部
            </el-radio-button>
            <el-radio-button value="group">
              集团
            </el-radio-button>
            <el-radio-button value="hr">
              人事
            </el-radio-button>
            <el-radio-button value="fin">
              财务
            </el-radio-button>
            <el-radio-button value="adm">
              行政
            </el-radio-button>
            <el-radio-button value="biz">
              业务
            </el-radio-button>
          </el-radio-group>
          <el-input
            v-model="kw"
            placeholder="搜索标题"
            clearable
            :prefix-icon="Search"
            style="width: 240px"
          />
        </div>

        <div
          v-for="a in filtered"
          :key="a.id"
          class="ann-item oa-card"
        >
          <div class="ai-head">
            <el-tag
              :type="a.tagType"
              effect="dark"
            >
              {{ a.tag }}
            </el-tag>
            <span class="ai-title">{{ a.title }}</span>
            <el-tag
              v-if="a.top"
              type="danger"
              effect="plain"
              size="small"
            >
              置顶
            </el-tag>
          </div>
          <div class="ai-summary">
            {{ a.summary }}
          </div>
          <div class="ai-meta">
            <span><el-icon><User /></el-icon> {{ a.author }}</span>
            <span><el-icon><Clock /></el-icon> {{ a.time }}</span>
            <span><el-icon><View /></el-icon> {{ a.views }} 浏览</span>
            <span><el-icon><Pointer /></el-icon> {{ a.likes }} 赞</span>
          </div>
        </div>
      </main>

      <aside class="ann-side">
        <div class="oa-card">
          <div class="oa-card-header">
            <div class="title">
              置顶
            </div>
          </div>
          <ul class="side-list">
            <li
              v-for="a in topList"
              :key="a.id"
            >
              <span
                class="dot"
                :style="{ background: a.color }"
              />
              <span class="sl-title">{{ a.title }}</span>
            </li>
          </ul>
        </div>
        <div class="oa-card">
          <div class="oa-card-header">
            <div class="title">
              本月热门
            </div>
          </div>
          <ul class="side-list">
            <li
              v-for="(a, i) in hot"
              :key="a.id"
            >
              <span
                class="rank"
                :class="{ top3: i < 3 }"
              >{{ i + 1 }}</span>
              <span class="sl-title">{{ a.title }}</span>
              <span class="muted">{{ a.views }}</span>
            </li>
          </ul>
        </div>
      </aside>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, computed } from 'vue'
import { Search, User, Clock, View, Pointer } from '@element-plus/icons-vue'

const cat = ref('all')
const kw = ref('')

const list = [
  { id: 1, cat: 'group', tag: '集团',  tagType: 'danger',  top: true,  title: '关于 2026 年六一儿童节放假安排的通知',     summary: '根据国务院办公厅通知精神，结合公司实际，6 月 1 日（周一）当日，全集团调休一天，预祝各位同事节日快乐。', author: '集团总裁办', time: '2026-05-27 09:12', views: 412, likes: 38, color: '#ef4444' },
  { id: 2, cat: 'hr',    tag: '人事',  tagType: 'warning', top: true,  title: '5 月绩效考核结果公示',                      summary: 'HR 中心已完成 5 月份各部门绩效考核结果汇总，公示期 2026-05-26 至 2026-05-30，如有异议请联系 HRBP。',     author: '人力资源中心', time: '2026-05-26 17:30', views: 318, likes: 22, color: '#f59e0b' },
  { id: 3, cat: 'adm',   tag: '行政',  tagType: 'success', top: false, title: '总部 12 层会议室翻新通知（5/30 起）',        summary: '5 月 30 日至 6 月 5 日，12 层会议室进行装修，期间请大家预约 11 层或 14 层会议室，给您带来不便敬请谅解。', author: '行政部',     time: '2026-05-25 14:08', views: 186, likes: 11, color: '#10b981' },
  { id: 4, cat: 'fin',   tag: '财务',  tagType: 'info',    top: false, title: '5 月报销单提交截止：每月 25 日',             summary: '请各部门同事注意，5 月份费用报销单已于昨日截止，本月新增报销请于 6 月 1 日重新提交。', author: '财务中心',   time: '2026-05-24 11:22', views: 245, likes: 7,  color: '#3b82f6' },
  { id: 5, cat: 'biz',   tag: '业务',  tagType: 'primary',         top: false, title: '与 ACME 公司战略合作正式启动',               summary: '经过近 3 个月谈判，与 ACME 集团的战略合作框架协议已于今日正式签署，标志着公司国际业务进入新阶段。', author: '业务中心',   time: '2026-05-22 16:45', views: 580, likes: 64, color: '#8b5cf6' },
  { id: 6, cat: 'hr',    tag: '人事',  tagType: 'warning', top: false, title: '关于优化年假休假管理流程的通知',             summary: '为简化年假申请流程，自 6 月 1 日起，3 天以内的年假申请简化为"直接主管审批 → HR 备案"两步流转。', author: '人力资源中心', time: '2026-05-20 09:15', views: 412, likes: 53, color: '#f59e0b' },
  { id: 7, cat: 'adm',   tag: '行政',  tagType: 'success', top: false, title: '夏季空调温度调整：建议 26°C',                summary: '为响应国家节能号召，建议办公区空调温度保持在 26°C，行政将定期巡查。', author: '行政部', time: '2026-05-18 10:08', views: 132, likes: 9, color: '#10b981' },
]

const filtered = computed(() => list.filter(a => {
  if (cat.value !== 'all' && a.cat !== cat.value) return false
  if (kw.value && !a.title.includes(kw.value) && !a.summary.includes(kw.value)) return false
  return true
}))

const topList = list.filter(a => a.top)
const hot = [...list].sort((a, b) => b.views - a.views).slice(0, 5)
</script>

<style scoped lang="scss">
@use '@/styles/variables.scss' as *;

.ann-page { display: flex; flex-direction: column; gap: $sp-5; }

.layout { display: grid; grid-template-columns: 1fr 300px; gap: $sp-4; align-items: start; }

.ann-main { display: flex; flex-direction: column; gap: $sp-4; min-width: 0; }
.filter {
  padding: $sp-3 $sp-5;
  display: flex; justify-content: space-between; align-items: center; gap: $sp-4;
}

.ann-item {
  padding: $sp-5;
  cursor: pointer;
  &:hover { box-shadow: $shadow-md; }
}
.ai-head { display: flex; align-items: center; gap: $sp-3; margin-bottom: $sp-2; }
.ai-title { font-size: $fs-md; font-weight: 600; color: $text-primary; flex: 1; }
.ai-summary { color: $text-secondary; font-size: $fs-sm; line-height: 1.7; margin-bottom: $sp-3; }
.ai-meta {
  display: flex; gap: $sp-5;
  color: $text-tertiary; font-size: $fs-xs;
  span { display: inline-flex; align-items: center; gap: 4px; }
}

.ann-side { display: flex; flex-direction: column; gap: $sp-4; }
.side-list {
  list-style: none; padding: 0; margin: 0;
  li {
    display: flex; align-items: center; gap: $sp-3;
    padding: $sp-3 $sp-5;
    cursor: pointer; transition: background $dur-fast $ease;
    border-bottom: 1px solid $border-light;
    &:hover { background: $bg-hover; }
    &:last-child { border-bottom: none; }
    .dot { width: 8px; height: 8px; border-radius: 50%; flex-shrink: 0; }
    .sl-title {
      flex: 1; min-width: 0; font-size: $fs-sm;
      overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
    }
    .muted { color: $text-tertiary; font-size: $fs-xs; }
    .rank {
      width: 20px; height: 20px;
      background: $bg-active; color: $text-tertiary;
      display: grid; place-items: center;
      border-radius: $radius-sm; font-size: $fs-xs;
      font-weight: 600;
      &.top3 { background: $gradient-primary; color: #fff; }
    }
  }
}

@media (max-width: 1080px) {
  .layout { grid-template-columns: 1fr; }
}
</style>
