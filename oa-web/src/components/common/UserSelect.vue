<template>
  <!-- 内联用户选择器（P1-E）：替代「负责人/岗位人员」等处的文本框/数字 id 输入。
       el-select remote 搜索 + initialOptions 回显已选项。单/多选由 multiple 控制。 -->
  <el-select
    :model-value="modelValue"
    :multiple="multiple"
    filterable
    remote
    reserve-keyword
    clearable
    collapse-tags
    :remote-method="remoteSearch"
    :loading="searching"
    :placeholder="placeholder || '输入用户名 / 姓名搜索'"
    style="width: 100%"
    @update:model-value="$emit('update:modelValue', $event)"
  >
    <el-option
      v-for="o in mergedOptions"
      :key="o.value"
      :label="o.label"
      :value="o.value"
    />
  </el-select>
</template>

<script setup lang="ts">
import { ref, computed } from 'vue'
import { userApi } from '@/api/users'

const props = withDefaults(
  defineProps<{
    /** 选中的 user id（单选 number，多选 number[]）。 */
    modelValue: number | number[] | null | undefined
    multiple?: boolean
    placeholder?: string
    /** 回显已选项（编辑态传入，避免只显示数字 id）。 */
    initialOptions?: Array<{ value: number; label: string }>
  }>(),
  { multiple: false },
)

defineEmits<{ (e: 'update:modelValue', v: number | number[] | null): void }>()

const searched = ref<Array<{ value: number; label: string }>>([])
const searching = ref(false)

// 合并「初始回显项 + 搜索结果」，按 value 去重，保证已选项始终有 label。
const mergedOptions = computed(() => {
  const map = new Map<number, string>()
  for (const o of props.initialOptions || []) map.set(o.value, o.label)
  for (const o of searched.value) map.set(o.value, o.label)
  return Array.from(map, ([value, label]) => ({ value, label }))
})

async function remoteSearch(keyword: string) {
  if (!keyword) {
    searched.value = []
    return
  }
  searching.value = true
  try {
    const r = await userApi.list({ keyword, pageNo: 1, pageSize: 20 })
    searched.value = (r.records || []).map((u) => ({
      value: Number(u.id),
      label: u.nickname || u.realName || u.username || '#' + u.id,
    }))
  } catch {
    searched.value = []
  } finally {
    searching.value = false
  }
}
</script>
