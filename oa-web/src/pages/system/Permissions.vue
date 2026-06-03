<template>
  <div class="perms-page">
    <header class="page-header">
      <h2 class="page-title">
        权限点管理
      </h2>
      <p class="page-subtitle">
        菜单 + 按钮 + 接口 + 数据 四维（W3b 已 seed 49 个；W4 起由代码注解自动扫码维护）
      </p>
    </header>

    <div class="oa-card">
      <div class="toolbar">
        <div class="tb-left">
          <el-radio-group
            v-model="typeFilter"
            size="default"
          >
            <el-radio-button :value="0">
              全部
            </el-radio-button>
            <el-radio-button :value="1">
              菜单
            </el-radio-button>
            <el-radio-button :value="2">
              按钮
            </el-radio-button>
            <el-radio-button :value="3">
              接口
            </el-radio-button>
            <el-radio-button :value="4">
              数据
            </el-radio-button>
          </el-radio-group>
          <el-input
            v-model="kw"
            placeholder="搜索 code / name"
            clearable
            :prefix-icon="Search"
            style="width:220px;margin-left:12px"
          />
        </div>
        <div class="tb-right muted">
          共 {{ flat.length }} 个权限点
        </div>
      </div>

      <el-tree
        :data="filteredTree"
        :props="{ label: 'permName', children: 'children' }"
        default-expand-all
        node-key="permCode"
        :indent="22"
        class="perm-tree"
      >
        <template #default="{ data }">
          <div class="row">
            <el-tag
              size="small"
              :type="tagType(data.permType)"
              effect="plain"
              class="t-type"
            >
              {{ TYPE[data.permType] }}
            </el-tag>
            <span class="name">{{ data.permName }}</span>
            <code class="code">{{ data.permCode }}</code>
            <span
              v-if="data.path"
              class="muted"
            >路由 {{ data.path }}</span>
            <span
              v-if="data.api"
              class="muted"
            >API {{ data.api }}</span>
          </div>
        </template>
      </el-tree>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, onActivated } from 'vue'
import { Search } from '@element-plus/icons-vue'
import { orgApi, type PermissionDTO } from '@/api/org'

const TYPE = { 1: '菜单', 2: '按钮', 3: '接口', 4: '数据' } as Record<number, string>
function tagType(t: number) {
  return t === 1 ? 'primary' : t === 2 ? 'success' : t === 3 ? 'warning' : 'danger'
}

const typeFilter = ref(0)
const kw = ref('')
const tree = ref<PermissionDTO[]>([])
const flat = ref<PermissionDTO[]>([])

const filteredTree = computed(() => filterTree(tree.value))

function filterTree(nodes: PermissionDTO[]): PermissionDTO[] {
  return nodes
    .map(n => {
      const kids = filterTree(n.children || [])
      const matchType = !typeFilter.value || n.permType === typeFilter.value
      const matchKw   = !kw.value || `${n.permCode}${n.permName}`.toLowerCase().includes(kw.value.toLowerCase())
      if (matchType && matchKw) return { ...n, children: kids }
      if (kids.length) return { ...n, children: kids }   // 子匹配则保留父
      return null
    })
    .filter(Boolean) as PermissionDTO[]
}

onActivated(async () => {
  tree.value = await orgApi.permissionTree()
  flat.value = await orgApi.listPermissions()
})
</script>

<style scoped lang="scss">
@use '@/styles/variables.scss' as *;

.perms-page { display: flex; flex-direction: column; gap: $sp-5; }
.toolbar {
  display: flex; justify-content: space-between; align-items: center;
  padding: $sp-3 $sp-5;
  border-bottom: 1px solid $border-light;
}
.tb-left { display: flex; gap: $sp-3; align-items: center; }
.muted { color: $text-tertiary; font-size: $fs-sm; }

.perm-tree {
  padding: $sp-3 $sp-4;
  :deep(.el-tree-node__content) { height: 36px; }
}
.row {
  display: flex; align-items: center; gap: $sp-3; flex: 1;
  .t-type { font-size: 10px; padding: 0 5px; height: 18px; line-height: 16px; flex-shrink: 0; }
  .name { color: $text-primary; font-weight: 500; }
  .code {
    background: $bg-active; padding: 1px 6px; border-radius: $radius-sm;
    font-family: 'JetBrains Mono', ui-monospace, monospace;
    font-size: $fs-xs; color: $text-secondary;
  }
}
</style>
