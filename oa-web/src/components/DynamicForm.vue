<template>
  <el-form
    v-loading="!schema?.fields"
    :model="modelValue"
    label-width="110px"
  >
    <el-form-item
      v-for="f in schema?.fields || []"
      :key="f.key"
      :label="f.label || f.key"
      :required="!!f.required"
    >
      <el-input
        v-if="f.type === 'text' || !f.type"
        v-model="modelValue[f.key]"
        :placeholder="f.placeholder || ''"
        clearable
      />

      <el-input
        v-else-if="f.type === 'textarea'"
        v-model="modelValue[f.key]"
        type="textarea"
        :rows="3"
        :placeholder="f.placeholder || ''"
      />

      <el-input-number
        v-else-if="f.type === 'number'"
        v-model="modelValue[f.key]"
        :min="f.min"
        :max="f.max"
        :step="f.step ?? 1"
        :precision="f.precision"
        style="width:200px"
      />

      <el-select
        v-else-if="f.type === 'select'"
        v-model="modelValue[f.key]"
        :placeholder="f.placeholder || '请选择'"
        clearable
        style="width:240px"
      >
        <el-option
          v-for="opt in (f.options || [])"
          :key="opt.value"
          :label="opt.label"
          :value="opt.value"
        />
      </el-select>

      <el-radio-group
        v-else-if="f.type === 'radio'"
        v-model="modelValue[f.key]"
      >
        <el-radio
          v-for="opt in (f.options || [])"
          :key="opt.value"
          :value="opt.value"
        >
          {{ opt.label }}
        </el-radio>
      </el-radio-group>

      <el-checkbox
        v-else-if="f.type === 'checkbox'"
        v-model="modelValue[f.key]"
      >
        {{ f.placeholder || '' }}
      </el-checkbox>

      <el-date-picker
        v-else-if="f.type === 'date'"
        v-model="modelValue[f.key]"
        type="date"
        value-format="YYYY-MM-DD"
        style="width:200px"
      />

      <el-switch
        v-else-if="f.type === 'switch'"
        v-model="modelValue[f.key]"
      />

      <span
        v-else
        class="muted"
      >未知字段类型: {{ f.type }}</span>

      <div
        v-if="f.help"
        class="help"
      >
        {{ f.help }}
      </div>
    </el-form-item>
  </el-form>
</template>

<script setup lang="ts">
export interface FieldOption { label: string; value: any }
export interface FormField {
  key: string
  label: string
  type: 'text' | 'textarea' | 'number' | 'select' | 'radio' | 'checkbox' | 'date' | 'switch'
  required?: boolean
  placeholder?: string
  help?: string
  defaultValue?: any
  min?: number
  max?: number
  step?: number
  precision?: number
  options?: FieldOption[]
}
export interface FormSchemaObj { fields: FormField[] }

defineProps<{
  schema?: FormSchemaObj | null
  modelValue: Record<string, any>
}>()
defineEmits<{ (e: 'update:modelValue', v: Record<string, any>): void }>()
</script>

<style scoped lang="scss">
.muted { color: #94a3b8; font-size: 12px; }
.help  { color: #94a3b8; font-size: 12px; margin-top: 4px; }
</style>
