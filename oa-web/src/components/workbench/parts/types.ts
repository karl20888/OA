import type { Component } from 'vue'

/** 卡片通用列表行（CardList 消费）。 */
export interface CardListItem {
  key: string | number
  icon?: Component
  /** 图标底色档：high(红) / mid(黄) / info(蓝)；缺省无底色。 */
  iconLevel?: 'high' | 'mid' | 'info'
  tag?: string
  tagType?: 'primary' | 'success' | 'warning' | 'danger' | 'info'
  title: string
  sub?: string
  /** 行尾附加信息（时间 / 耗时 / 数量等）。 */
  extra?: string
  /** 点击跳转路由；缺省则向上 emit('select', item)。 */
  to?: string
}

/** 数字磁贴（CardTiles 消费）。 */
export interface StatTile {
  label: string
  value: number | string
  unit?: string
  /** 强调色（左条 / 数值）；缺省品牌主色。 */
  color?: string
  to?: string
}
