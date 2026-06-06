<template>
  <CardList
    :items="items"
    :loading="loading"
    empty-text="暂无重要提醒，一切尽在掌握 🎉"
  />
</template>

<script setup lang="ts">
import { ref, markRaw, onMounted, onActivated } from 'vue'
import { Box, Van, Tickets, CopyDocument } from '@element-plus/icons-vue'
import CardList from '../parts/CardList.vue'
import type { CardListItem } from '../parts/types'
import { useAuthStore } from '@/stores/auth'
import { hrApi } from '@/api/hr'
import { assetApi } from '@/api/asset'
import { officeApi } from '@/api/office'
import { ccApi } from '@/api/flow'

// 重要提醒：跨模块聚合（抄送未读 / 合同到期 / 资产预警 / 车辆预警），按等级排序。
// 各子项按权限门控并独立容错——某模块失败仅隐藏该类，不影响整卡。
type Ranked = CardListItem & { _rank: number }

const auth = useAuthStore()
const items = ref<CardListItem[]>([])
const loading = ref(true)
const RANK = { high: 0, mid: 1, info: 2 }

async function load() {
  loading.value = true
  const collected: Ranked[] = []
  const jobs: Promise<void>[] = []

  jobs.push(ccApi.ccUnreadCount({ silent: true }).then((r) => {
    const n = r?.count || 0
    if (n > 0) collected.push({ key: 'cc', _rank: RANK.info, iconLevel: 'info', icon: markRaw(CopyDocument), title: `有 ${n} 条抄送待查看`, sub: '点击查看抄送给我的流程', to: '/flow/cc' })
  }).catch(() => { /* 隐藏该类 */ }))

  if (auth.hasPerm('hr.employee.update')) {
    jobs.push(hrApi.expiringContracts().then((rows) => {
      const n = rows?.length || 0
      if (n > 0) {
        const f = rows[0]
        collected.push({ key: 'hr', _rank: RANK.high, iconLevel: 'high', icon: markRaw(Tickets), title: `${n} 份合同即将到期`, sub: f ? `最近：${f.empName || ''} ${f.contractNo}（${f.endDate || ''}）` : undefined, to: '/hr/employees' })
      }
    }).catch(() => {}))
  }

  if (auth.hasPerm('asset.create')) {
    jobs.push(assetApi.alerts().then((r) => {
      const warranty = r?.warrantyExpiring?.length || 0
      const maintain = r?.maintainDue?.length || 0
      const idle = r?.idleOver90d?.length || 0
      const total = warranty + maintain + idle
      if (total > 0) {
        const parts: string[] = []
        if (warranty) parts.push(`保修到期 ${warranty}`)
        if (maintain) parts.push(`保养到期 ${maintain}`)
        if (idle) parts.push(`闲置超 90 天 ${idle}`)
        const high = warranty || maintain
        collected.push({ key: 'asset', _rank: high ? RANK.high : RANK.mid, iconLevel: high ? 'high' : 'mid', icon: markRaw(Box), title: `资产预警 ${total} 项`, sub: parts.join('，'), to: '/asset/ledger' })
      }
    }).catch(() => {}))
  }

  if (auth.hasPerm('office.meeting.write')) {
    jobs.push(officeApi.vehicleAlerts().then((r) => {
      const maintain = r?.maintainDue?.length || 0
      const inspect = r?.inspectDue?.length || 0
      const total = maintain + inspect
      if (total > 0) {
        const parts: string[] = []
        if (maintain) parts.push(`保养到期 ${maintain}`)
        if (inspect) parts.push(`年检到期 ${inspect}`)
        collected.push({ key: 'vehicle', _rank: RANK.mid, iconLevel: 'mid', icon: markRaw(Van), title: `车辆预警 ${total} 项`, sub: parts.join('，'), to: '/office' })
      }
    }).catch(() => {}))
  }

  await Promise.all(jobs)
  collected.sort((a, b) => a._rank - b._rank)
  items.value = collected
  loading.value = false
}
onMounted(load)
onActivated(load)
</script>
