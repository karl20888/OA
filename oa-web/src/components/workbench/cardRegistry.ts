import { markRaw, type Component } from 'vue'
import {
  List, Promotion, Odometer, TrendCharts, Warning, Tickets, Box, Document,
  Goods, AlarmClock, Bell, Sunny, Calendar, Grid, DataAnalysis,
} from '@element-plus/icons-vue'

import TodoCard from './cards/TodoCard.vue'
import StartedCard from './cards/StartedCard.vue'
import FlowKpiCard from './cards/FlowKpiCard.vue'
import TrendCard from './cards/TrendCard.vue'
import AlertsCard from './cards/AlertsCard.vue'
import ContractCard from './cards/ContractCard.vue'
import AssetAlertCard from './cards/AssetAlertCard.vue'
import DocPendingCard from './cards/DocPendingCard.vue'
import LowStockCard from './cards/LowStockCard.vue'
import OverdueTaskCard from './cards/OverdueTaskCard.vue'
import NoticeCard from './cards/NoticeCard.vue'
import WeatherCard from './cards/WeatherCard.vue'
import CalendarCard from './cards/CalendarCard.vue'
import ShortcutCard from './cards/ShortcutCard.vue'
import MeetingCard from './cards/MeetingCard.vue'
import DataOverviewCard from './cards/DataOverviewCard.vue'

// ────────────────────────────────────────────────────────────────
// 卡片注册表：工作台所有可用卡片的唯一真源。
// 素材库、栅格渲染、布局规整（normalize）、权限门控都读这里。
// 新增一张卡 = 写一个 cards/XxxCard.vue（body-only）+ 在此登记一项。
// ────────────────────────────────────────────────────────────────

export type CardCategory = 'flow' | 'alert' | 'info' | 'stat'

export const CATEGORY_LABEL: Record<CardCategory, string> = {
  flow: '流程',
  alert: '提醒预警',
  info: '信息工具',
  stat: '统计',
}
export const CATEGORY_ORDER: CardCategory[] = ['flow', 'alert', 'info', 'stat']

/** 权限判定所需的最小接口（与 stores/auth 的 hasPerm/hasRole 兼容，避免强耦合 store 类型）。 */
export interface AuthLike {
  hasPerm(code: string): boolean
  hasRole(role: string): boolean
}

export interface CardSize { w: number; h: number }

export interface CardMeta {
  /** 卡片类型，全局唯一；v1 期同时用作栅格 item.i。 */
  type: string
  title: string
  icon: Component
  category: CardCategory
  /** 拖入栅格时的初始跨度（12 列）。 */
  defaultSize: CardSize
  /** 缩放下限 / 上限（注入 GridItem 的 min-w/min-h/max-w/max-h）。 */
  minSize: CardSize
  maxSize: CardSize
  /** 「查看全部」跳转的完整页路由；缺省则卡头不显跳转入口。 */
  to?: string
  /** 权限判定；缺省=任意登录可见。返回 false 则不进素材库、且从布局剔除。 */
  permission?: (auth: AuthLike) => boolean
  /** body-only 卡片组件（外层卡片 chrome 由 WorkbenchCard 提供）。 */
  component: Component
}

const ADMIN = (a: AuthLike) => a.hasPerm('*') || a.hasRole('super_admin')

