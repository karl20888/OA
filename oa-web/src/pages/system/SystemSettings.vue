<template>
  <div class="settings-page">
    <header class="page-header">
      <div class="ph-text">
        <h2 class="page-title">
          系统设置
        </h2>
        <p class="page-subtitle">
          日常配置 · 系统名 / Logo / 办公时段 / 安全策略 / 语言 —— 改完点右下角统一保存
        </p>
      </div>
      <el-button
        :icon="MagicStick"
        @click="wizardOpen = true"
      >
        初始化向导
      </el-button>
    </header>

    <div class="settings-body">
      <!-- 左侧锚点 -->
      <nav class="anchor">
        <a
          v-for="g in SETTINGS_SCHEMA"
          :key="g.key"
          :class="{ on: activeGroup === g.key }"
          @click="scrollTo(g.key)"
        >
          <el-icon><component :is="g.icon" /></el-icon>
          <span>{{ g.title }}</span>
        </a>
      </nav>

      <!-- 右侧分组卡片 -->
      <div
        v-loading="loading"
        class="cards"
      >
        <section
          v-for="g in SETTINGS_SCHEMA"
          :id="`grp-${g.key}`"
          :key="g.key"
          class="oa-card group"
        >
          <div class="group-head">
            <el-icon><component :is="g.icon" /></el-icon>
            <b>{{ g.title }}</b>
            <small v-if="g.desc">{{ g.desc }}</small>
          </div>
          <div class="group-body">
            <div
              v-for="f in g.fields"
              :key="f.key"
              class="field"
            >
              <div class="field-label">
                <b>{{ f.label }}</b>
                <span v-if="f.desc">{{ f.desc }}</span>
              </div>
              <div class="field-control">
                <el-input
                  v-if="f.control === 'text'"
                  v-model="values[f.key]"
                  :placeholder="f.default"
                  style="width: 260px"
                />
                <el-input-number
                  v-else-if="f.control === 'number'"
                  :model-value="Number(values[f.key] || f.default)"
                  :min="f.min ?? 0"
                  :max="f.max ?? 9999"
                  @update:model-value="(v: any) => (values[f.key] = String(v ?? ''))"
                />
                <el-switch
                  v-else-if="f.control === 'switch'"
                  v-model="values[f.key]"
                  active-value="1"
                  inactive-value="0"
                />
                <ImageUpload
                  v-else-if="f.control === 'image'"
                  v-model="values[f.key]"
                  :shape="f.imageShape || 'square'"
                />
                <el-time-picker
                  v-else-if="f.control === 'timerange'"
                  is-range
                  format="HH:mm"
                  value-format="HH:mm"
                  range-separator="—"
                  start-placeholder="上班"
                  end-placeholder="下班"
                  :model-value="parseTimeRange(values[f.key] || f.default)"
                  @update:model-value="(v: any) => (values[f.key] = joinTimeRange(v))"
                />
                <el-select
                  v-else-if="f.control === 'timezone'"
                  v-model="values[f.key]"
                  filterable
                  allow-create
                  default-first-option
                  style="width: 280px"
                >
                  <el-option
                    v-for="t in TIMEZONE_OPTIONS"
                    :key="t.value"
                    :label="t.label"
                    :value="t.value"
                  />
                </el-select>
                <el-select
                  v-else-if="f.control === 'locales'"
                  multiple
                  collapse-tags
                  collapse-tags-tooltip
                  :model-value="splitCsv(values[f.key] || f.default)"
                  style="width: 280px"
                  @update:model-value="(v: any) => (values[f.key] = (v || []).join(','))"
                >
                  <el-option
                    v-for="l in LOCALE_OPTIONS"
                    :key="l.value"
                    :label="l.label"
                    :value="l.value"
                  />
                </el-select>
              </div>
            </div>
          </div>
        </section>
      </div>
    </div>

    <!-- 底部统一保存条 -->
    <div class="save-bar">
      <el-button
        :disabled="saving"
        @click="load"
      >
        重置
      </el-button>
      <el-button
        type="primary"
        :loading="saving"
        @click="save"
      >
        保存设置
      </el-button>
    </div>

    <!-- 初始化向导（从系统参数页迁入）：一键配置品牌 / 办公 / 区域，保存后刷新本页 -->
    <InitWizard
      v-model="wizardOpen"
      @saved="load"
    />
  </div>
</template>

<script setup lang="ts">
import { reactive, ref, onMounted, onBeforeUnmount, nextTick } from 'vue'
import { ElMessage } from 'element-plus'
import { MagicStick } from '@element-plus/icons-vue'
import { systemApi } from '@/api/system'
import { useAppStore } from '@/stores/app'
import ImageUpload from '@/components/common/ImageUpload.vue'
import InitWizard from '@/components/system/InitWizard.vue'
import {
  SETTINGS_SCHEMA, TIMEZONE_OPTIONS, LOCALE_OPTIONS,
  parseTimeRange, joinTimeRange, splitCsv, allSettingKeys,
} from '@/config/settingsSchema'

