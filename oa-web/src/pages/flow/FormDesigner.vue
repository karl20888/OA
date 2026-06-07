<template>
  <div class="form-designer-page">
    <header class="page-header">
      <div>
        <h2 class="page-title">
          表单设计器
        </h2>
        <p class="page-subtitle">
          为流程 formKey 设计 JSON Schema 表单；保存后自动激活最新版本
        </p>
      </div>
      <div class="hd-actions">
        <el-button
          :icon="Back"
          plain
          @click="router.push('/flow/forms')"
        >
          返回列表
        </el-button>
        <el-button
          :icon="Refresh"
          plain
          @click="loadActive"
        >
          读取最新 active
        </el-button>
        <el-button
          type="primary"
          :icon="Document"
          :loading="saving"
          @click="save"
        >
          保存为新版本
        </el-button>
      </div>
    </header>

    <div class="oa-card meta">
      <el-form inline>
        <el-form-item label="表单标识 *">
          <el-input
            v-model="formKey"
            placeholder="表单唯一标识，如 leave_v1"
            style="width:240px"
          />
        </el-form-item>
        <el-form-item label="备注">
          <el-input
            v-model="remark"
            placeholder="可选"
            style="width:240px"
          />
        </el-form-item>
        <el-form-item>
          <el-tag
            v-if="activeVer"
            type="success"
          >
            当前最新 v{{ activeVer }}
          </el-tag>
          <el-tag
            v-else
            type="info"
          >
            尚未保存
          </el-tag>
        </el-form-item>
      </el-form>
    </div>

    <div class="grid">
      <!-- 左：字段列表 + 添加 -->
      <div class="oa-card panel">
        <div class="panel-title">
          字段列表
        </div>
        <el-button-group style="margin-bottom:8px">
          <el-button
            size="small"
            @click="addField('text')"
          >
            文本
          </el-button>
          <el-button
            size="small"
            @click="addField('textarea')"
          >
            多行
          </el-button>
          <el-button
            size="small"
            @click="addField('number')"
          >
            数字
          </el-button>
          <el-button
            size="small"
            @click="addField('select')"
          >
            下拉
          </el-button>
        </el-button-group>
        <el-button-group style="margin-bottom:8px">
          <el-button
            size="small"
            @click="addField('radio')"
          >
            单选
          </el-button>
          <el-button
            size="small"
            @click="addField('checkbox')"
          >
            勾选
          </el-button>
          <el-button
            size="small"
            @click="addField('date')"
          >
            日期
          </el-button>
          <el-button
            size="small"
            @click="addField('switch')"
          >
            开关
          </el-button>
        </el-button-group>

        <ul class="field-list">
          <li
            v-for="(f, i) in schema.fields"
            :key="f.key + i"
            :class="{ active: i === selectedIdx }"
            @click="selectedIdx = i"
          >
            <div class="fl-top">
              <span
                class="fl-label"
                :title="f.label || f.key"
              >{{ f.label || f.key }}</span>
              <code class="fl-key">{{ f.key }}</code>
            </div>
            <div class="fl-meta">
              <el-tag
                size="small"
                type="info"
                effect="plain"
              >
                {{ f.type }}
              </el-tag>
              <el-tag
                v-if="f.required"
                size="small"
                type="danger"
                effect="plain"
              >
                必填
              </el-tag>
              <span class="spacer" />
              <div class="fl-actions">
                <el-button
                  size="small"
                  link
                  :icon="ArrowUp"
                  :disabled="i === 0"
                  @click.stop="move(i, -1)"
                />
                <el-button
                  size="small"
                  link
                  :icon="ArrowDown"
                  :disabled="i === schema.fields.length - 1"
                  @click.stop="move(i, 1)"
                />
                <el-button
                  size="small"
                  link
                  type="danger"
                  :icon="Delete"
                  @click.stop="remove(i)"
                />
              </div>
            </div>
          </li>
          <li
            v-if="!schema.fields.length"
            class="empty"
          >
            从上方按钮添加字段
          </li>
        </ul>
      </div>

      <!-- 中：实时预览 -->
      <div class="oa-card panel">
        <div class="panel-title">
          表单预览
        </div>
        <DynamicForm
          v-if="schema.fields.length"
          v-model="previewValue"
          :schema="schema"
        />
        <el-empty
          v-else
          :image-size="70"
          description="左侧添加字段后，这里实时预览最终表单"
        />

        <div class="preview-foot">
          <el-link
            type="primary"
            :underline="false"
            @click="showJson = !showJson"
          >
            {{ showJson ? '隐藏' : '查看' }} JSON Schema（保存的内容）
          </el-link>
        </div>
        <pre
          v-if="showJson"
          class="schema-json"
        >{{ JSON.stringify(schema, null, 2) }}</pre>
      </div>

      <!-- 右：当前选中字段属性 -->
      <div class="oa-card panel">
        <div class="panel-title">
          字段属性
        </div>
        <template v-if="current">
          <el-form
            size="small"
            label-position="top"
          >
            <el-form-item label="字段 key *">
              <el-input v-model="current.key" />
            </el-form-item>
            <el-form-item label="标签">
              <el-input v-model="current.label" />
            </el-form-item>
            <el-form-item label="类型">
              <el-select
                v-model="current.type"
                style="width:100%"
                @change="onTypeChange"
              >
                <el-option
                  label="文本"
                  value="text"
                />
                <el-option
                  label="多行"
                  value="textarea"
                />
                <el-option
                  label="数字"
                  value="number"
                />
                <el-option
                  label="下拉"
                  value="select"
                />
                <el-option
                  label="单选"
                  value="radio"
                />
                <el-option
                  label="勾选"
                  value="checkbox"
                />
                <el-option
                  label="日期"
                  value="date"
                />
                <el-option
                  label="开关"
                  value="switch"
                />
              </el-select>
            </el-form-item>
            <el-form-item label="必填">
              <el-switch v-model="current.required" />
            </el-form-item>
            <el-form-item label="占位提示 / 说明">
              <el-input v-model="current.placeholder" />
            </el-form-item>
            <el-form-item label="帮助文本">
              <el-input v-model="current.help" />
            </el-form-item>
            <template v-if="['number'].includes(current.type)">
              <el-form-item label="最小值">
                <el-input-number v-model="current.min" />
              </el-form-item>
              <el-form-item label="最大值">
                <el-input-number v-model="current.max" />
              </el-form-item>
              <el-form-item label="步长">
                <el-input-number
                  v-model="current.step"
                  :min="0.001"
                  :step="0.5"
                />
              </el-form-item>
            </template>
            <template v-if="['select','radio'].includes(current.type)">
              <el-form-item label="选项 (label,value)">
                <el-input
                  v-model="optionsText"
                  type="textarea"
                  :rows="5"
                  placeholder="一行一个，格式 label,value 或仅 value"
                  @change="syncOptions"
                />
              </el-form-item>
            </template>
          </el-form>
        </template>
        <el-empty
          v-else
          :image-size="80"
          description="单击左侧字段开始编辑"
        />
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, ref, reactive, onMounted, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { Refresh, Document, Delete, ArrowUp, ArrowDown, Back } from '@element-plus/icons-vue'
import { ElMessage } from 'element-plus'
import DynamicForm, { type FormField, type FormSchemaObj } from '@/components/DynamicForm.vue'
import { formSchemaApi } from '@/api/flow'

