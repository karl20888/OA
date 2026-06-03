<template>
  <el-dialog
    :model-value="visible"
    :title="title || (multiple ? '选择多人' : '选择人员')"
    width="460px"
    append-to-body
    @update:model-value="onDialogVisible"
  >
    <el-select
      v-model="picked"
      :multiple="multiple"
      filterable
      remote
      reserve-keyword
      clearable
      :remote-method="remoteSearch"
      :loading="searching"
      placeholder="输入用户名 / 姓名搜索"
      style="width: 100%"
    >
      <el-option
        v-for="u in options"
        :key="u.id"
        :label="labelOf(u)"
        :value="String(u.id)"
      />
    </el-select>
    <template #footer>
      <el-button @click="close">
        取消
      </el-button>
      <el-button
        type="primary"
        :disabled="!hasPicked"
        @click="confirm"
      >
        确定
      </el-button>
    </template>
  </el-dialog>
</template>

<script setup lang="ts">
import { ref, computed, watch } from 'vue'
import { userApi, type UserDTO } from '@/api/users'

const props = withDefaults(defineProps<{
  modelValue: string | string[] | null
  multiple?: boolean
  title?: string
  visible?: boolean
}>(), {
  multiple: false,
  visible: false,
})

const emit = defineEmits<{
  (e: 'update:modelValue', v: string | string[] | null): void
  (e: 'update:visible', v: boolean): void
  (e: 'confirm', v: string | string[]): void
}>()

const visible = computed(() => props.visible)
const options = ref<UserDTO[]>([])
const searching = ref(false)
const picked = ref<string | string[]>(props.multiple ? [] : '')

watch(() => props.modelValue, (v) => {
  picked.value = props.multiple
    ? (Array.isArray(v) ? v.slice() : (v ? [String(v)] : []))
    : (Array.isArray(v) ? (v[0] || '') : (v ? String(v) : ''))
}, { immediate: true })

const hasPicked = computed(() =>
  props.multiple ? (picked.value as string[]).length > 0 : !!(picked.value as string),
)

function labelOf(u: UserDTO): string {
  return u.nickname || u.realName || u.username || ('#' + u.id)
}

async function remoteSearch(keyword: string) {
  searching.value = true
  try {
    const r = await userApi.list({ keyword: keyword || undefined, pageNo: 1, pageSize: 20 })
    options.value = r.records || []
  } catch {
    options.value = []
  } finally {
    searching.value = false
  }
}

function onDialogVisible(v: boolean) {
  emit('update:visible', v)
}
function close() {
  emit('update:visible', false)
}
function confirm() {
  emit('update:modelValue', picked.value)
  emit('confirm', picked.value)
  emit('update:visible', false)
}
</script>