export const CARD_REGISTRY: CardMeta[] = [
  // ── 流程 ──
  { type: 'flow.todo', title: '我的待办', icon: markRaw(List), category: 'flow', defaultSize: { w: 6, h: 4 }, minSize: { w: 3, h: 3 }, maxSize: { w: 12, h: 8 }, to: '/flow/todo', component: markRaw(TodoCard) },
  { type: 'flow.started', title: '我发起的', icon: markRaw(Promotion), category: 'flow', defaultSize: { w: 4, h: 4 }, minSize: { w: 3, h: 3 }, maxSize: { w: 12, h: 8 }, to: '/flow/started', component: markRaw(StartedCard) },
  { type: 'flow.kpi', title: '流程 KPI', icon: markRaw(Odometer), category: 'flow', defaultSize: { w: 6, h: 2 }, minSize: { w: 3, h: 2 }, maxSize: { w: 12, h: 3 }, component: markRaw(FlowKpiCard) },
  { type: 'flow.trend', title: '流程发起趋势', icon: markRaw(TrendCharts), category: 'flow', defaultSize: { w: 6, h: 4 }, minSize: { w: 4, h: 3 }, maxSize: { w: 12, h: 6 }, to: '/flow/admin-dashboard', component: markRaw(TrendCard) },

  // ── 提醒预警 ──
  { type: 'alerts.important', title: '重要提醒', icon: markRaw(Warning), category: 'alert', defaultSize: { w: 4, h: 4 }, minSize: { w: 3, h: 3 }, maxSize: { w: 8, h: 8 }, component: markRaw(AlertsCard) },
  { type: 'hr.contracts', title: '合同到期', icon: markRaw(Tickets), category: 'alert', defaultSize: { w: 3, h: 3 }, minSize: { w: 3, h: 3 }, maxSize: { w: 6, h: 8 }, to: '/hr/employees', permission: a => a.hasPerm('hr.employee.update'), component: markRaw(ContractCard) },
  { type: 'asset.alerts', title: '资产预警', icon: markRaw(Box), category: 'alert', defaultSize: { w: 3, h: 3 }, minSize: { w: 3, h: 3 }, maxSize: { w: 6, h: 8 }, to: '/asset/ledger', permission: a => a.hasPerm('asset.create'), component: markRaw(AssetAlertCard) },
  { type: 'doc.pending', title: '待办公文', icon: markRaw(Document), category: 'alert', defaultSize: { w: 3, h: 3 }, minSize: { w: 3, h: 3 }, maxSize: { w: 6, h: 8 }, to: '/doc/documents', permission: a => a.hasPerm('doc.outgoing.write'), component: markRaw(DocPendingCard) },
  { type: 'office.lowstock', title: '低库存', icon: markRaw(Goods), category: 'alert', defaultSize: { w: 3, h: 3 }, minSize: { w: 3, h: 3 }, maxSize: { w: 6, h: 8 }, to: '/office', permission: a => a.hasPerm('office.meeting.write'), component: markRaw(LowStockCard) },
  { type: 'office.overdue', title: '逾期任务', icon: markRaw(AlarmClock), category: 'alert', defaultSize: { w: 3, h: 3 }, minSize: { w: 3, h: 3 }, maxSize: { w: 6, h: 8 }, to: '/office', permission: a => a.hasPerm('office.meeting.write'), component: markRaw(OverdueTaskCard) },

  // ── 信息工具 ──
  { type: 'notify.messages', title: '通知公告', icon: markRaw(Bell), category: 'info', defaultSize: { w: 4, h: 4 }, minSize: { w: 3, h: 3 }, maxSize: { w: 6, h: 8 }, to: '/notifications', component: markRaw(NoticeCard) },
  { type: 'system.weather', title: '天气', icon: markRaw(Sunny), category: 'info', defaultSize: { w: 3, h: 2 }, minSize: { w: 2, h: 2 }, maxSize: { w: 4, h: 4 }, component: markRaw(WeatherCard) },
  { type: 'system.calendar', title: '日历 / 节假日', icon: markRaw(Calendar), category: 'info', defaultSize: { w: 3, h: 4 }, minSize: { w: 3, h: 3 }, maxSize: { w: 4, h: 8 }, component: markRaw(CalendarCard) },
  { type: 'shortcuts', title: '快捷入口', icon: markRaw(Grid), category: 'info', defaultSize: { w: 3, h: 2 }, minSize: { w: 2, h: 2 }, maxSize: { w: 6, h: 4 }, component: markRaw(ShortcutCard) },
  { type: 'office.meetings', title: '我的会议', icon: markRaw(Calendar), category: 'info', defaultSize: { w: 3, h: 3 }, minSize: { w: 3, h: 3 }, maxSize: { w: 6, h: 8 }, to: '/office', permission: a => a.hasPerm('office.meeting.write'), component: markRaw(MeetingCard) },

  // ── 统计 ──
  { type: 'admin.overview', title: '数据总览', icon: markRaw(DataAnalysis), category: 'stat', defaultSize: { w: 6, h: 3 }, minSize: { w: 4, h: 2 }, maxSize: { w: 12, h: 4 }, to: '/flow/admin-dashboard', permission: ADMIN, component: markRaw(DataOverviewCard) },
]

export const CARD_MAP: Record<string, CardMeta> = Object.fromEntries(
  CARD_REGISTRY.map(c => [c.type, c]),
)

/** 当前用户有权使用的卡片（素材库展示用）。 */
export function visibleCards(auth: AuthLike): CardMeta[] {
  return CARD_REGISTRY.filter(c => !c.permission || c.permission(auth))
}

/** 该类型卡片是否对当前用户可用（存在 + 有权）。 */
export function canUseCard(type: string, auth: AuthLike): boolean {
  const m = CARD_MAP[type]
  return !!m && (!m.permission || m.permission(auth))
}