const route  = useRoute()
const router = useRouter()

const formKey   = ref('leave_v1')
const remark    = ref('')
const activeVer = ref<number | null>(null)
const saving    = ref(false)

const schema = reactive<FormSchemaObj>({ fields: [] })
const previewValue = ref<Record<string, any>>({})
const selectedIdx  = ref<number>(-1)
const current = computed<FormField | null>(() => schema.fields[selectedIdx.value] || null)
const optionsText = ref('')
const showJson = ref(false)

watch(current, (v) => {
  if (!v) { optionsText.value = ''; return }
  optionsText.value = (v.options || []).map(o => `${o.label},${o.value}`).join('\n')
})

function syncOptions() {
  if (!current.value) return
  current.value.options = optionsText.value
    .split('\n').map(s => s.trim()).filter(Boolean)
    .map(line => {
      const [l, v] = line.split(',').map(s => s.trim())
      return { label: l || v, value: v ?? l }
    })
}

/** 生成一个不与现有字段冲突的默认 key（删字段后再加也不会撞车）。 */
function nextKey(): string {
  const used = new Set(schema.fields.map(f => f.key))
  let n = schema.fields.length + 1
  while (used.has(`field${n}`)) n++
  return `field${n}`
}

/** 切换字段类型：下拉/单选缺选项时补默认值，并刷新右侧选项编辑框。 */
function onTypeChange(type: FormField['type']) {
  const f = current.value
  if (!f) return
  if (['select', 'radio'].includes(type) && !(f.options && f.options.length)) {
    f.options = [{ label: '选项A', value: 'A' }, { label: '选项B', value: 'B' }]
  }
  optionsText.value = (f.options || []).map(o => `${o.label},${o.value}`).join('\n')
}

