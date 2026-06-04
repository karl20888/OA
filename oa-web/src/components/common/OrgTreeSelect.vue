<template>
  <!-- 组织树选择器（P1-E）：替代用户表单「部门」的文本框，按公司拉部门树供选择。
       modelValue 用部门 id 字符串（与 DeptDTO.id / node-key 一致）。 -->
  <el-tree-select
    :model-value="modelValue"
    :data="tree"
    :props="treeProps"
    node-key="id"
    check-strictly
    :render-after-expand="false"
    filterable
    clearable
    :placeholder="placeholder || '选择部门'"
    style="width: 100%"
    @update:model-value="$emit('update:modelValue', $event)"
  />
</template>

<script setup lang="ts">
import { ref, onMounted, watch } from 'vue'
import { orgApi, type DeptDTO } from '@/api/org'

const props = withDefaults(
  defineProps<{
    /** 选中的部门 id（字符串，与 DeptDTO.id 一致）。 */
    modelValue: string | null
    companyId?: number
    placeholder?: string
  }>(),
  { companyId: 1 },
)

defineEmits<{ (e: 'update:modelValue', v: string | null): void }>()

const tree = ref<DeptDTO[]>([])
const treeProps = { label: 'deptName', children: 'children' }

async function load() {
  try {
    tree.value = await orgApi.deptTree(props.companyId)
  } catch {
    tree.value = []
  }
}
onMounted(load)
watch(() => props.companyId, load)
</script>
