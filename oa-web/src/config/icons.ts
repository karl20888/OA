// 以「字符串名」动态渲染（<component :is="m.icon" />）的图标白名单。
// 来源：config/menu.ts、router meta.icon、stores/tabs.ts，以及侧边栏/头部的兜底名
// （Folder/Minus/Expand/Fold）。其余页内图标均以 markRaw(具名 import) 使用，不依赖全局注册，
// 故无需在此登记。新增「字符串名」图标时，记得同步加进这张表。
import type { Component } from 'vue'
import {
  Avatar, Bell, Box, Calendar, CircleCheck, Compass, Connection, CopyDocument,
  DataAnalysis, Document, DocumentChecked, Edit, EditPen, Expand, Files, Fold,
  Folder, HomeFilled, List, Lock, Message, Minus, Money, Monitor, OfficeBuilding,
  Promotion, SetUp, Setting, Share, Stopwatch, Tickets, Tools, User, UserFilled,
} from '@element-plus/icons-vue'

export const whitelistIcons: Record<string, Component> = {
  Avatar, Bell, Box, Calendar, CircleCheck, Compass, Connection, CopyDocument,
  DataAnalysis, Document, DocumentChecked, Edit, EditPen, Expand, Files, Fold,
  Folder, HomeFilled, List, Lock, Message, Minus, Money, Monitor, OfficeBuilding,
  Promotion, SetUp, Setting, Share, Stopwatch, Tickets, Tools, User, UserFilled,
}