function addField(type: FormField['type']) {
  const idx = schema.fields.length + 1
  schema.fields.push({
    key: nextKey(),
    label: `字段 ${idx}`,
    type,
    required: false,
    options: ['select','radio'].includes(type) ? [{ label: '选项A', value: 'A' }, { label: '选项B', value: 'B' }] : undefined,
  })
  selectedIdx.value = schema.fields.length - 1
}
function remove(i: number) {
  schema.fields.splice(i, 1)
  // 同步修正选中项，避免属性面板指向错字段或越界
  if (selectedIdx.value === i) selectedIdx.value = Math.min(i, schema.fields.length - 1)
  else if (selectedIdx.value > i) selectedIdx.value -= 1
}
function move(i: number, delta: number) {
  const j = i + delta
  if (j < 0 || j >= schema.fields.length) return
  const tmp = schema.fields[i]
  schema.fields[i] = schema.fields[j]
  schema.fields[j] = tmp
  if (selectedIdx.value === i) selectedIdx.value = j
  else if (selectedIdx.value === j) selectedIdx.value = i
}

async function loadActive() {
  if (!formKey.value) { ElMessage.error('formKey 必填'); return }
  try {
    const row = await formSchemaApi.active(formKey.value, { silent: true })
    const parsed: FormSchemaObj = JSON.parse(row.schemaJson)
    schema.fields = parsed.fields || []
    selectedIdx.value = -1
    previewValue.value = {}
    activeVer.value = row.verNo
    remark.value = row.remark || ''
    ElMessage.success(`已加载 v${row.verNo}`)
  } catch {
    ElMessage.info('该 formKey 暂无 active 版本，可重新设计后保存')
    activeVer.value = null
  }
}

/** 保存前校验字段 key：非空、合法标识符、无重复，至少一个字段。 */
function validateSchema(): string | null {
  if (!schema.fields.length) return '请至少添加一个字段'
  const seen = new Set<string>()
  for (const f of schema.fields) {
    const k = (f.key || '').trim()
    if (!k) return `字段「${f.label || '未命名'}」的 key 不能为空`
    if (!/^[A-Za-z_]\w*$/.test(k)) return `字段 key「${k}」非法：须以字母或下划线开头，且仅含字母/数字/下划线`
    if (seen.has(k)) return `字段 key 重复：${k}`
    seen.add(k)
  }
  return null
}

async function save() {
  if (!formKey.value) { ElMessage.error('formKey 必填'); return }
  const err = validateSchema()
  if (err) { ElMessage.error(err); return }
  saving.value = true
  try {
    const id = await formSchemaApi.create(
      formKey.value,
      JSON.stringify(schema),
      remark.value || undefined,
    )
    ElMessage.success(`已保存（新记录 id=${id}）`)
    await loadActive()
  } finally { saving.value = false }
}

onMounted(() => {
  // 从列表带 formKey 进入 → 直接加载该表单的 active 版本
  const qk = route.query.formKey
  if (typeof qk === 'string' && qk) {
    formKey.value = qk
    loadActive()
    return
  }
  // 否则填一个 leave 示例，便于上手
  schema.fields = [
    { key: 'days', label: '请假天数', type: 'number', required: true, min: 0.5, step: 0.5 },
    { key: 'reason', label: '请假原因', type: 'textarea', required: true, placeholder: '请简述请假原因' },
  ]
})
</script>

<style scoped lang="scss">
@use '@/styles/variables.scss' as *;

.form-designer-page { display: flex; flex-direction: column; gap: $sp-4; }
.page-header { display: flex; justify-content: space-between; align-items: center; }
.hd-actions { display: flex; gap: $sp-2; }
.meta { padding: $sp-3 $sp-5; }

.grid { display: grid; grid-template-columns: 280px 1fr 320px; gap: $sp-3; min-height: 580px; }
.panel { padding: $sp-4; }
.panel-title { font-weight: 600; margin-bottom: $sp-3; padding-bottom: $sp-2; border-bottom: 1px dashed $border-light; }

.field-list { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: $sp-2;
  li {
    display: flex; flex-direction: column; gap: 4px;
    padding: $sp-2 $sp-3; border-radius: 6px; cursor: pointer;
    border: 1px solid $border-light;
    &:hover { background: var(--bg-hover); }
    &.active { background: color-mix(in srgb, var(--brand-primary) 12%, transparent); border-color: var(--brand-primary); }
    .fl-top { display: flex; align-items: baseline; gap: $sp-2; min-width: 0; }
    .fl-label { flex: 1; min-width: 0; font-weight: 500;
      white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
    .fl-key { flex: none; font-size: 11px; color: $text-tertiary; font-family: monospace; }
    .fl-meta { display: flex; align-items: center; gap: $sp-1; }
    .fl-meta .spacer { flex: 1; }
    .fl-actions { display: flex; gap: 0; }
    &.empty { display: block; color: $text-tertiary; font-size: $fs-sm; cursor: default; padding: $sp-4; text-align: center; border-color: transparent; }
  }
}
.preview-foot { margin-top: $sp-4; padding-top: $sp-3; border-top: 1px dashed $border-light; }
.schema-json { margin-top: $sp-2; padding: $sp-3; background: var(--bg-hover); color: var(--text-secondary); font-size: 12px; border: 1px solid $border-light; border-radius: 6px; overflow:auto; max-height: 240px; }
</style>