const app = useAppStore()
const values = reactive<Record<string, string>>({})
const loading = ref(false)
const saving = ref(false)
const wizardOpen = ref(false)
const activeGroup = ref(SETTINGS_SCHEMA[0]?.key || '')

/** 从后端拉全量参数，按 schema key 回填（键存在用其值——含空串，否则用默认值）。 */
async function load() {
  loading.value = true
  try {
    const rows = await systemApi.listConfigs()
    const map: Record<string, string> = {}
    rows.forEach((r) => (map[r.configKey] = r.configValue ?? ''))
    SETTINGS_SCHEMA.forEach((g) =>
      g.fields.forEach((f) => {
        values[f.key] = f.key in map ? map[f.key] : f.default
      }),
    )
  } finally {
    loading.value = false
  }
}

/** 收集 schema 全部键值一次性批量保存，再刷新全局品牌（系统名/Logo 立即生效）。 */
async function save() {
  saving.value = true
  try {
    const items = allSettingKeys().map((k) => ({ configKey: k, configValue: values[k] ?? '' }))
    await systemApi.batchConfigs(items)
    try {
      app.setBranding(await systemApi.getBranding())
    } catch {
      /* 刷新品牌失败不影响保存结果 */
    }
    ElMessage.success('设置已保存并生效')
  } finally {
    saving.value = false
  }
}

function scrollTo(key: string) {
  activeGroup.value = key
  document.getElementById(`grp-${key}`)?.scrollIntoView({ behavior: 'smooth', block: 'start' })
}

// 滚动时高亮当前分组（best-effort；点击始终可跳）。
let io: IntersectionObserver | undefined
onMounted(async () => {
  await load()
  await nextTick()
  io = new IntersectionObserver(
    (entries) => {
      const vis = entries
        .filter((e) => e.isIntersecting)
        .sort((a, b) => b.intersectionRatio - a.intersectionRatio)
      if (vis[0]) activeGroup.value = (vis[0].target as HTMLElement).id.replace('grp-', '')
    },
    { rootMargin: '-10% 0px -70% 0px', threshold: [0, 0.25, 0.5, 1] },
  )
  SETTINGS_SCHEMA.forEach((g) => {
    const el = document.getElementById(`grp-${g.key}`)
    if (el) io!.observe(el)
  })
})
onBeforeUnmount(() => io?.disconnect())
</script>

<style scoped lang="scss">
@use '@/styles/variables.scss' as *;

.settings-page { display: flex; flex-direction: column; gap: $sp-4; }
.page-header { display: flex; justify-content: space-between; align-items: flex-start; gap: $sp-4; }
.settings-body { display: flex; gap: $sp-5; align-items: flex-start; }

.anchor {
  position: sticky; top: $sp-2;
  width: 150px; flex: none;
  display: flex; flex-direction: column; gap: 2px;
  a {
    display: flex; align-items: center; gap: 8px;
    padding: 9px 14px; border-radius: $radius-md;
    color: $text-secondary; font-size: $fs-sm; cursor: pointer;
    border-left: 2px solid transparent;
    transition: all $dur-fast $ease;
    &:hover { background: $bg-hover; color: $text-primary; }
    &.on { background: $bg-active; color: var(--brand-primary); font-weight: 600; border-left-color: var(--brand-primary); }
  }
}

.cards { flex: 1; min-width: 0; display: flex; flex-direction: column; gap: $sp-4; }
.group { padding: 0; }
.group-head {
  display: flex; align-items: center; gap: 7px;
  padding: $sp-3 $sp-5; border-bottom: 1px solid $border-light;
  font-weight: 600;
  small { font-weight: 400; color: $text-tertiary; font-size: $fs-xs; margin-left: 4px; }
}
.group-body { padding: $sp-2 $sp-5; }
.field {
  display: flex; align-items: center; justify-content: space-between; gap: $sp-6;
  padding: $sp-3 0; border-bottom: 1px dashed $border-light;
  &:last-child { border-bottom: none; }
}
.field-label {
  b { font-weight: 600; font-size: $fs-sm; }
  span { display: block; color: $text-tertiary; font-size: $fs-xs; margin-top: 2px; }
}
.field-control { flex: none; }

.save-bar {
  position: sticky; bottom: 0; z-index: 5;
  display: flex; justify-content: flex-end; gap: $sp-3;
  padding: $sp-3 $sp-5; margin: 0 (-$sp-1);
  background: $bg-card; border-top: 1px solid $border-light;
  box-shadow: 0 -2px 8px rgba(20, 40, 80, 0.04);
}
</style>
