<template>
  <div class="oa-card alerts-card">
    <div class="oa-card-header">
      <div class="title">
        重要提醒
      </div>
      <a
        class="more"
        @click="goApply"
      >发起流程 →</a>
    </div>
    <ul
      v-if="alerts.length"
      class="alert-list"
    >
      <li
        v-for="a in alerts"
        :key="a.to"
        @click="go(a.to)"
      >
        <span
          class="al-icon"
          :class="`lv-${a.level}`"
        >
          <el-icon :size="16"><component :is="a.icon" /></el-icon>
        </span>
        <div class="al-body">
          <div class="al-text">
            {{ a.text }}
          </div>
          <div
            v-if="a.sub"
            class="al-sub"
          >
            {{ a.sub }}
          </div>
        </div>
        <el-icon
          class="al-arrow"
          :size="14"
        >
          <ArrowRight />
        </el-icon>
      </li>
    </ul>
    <div
      v-else-if="!loading"
      class="alert-empty"
    >
      暂无重要提醒，一切尽在掌握 🎉
    </div>
    <div
      v-else
      class="alert-empty"
    >
      加载中…
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, markRaw, onMounted, onActivated } from 'vue'
import { useRouter } from 'vue-router'
import {
  ArrowRight, Box, Van, Tickets, CopyDocument,
} from '@element-plus/icons-vue'
import { useAuthStore } from '@/stores/auth'
import { hrApi } from '@/api/hr'
import { assetApi } from '@/api/asset'
import { officeApi } from '@/api/office'
import { ccApi } from '@/api/flow'

interface AlertItem {
  level: 'high' | 'mid' | 'info'
  icon: any
  text: string
  sub?: string
  to: string
}

const auth = useAuthStore()
const router = useRouter()
const alerts = ref<AlertItem[]>([])
const loading = ref(true)

function go(to: string) { router.push(to) }
function goApply() { router.push('/flow/apply') }

async function load() {
  loading.value = true
  const collected: AlertItem[] = []
  const jobs: Promise<void>[] = []

  // 抄送未读（所有登录用户）
  jobs.push(
    ccApi.ccUnreadCount({ silent: true }).then((r) => {
      const n = r?.count || 0
      if (n > 0) {
        collected.push({
          level: 'info', icon: markRaw(CopyDocument),
          text: `有 ${n} 条抄送待查看`, sub: '点击查看抄送给我的流程',
          to: '/flow/cc',
        })
      }
    }).catch(() => { /* 隐藏该类 */ }),
  )

  // HR：合同到期
  if (auth.hasPerm('hr.employee.update')) {
    jobs.push(
      hrApi.expiringContracts().then((rows) => {
        const n = rows?.length || 0
        if (n > 0) {
          const first = rows[0]
          collected.push({
            level: 'high', icon: markRaw(Tickets),
            text: `${n} 份合同即将到期`,
            sub: first ? `最近：${first.empName || ''} ${first.contractNo}（${first.endDate || ''}）` : undefined,
            to: '/hr/employees',
          })
        }
      }).catch(() => { /* 隐藏该类 */ }),
    )
  }

  // 资产：闲置/保修/保养
  if (auth.hasPerm('asset.create')) {
    jobs.push(
      assetApi.alerts().then((r) => {
        const idle = (r?.idleOver90d?.length) || 0
        const warranty = (r?.warrantyExpiring?.length) || 0
        const maintain = (r?.maintainDue?.length) || 0
        const total = idle + warranty + maintain
        if (total > 0) {
          const parts: string[] = []
          if (warranty) parts.push(`保修到期 ${warranty}`)
          if (maintain) parts.push(`保养到期 ${maintain}`)
          if (idle) parts.push(`闲置超 90 天 ${idle}`)
          collected.push({
            level: warranty || maintain ? 'high' : 'mid', icon: markRaw(Box),
            text: `资产预警 ${total} 项`, sub: parts.join('，'),
            to: '/asset/ledger',
          })
        }
      }).catch(() => { /* 隐藏该类 */ }),
    )
  }

  // 车辆：保养/年检（office 模块）
  if (auth.hasPerm('office.meeting.write')) {
    jobs.push(
      officeApi.vehicleAlerts().then((r) => {
        const maintain = (r?.maintainDue?.length) || 0
        const inspect = (r?.inspectDue?.length) || 0
        const total = maintain + inspect
        if (total > 0) {
          const parts: string[] = []
          if (maintain) parts.push(`保养到期 ${maintain}`)
          if (inspect) parts.push(`年检到期 ${inspect}`)
          collected.push({
            level: 'mid', icon: markRaw(Van),
            text: `车辆预警 ${total} 项`, sub: parts.join('，'),
            // 车辆是「行政办公」页内 tab，无独立路由，跳 /office 主页避免死链(NotFound)。
            to: '/office',
          })
        }
      }).catch(() => { /* 隐藏该类 */ }),
    )
  }

  await Promise.all(jobs)
  // 等级排序：high > mid > info
  const rank: Record<string, number> = { high: 0, mid: 1, info: 2 }
  collected.sort((a, b) => rank[a.level] - rank[b.level])
  alerts.value = collected
  loading.value = false
}

onMounted(load)
// keep-alive 缓存下每次返回工作台都刷新，避免显示过期提醒（与 Workbench 的 onActivated 一致）
onActivated(load)
</script>

<style scoped lang="scss">
@use '@/styles/variables.scss' as *;

.alert-list { list-style: none; padding: 0; margin: 0; }
.alert-list li {
  display: flex; align-items: center; gap: $sp-3;
  padding: $sp-3 $sp-5;
  border-bottom: 1px solid $border-light;
  cursor: pointer;
  transition: background $dur-fast $ease;
  &:hover { background: $bg-hover; }
  &:last-child { border-bottom: none; }
}
.al-icon {
  width: 32px; height: 32px; flex-shrink: 0;
  border-radius: $radius-md;
  display: grid; place-items: center;
  &.lv-high { background: color-mix(in srgb, $color-danger 14%, transparent); color: $color-danger; }
  &.lv-mid  { background: color-mix(in srgb, $color-warning 16%, transparent); color: $color-warning; }
  &.lv-info { background: color-mix(in srgb, var(--brand-primary) 14%, transparent); color: var(--brand-primary); }
}
.al-body { flex: 1; min-width: 0; }
.al-text {
  font-size: $fs-sm; color: $text-primary;
  overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
}
.al-sub {
  margin-top: 2px; font-size: $fs-xs; color: $text-tertiary;
  overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
}
.al-arrow { color: $text-tertiary; flex-shrink: 0; }
.alert-empty {
  padding: $sp-6 $sp-5; text-align: center;
  color: $text-tertiary; font-size: $fs-sm;
}
.more { color: var(--brand-primary); font-size: $fs-xs; cursor: pointer; }
</style>
