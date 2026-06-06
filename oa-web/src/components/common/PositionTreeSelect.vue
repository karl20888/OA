<template>
  <!-- 岗位树多选选择器：用户可属多个岗位（一岗多人 / 一人多岗）。岗位为树形，按层级展示供勾选。
       modelValue 用岗位 id 数组（number[]，与 PositionDTO.id 对应）；
       el-tree-select 的 node-key 取字符串 id，故内部做 number↔string 转换以保证回显正确。 -->
  <el-tree-select
    :model-value="strVal"
    :data="tree"
    :props="treeProps"
    node-key="id"
    multiple
    show-checkbox
    check-strictly
    :render-after-expand="false"
    filterable
    clearable
    collapse-tags
    collapse-tags-tooltip
    :placeholder="placeholder || '可多岗（可选）'"
    style="width: 100%"
    @update:model-value="onUpdate"
  />
</template>

<script setup lang="ts">
import { ref, computed, onMounted } from 'vue'
import { orgApi, type PositionDTO } from '@/api/org'

const props = withDefaults(
  defineProps<{
    /** 选中的岗位 id 数组（number[]，与 PositionDTO.id 对应）。 */
    modelValue: number[]
    placeholder?: string
  }>(),
  { modelValue: () => [] },
)
const emit = defineEmits<{ (e: 'update:modelValue', v: number[]): void }>()

// el-tree-select 的 node-key 是字符串 id，modelValue 是 number[]，两侧做转换。
const strVal = computed(() => (props.modelValue || []).map(String))
function onUpdate(v: string[]) {
  emit('update:modelValue', (v || []).map(Number))
}

const tree = ref<PositionDTO[]>([])
const treeProps = { label: 'posName', children: 'children' }

async function load() {
  try {
    tree.value = await orgApi.positionTree()
  } catch {
    tree.value = []
  }
}
onMounted(load)
</script>
