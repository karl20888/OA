<template>
  <el-dialog
    :model-value="modelValue"
    title="系统初始化向导"
    width="600px"
    destroy-on-close
    @update:model-value="$emit('update:modelValue', $event)"
  >
    <el-steps
      :active="step"
      finish-status="success"
      align-center
      class="wizard-steps"
    >
      <el-step title="品牌形象" />
      <el-step title="办公规则" />
      <el-step title="区域语言" />
      <el-step title="确认" />
    </el-steps>

    <div
      v-loading="loading"
      class="wizard-body"
    >
      <!-- Step 1 品牌形象 -->
      <el-form
        v-show="step === 0"
        label-width="100px"
      >
        <el-form-item label="系统名称">
          <el-input
            v-model="form.appName"
            placeholder="如 天行 OA"
          />
        </el-form-item>
        <el-form-item label="企业 Logo">
          <ImageUpload
            v-model="form.logo"
            shape="square"
          />
        </el-form-item>
        <el-form-item label="版权信息">
          <el-input
            v-model="form.copyright"
            placeholder="如 © 2026 天行集团"
          />
        </el-form-item>
        <el-form-item label="登录页背景">
          <ImageUpload
            v-model="form.loginBg"
            shape="wide"
          />
        </el-form-item>
      </el-form>

      <!-- Step 2 办公规则 -->
      <el-form
        v-show="step === 1"
        label-width="100px"
      >
        <el-form-item label="办公时间">
          <el-time-picker
            is-range
            format="HH:mm"
            value-format="HH:mm"
            range-separator="—"
            start-placeholder="上班"
            end-placeholder="下班"
            :model-value="parseTimeRange(form.officeTime)"
            @update:model-value="(v: any) => (form.officeTime = joinTimeRange(v))"
          />
        </el-form-item>
        <el-form-item label="时区">
          <el-select
            v-model="form.timezone"
            filterable
            allow-create
            default-first-option
            placeholder="如 Asia/Shanghai"
            style="width: 100%"
          >
            <el-option
              v-for="t in TIMEZONE_OPTIONS"
              :key="t.value"
              :label="t.label"
              :value="t.value"
            />
          </el-select>
        </el-form-item>
      </el-form>

      <!-- Step 3 区域语言 -->
      <el-form
        v-show="step === 2"
        label-width="100px"
      >
        <el-form-item label="语言包">
          <el-input
            v-model="form.locales"
            placeholder="如 zh-CN,en"
          />
        </el-form-item>
      </el-form>

      <!-- Step 4 确认 -->
      <div v-show="step === 3">
        <el-descriptions
          :column="1"
          border
        >
          <el-descriptions-item label="系统名称">
            {{ form.appName || '—' }}
          </el-descriptions-item>
          <el-descriptions-item label="企业 Logo">
            {{ form.logo || '内置图标' }}
          </el-descriptions-item>
          <el-descriptions-item label="版权信息">
            {{ form.copyright || '—' }}
          </el-descriptions-item>
          <el-descriptions-item label="登录页背景">
            {{ form.loginBg || '默认极光' }}
          </el-descriptions-item>
          <el-descriptions-item label="办公时间">
            {{ form.officeTime || '—' }}
          </el-descriptions-item>
          <el-descriptions-item label="时区">
            {{ form.timezone || '—' }}
          </el-descriptions-item>
          <el-descriptions-item label="语言包">
            {{ form.locales || '—' }}
          </el-descriptions-item>
        </el-descriptions>
      </div>
    </div>

    <template #footer>
      <el-button @click="$emit('update:modelValue', false)">
        取消
      </el-button>
      <el-button
        v-if="step > 0"
        @click="step--"
      >
        上一步
      </el-button>
      <el-button
        v-if="step < 3"
        type="primary"
        @click="step++"
      >
        下一步
      </el-button>
      <el-button
        v-else
        type="primary"
        :loading="saving"
        @click="save"
      >
        一键保存并应用
      </el-button>
    </template>
  </el-dialog>
</template>

<script setup lang="ts">
import { reactive, ref, watch } from 'vue'
import { ElMessage } from 'element-plus'
import { systemApi } from '@/api/system'
import { useAppStore } from '@/stores/app'
import ImageUpload from '@/components/common/ImageUpload.vue'
import { TIMEZONE_OPTIONS, parseTimeRange, joinTimeRange } from '@/config/settingsSchema'

const props = defineProps<{ modelValue: boolean }>()
const emit = defineEmits<{
  (e: 'update:modelValue', v: boolean): void
  (e: 'saved'): void
}>()

const app = useAppStore()
const step = ref(0)
const loading = ref(false)
const saving = ref(false)
const form = reactive({
  appName: '',
  logo: '',
  copyright: '',
  loginBg: '',
  officeTime: '',
  timezone: '',
  locales: '',
})

// 打开时拉当前品牌参数预填，方便在现状基础上微调。
watch(
  () => props.modelValue,
  async (open) => {
    if (!open) return
    step.value = 0
    loading.value = true
    try {
      const b = await systemApi.getBranding()
      form.appName = b?.['sys.app.name'] || ''
      form.logo = b?.['sys.brand.logo'] || ''
      form.copyright = b?.['sys.brand.copyright'] || ''
      form.loginBg = b?.['sys.brand.loginBg'] || ''
      form.officeTime = b?.['sys.office.time'] || ''
      form.timezone = b?.['sys.office.timezone'] || ''
      form.locales = b?.['sys.i18n.locales'] || ''
    } finally {
      loading.value = false
    }
  },
)

async function save() {
  saving.value = true
  try {
    await systemApi.batchConfigs([
      { configKey: 'sys.app.name', configValue: form.appName },
      { configKey: 'sys.brand.logo', configValue: form.logo },
      { configKey: 'sys.brand.copyright', configValue: form.copyright },
      { configKey: 'sys.brand.loginBg', configValue: form.loginBg },
      { configKey: 'sys.office.time', configValue: form.officeTime },
      { configKey: 'sys.office.timezone', configValue: form.timezone },
      { configKey: 'sys.i18n.locales', configValue: form.locales },
    ])
    // 即时刷新全局品牌：左上角系统名/标题立刻同步
    try {
      app.setBranding(await systemApi.getBranding())
    } catch {
      /* 忽略刷新失败 */
    }
    ElMessage.success('初始化配置已保存并应用')
    emit('saved')
    emit('update:modelValue', false)
  } finally {
    saving.value = false
  }
}
</script>

<style scoped lang="scss">
.wizard-steps { margin-bottom: 28px; }
.wizard-body { min-height: 220px; }
</style>
