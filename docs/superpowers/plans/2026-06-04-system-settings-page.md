# 【系统设置】友好配置页 实现计划

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 把「系统管理 → 系统参数」中已有的 13 个键值配置，整理成一个面向普通管理员的友好【系统设置】页（参照 QQ 音乐 / 网易云设置页：单页滚动 + 分组卡片），全程不露参数键，开关用拨动开关，Logo/背景用图片上传，办公时间用时段选择器，并同步升级初始化向导。

**Architecture:** 前端 schema 驱动渲染（一份常量编排"分组→控件"）；图片上传走现有鉴权 `/files`（bizType=branding），后端新增**一条公开只读端点** `GET /files/branding/:id` 内联返回图片，供公开登录页 `<img>` 直接取；保存走现有 `batchConfigs`。旧 Configs.vue 保留为「系统参数（高级）」。

**Tech Stack:** Rust(axum 0.7 + sqlx) · Vue 3 + Vite + Element Plus + Pinia + TS · bash smoke。

**分支：** `feat/system-settings`（设计文档已提交其上）。所有任务在此分支提交。

---

## 文件结构

**新增：**
- `oa-web/src/config/settingsSchema.ts` — 设置项 schema（分组/控件映射）+ 时段/CSV 转换 helper，设置页与向导共用。
- `oa-web/src/components/common/ImageUpload.vue` — 单图上传 + 预览 + 清除组件。
- `oa-web/src/pages/system/SystemSettings.vue` — 【系统设置】页面（布局 B）。

**修改：**
- `oa-server/crates/oa-file/src/lib.rs` — +1 公开路由 `/branding/:id` +1 handler `view_branding`。
- `oa-web/src/pages/system/Configs.vue` — 页内标题改「系统参数（高级）」。
- `oa-web/src/router/index.ts` — +1 路由 `system/settings`；configs 标题改「系统参数（高级）」。
- `oa-web/src/config/menu.ts` — 「系统管理」children 顶部插「系统设置」；configs 标题改「系统参数（高级）」。
- `oa-web/src/components/AppSidebar.vue` — logo-area：有 `sys.brand.logo` 则显示图片，否则保持 Cpu 图标。
- `oa-web/src/pages/login/index.vue` — 登录页：有 logo 显示图片；有 loginBg 用作背景。
- `oa-web/src/components/system/InitWizard.vue` — Logo/背景→ImageUpload；办公时间→时段选择器；时区→下拉。
- `scripts/oa-dev.sh` + `README.md` — smoke 断言 + 计数同步。

---

## Task 1: 后端公开品牌图片端点（oa-file）

**Files:**
- Modify: `oa-server/crates/oa-file/src/lib.rs`（路由 `attachment_router` ~110-120 行；handler 紧随 `download` 之后 ~307 行）

- [ ] **Step 1: 在 `attachment_router` 增加公开路由**

在 [oa-file/src/lib.rs](../../../oa-server/crates/oa-file/src/lib.rs) 的 `attachment_router` 中，于 `.route("/:id/download", get(download))` 之后加一行：

```rust
        .route("/:id/download", get(download))
        // 公开只读：品牌图片（Logo/登录背景）内联返回，供公开登录页 <img> 直接取（无 token）。
        // 与 /:id 不冲突：matchit 静态段 "branding" 优先于参数段 :id。
        .route("/branding/:id", get(view_branding))
```

- [ ] **Step 2: 在 `download` handler 之后新增 `view_branding` handler**

在 `download` 函数（以 `}` 结束、约 307 行）之后插入：

```rust
/// 公开只读：仅服务 `biz_type='branding'` 且为图片的附件，**内联**返回（不强制下载、无需登录），
/// 供登录页 / 侧边栏 `<img>` 与 CSS 背景直接取。三重安全闸：
/// ① 限定 `biz_type='branding'`（非品牌附件一律 NotFound，杜绝越权读公文/用印件）；
/// ② 仅放行 `mime` 为 `image/*`；③ 不回 Content-Disposition（仅图片字节 + 缓存）。
async fn view_branding(State(st): State<FileState>, Path(id): Path<i64>) -> AppResult<Response> {
    let row = sqlx::query_as::<_, AttachmentRow>(&format!(
        "SELECT {ATTACH_COLS} FROM sys_attachment WHERE id = ? AND biz_type = 'branding'"
    ))
    .bind(id)
    .fetch_optional(&st.pool)
    .await?
    .ok_or_else(|| AppError::NotFound("品牌图片不存在".into()))?;

    let mime = row.mime.clone().unwrap_or_default();
    if !mime.starts_with("image/") {
        return Err(AppError::NotFound("品牌图片不存在".into()));
    }
    let bytes = st.store.get(&row.storage_key).await?;
    Response::builder()
        .header(header::CONTENT_TYPE, mime)
        .header(header::CACHE_CONTROL, "public, max-age=86400")
        .body(Body::from(bytes))
        .map_err(|e| AppError::Internal(format!("构造图片响应失败: {e}")))
}
```

无需新 import（`State`/`Path`/`get`/`header`/`Body`/`Response`/`AppError`/`AppResult`/`AttachmentRow`/`ATTACH_COLS` 均已在文件内）。

- [ ] **Step 3: 格式化**

Run: `cd /home/karl/Working/TianXing/OA/oa-server && cargo fmt`
Expected: 无输出，退出码 0。

- [ ] **Step 4: 编译验证**

Run: `cd /home/karl/Working/TianXing/OA/oa-server && cargo build --bin oa-server 2>&1 | tail -5`
Expected: `Finished` 无 error（首次会编译较久）。若 matchit 在启动期 panic「conflict」（极少），把路由路径改为 `/public-image/:id` 并同步前端 URL 前缀后重试。

- [ ] **Step 5: 提交**

```bash
cd /home/karl/Working/TianXing/OA
git add oa-server/crates/oa-file/src/lib.rs
git commit -m "feat(file): 公开品牌图片只读端点 GET /files/branding/:id（仅 branding+image，内联）"
```

---

## Task 2: 单图上传组件 ImageUpload.vue

**Files:**
- Create: `oa-web/src/components/common/ImageUpload.vue`

- [ ] **Step 1: 创建组件**

写入 [oa-web/src/components/common/ImageUpload.vue](../../../oa-web/src/components/common/ImageUpload.vue)：

```vue
<script setup lang="ts">
import { computed } from 'vue'
import { ElMessage } from 'element-plus'
import { Plus } from '@element-plus/icons-vue'
import { fileApi } from '@/api/file'

// 单张图片上传 + 预览 + 清除（系统设置 / 初始化向导共用）。
// 上传走通用 /files（bizType=branding，需 file.upload）；存公开 URL /api/v1/files/branding/{id}，
// 由后端公开端点内联返回，登录页（无 token）也能直接 <img> 显示。
const props = withDefaults(
  defineProps<{
    modelValue: string
    shape?: 'square' | 'wide'
    maxKb?: number
  }>(),
  { shape: 'square', maxKb: 1024 },
)
const emit = defineEmits<{ (e: 'update:modelValue', v: string): void }>()

const hasImg = computed(() => !!props.modelValue)

async function customUpload(opt: any) {
  const file: File = opt.file
  if (!file.type.startsWith('image/')) {
    ElMessage.error('请选择图片文件')
    return
  }
  if (file.size > props.maxKb * 1024) {
    ElMessage.error(`图片不能超过 ${props.maxKb} KB，请压缩后再传`)
    return
  }
  try {
    const res = await fileApi.upload(file, 'branding')
    emit('update:modelValue', `/api/v1/files/branding/${res.id}`)
    ElMessage.success('上传成功')
    opt.onSuccess?.(res)
  } catch (e: any) {
    opt.onError?.(e)
  }
}

function clear() {
  emit('update:modelValue', '')
}
</script>

<template>
  <div
    class="image-upload"
    :class="shape"
  >
    <div
      class="preview"
      :class="{ empty: !hasImg }"
    >
      <img
        v-if="hasImg"
        :src="modelValue"
        alt="预览"
      >
      <span
        v-else
        class="ph"
      >未设置</span>
    </div>
    <div class="ops">
      <el-upload
        :http-request="customUpload"
        :show-file-list="false"
        accept="image/*"
      >
        <el-button
          size="small"
          :icon="Plus"
        >
          {{ hasImg ? '更换图片' : '上传图片' }}
        </el-button>
      </el-upload>
      <el-button
        v-if="hasImg"
        size="small"
        text
        type="danger"
        @click="clear"
      >
        清除
      </el-button>
    </div>
  </div>
</template>

<style scoped lang="scss">
.image-upload { display: flex; align-items: center; gap: 12px; }
.preview {
  border: 1px solid var(--el-border-color, #dcdfe6);
  border-radius: 8px; overflow: hidden;
  display: grid; place-items: center;
  background: var(--el-fill-color-light, #fafbfc); flex: none;
  img { width: 100%; height: 100%; object-fit: cover; display: block; }
  .ph { color: #b6bcc4; font-size: 12px; }
}
.image-upload.square .preview { width: 64px; height: 64px; }
.image-upload.wide .preview { width: 160px; height: 64px; }
.ops { display: flex; flex-direction: column; gap: 6px; align-items: flex-start; }
</style>
```

- [ ] **Step 2: 类型检查**

Run: `cd /home/karl/Working/TianXing/OA/oa-web && pnpm exec vue-tsc --noEmit 2>&1 | tail -5`
Expected: 无 error（无输出即通过）。

- [ ] **Step 3: 提交**

```bash
cd /home/karl/Working/TianXing/OA
git add oa-web/src/components/common/ImageUpload.vue
git commit -m "feat(web): 单图上传组件 ImageUpload（预览/清除，存公开品牌图 URL）"
```

---

## Task 3: 设置 schema 常量 + helper

**Files:**
- Create: `oa-web/src/config/settingsSchema.ts`

- [ ] **Step 1: 创建 schema**

写入 [oa-web/src/config/settingsSchema.ts](../../../oa-web/src/config/settingsSchema.ts)：

```ts
// 【系统设置】友好配置 schema：把 sys.* 参数编排成「分组 → 控件」，全程不露参数键。
// 设置页 SystemSettings.vue 与初始化向导 InitWizard.vue 共用控件口径与转换 helper。

export type ControlType =
  | 'text' | 'number' | 'switch' | 'image' | 'timerange' | 'timezone' | 'locales'

export interface SettingField {
  key: string // sys.* 参数键（仅内部用，不展示给用户）
  label: string // 友好标签
  desc?: string // 灰色小字说明
  control: ControlType
  default: string // 缺失时的回填默认值（字符串）
  imageShape?: 'square' | 'wide' // control=image 时预览形状
  min?: number
  max?: number // control=number 时范围
}

export interface SettingGroup {
  key: string
  title: string
  icon: string // 全局注册的 Element Plus 图标名
  desc?: string
  fields: SettingField[]
}

export const SETTINGS_SCHEMA: SettingGroup[] = [
  {
    key: 'brand', title: '品牌形象', icon: 'Picture', desc: '系统名 / Logo / 背景 / 版权',
    fields: [
      { key: 'sys.app.name', label: '系统名称', desc: '门户与登录页标题', control: 'text', default: '天行 OA' },
      { key: 'sys.brand.logo', label: '企业 Logo', desc: '侧边栏与登录页展示，留空用内置图标', control: 'image', default: '', imageShape: 'square' },
      { key: 'sys.brand.loginBg', label: '登录页背景', desc: '留空用默认极光背景', control: 'image', default: '', imageShape: 'wide' },
      { key: 'sys.brand.copyright', label: '版权信息', desc: '页脚 / 登录页展示', control: 'text', default: '' },
    ],
  },
  {
    key: 'office', title: '办公规则', icon: 'Clock', desc: '办公时段 / 时区',
    fields: [
      { key: 'sys.office.time', label: '办公时间', desc: '标准上下班时段', control: 'timerange', default: '09:00-18:00' },
      { key: 'sys.office.timezone', label: '时区', desc: '影响时间显示与提醒', control: 'timezone', default: 'Asia/Shanghai' },
    ],
  },
  {
    key: 'security', title: '安全策略', icon: 'Lock', desc: '登录验证码 / 密码复杂度',
    fields: [
      { key: 'sys.login.captcha', label: '登录验证码', desc: '开启后登录需输入验证码', control: 'switch', default: '0' },
      { key: 'sys.password.minLen', label: '密码最小长度', desc: '新建 / 改密时校验', control: 'number', default: '8', min: 4, max: 64 },
      { key: 'sys.password.requireUpper', label: '密码需含大写字母', control: 'switch', default: '0' },
      { key: 'sys.password.requireLower', label: '密码需含小写字母', control: 'switch', default: '0' },
      { key: 'sys.password.requireDigit', label: '密码需含数字', control: 'switch', default: '1' },
      { key: 'sys.password.requireSpecial', label: '密码需含特殊字符', control: 'switch', default: '0' },
    ],
  },
  {
    key: 'i18n', title: '区域语言', icon: 'Place', desc: '可用语言包',
    fields: [
      { key: 'sys.i18n.locales', label: '语言包', desc: '可用界面语言（多选）', control: 'locales', default: 'zh-CN' },
    ],
  },
]

export const TIMEZONE_OPTIONS = [
  { label: 'Asia/Shanghai（北京时间 UTC+8）', value: 'Asia/Shanghai' },
  { label: 'Asia/Hong_Kong（UTC+8）', value: 'Asia/Hong_Kong' },
  { label: 'Asia/Tokyo（UTC+9）', value: 'Asia/Tokyo' },
  { label: 'Asia/Singapore（UTC+8）', value: 'Asia/Singapore' },
  { label: 'UTC（协调世界时）', value: 'UTC' },
  { label: 'America/New_York（美东）', value: 'America/New_York' },
  { label: 'Europe/London（伦敦）', value: 'Europe/London' },
]

export const LOCALE_OPTIONS = [
  { label: '简体中文', value: 'zh-CN' },
  { label: '繁體中文', value: 'zh-TW' },
  { label: 'English', value: 'en' },
  { label: '日本語', value: 'ja' },
]

/** '09:00-18:00' → ['09:00','18:00']；非法返回 null（picker 显示空）。 */
export function parseTimeRange(s: string): [string, string] | null {
  const m = (s || '').split('-')
  if (m.length === 2 && /^\d{1,2}:\d{2}$/.test(m[0]) && /^\d{1,2}:\d{2}$/.test(m[1])) {
    return [m[0], m[1]]
  }
  return null
}

/** ['09:00','18:00'] → '09:00-18:00'；空返回 ''。 */
export function joinTimeRange(v: [string, string] | null | undefined): string {
  if (!v || !v[0] || !v[1]) return ''
  return `${v[0]}-${v[1]}`
}

/** 'zh-CN,en' → ['zh-CN','en']。 */
export function splitCsv(s: string): string[] {
  return (s || '').split(',').map((x) => x.trim()).filter(Boolean)
}

/** schema 内全部参数键（扁平）。 */
export function allSettingKeys(): string[] {
  return SETTINGS_SCHEMA.flatMap((g) => g.fields.map((f) => f.key))
}
```

- [ ] **Step 2: 类型检查**

Run: `cd /home/karl/Working/TianXing/OA/oa-web && pnpm exec vue-tsc --noEmit 2>&1 | tail -5`
Expected: 无 error。

- [ ] **Step 3: 提交**

```bash
cd /home/karl/Working/TianXing/OA
git add oa-web/src/config/settingsSchema.ts
git commit -m "feat(web): 系统设置 schema 常量 + 时段/CSV 转换 helper"
```

---

## Task 4: SystemSettings.vue 页面 + 路由 + 菜单 + 旧页改名

**Files:**
- Create: `oa-web/src/pages/system/SystemSettings.vue`
- Modify: `oa-web/src/router/index.ts:70-71`、`oa-web/src/config/menu.ts:107-108`、`oa-web/src/pages/system/Configs.vue:4-6`

- [ ] **Step 1: 创建页面**

写入 [oa-web/src/pages/system/SystemSettings.vue](../../../oa-web/src/pages/system/SystemSettings.vue)：

```vue
<template>
  <div class="settings-page">
    <header class="page-header">
      <h2 class="page-title">
        系统设置
      </h2>
      <p class="page-subtitle">
        日常配置 · 系统名 / Logo / 办公时段 / 安全策略 / 语言 —— 改完点右下角统一保存
      </p>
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
                  @update:model-value="(v) => (values[f.key] = String(v ?? ''))"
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
                  @update:model-value="(v) => (values[f.key] = joinTimeRange(v as any))"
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
                  @update:model-value="(v) => (values[f.key] = (v as string[]).join(','))"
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
  </div>
</template>

<script setup lang="ts">
import { reactive, ref, onMounted, onBeforeUnmount, nextTick } from 'vue'
import { ElMessage } from 'element-plus'
import { systemApi } from '@/api/system'
import { useAppStore } from '@/stores/app'
import ImageUpload from '@/components/common/ImageUpload.vue'
import {
  SETTINGS_SCHEMA, TIMEZONE_OPTIONS, LOCALE_OPTIONS,
  parseTimeRange, joinTimeRange, splitCsv, allSettingKeys,
} from '@/config/settingsSchema'

const app = useAppStore()
const values = reactive<Record<string, string>>({})
const loading = ref(false)
const saving = ref(false)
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
```

> 备注：`.oa-card` 为项目全局卡片类（见 Configs.vue 用法）；图标用字符串名经全局注册解析（与 AppSidebar 菜单图标同机制）。

- [ ] **Step 2: 注册路由**

在 [router/index.ts:70](../../../oa-web/src/router/index.ts) 的 `system/configs` 行之后插入新路由，并把 configs 的 `title` 改为「系统参数（高级）」：

```ts
      { path: 'system/dicts',        meta: { title: '字典管理',   icon: 'Document' },         component: () => import('@/pages/system/Dicts.vue') },
      { path: 'system/settings',     meta: { title: '系统设置',   icon: 'Setting' },          component: () => import('@/pages/system/SystemSettings.vue') },
      { path: 'system/configs',      meta: { title: '系统参数（高级）', icon: 'Tools' },       component: () => import('@/pages/system/Configs.vue') },
```

- [ ] **Step 3: 注册菜单**

在 [config/menu.ts:107](../../../oa-web/src/config/menu.ts) 的「系统管理」children 顶部插入「系统设置」，并把 configs 标题改名：

```ts
      { path: '/system/settings', title: '系统设置',       icon: 'Setting',          perm: 'org.role.view' },
      { path: '/system/dicts',   title: '字典管理',   icon: 'Document',         perm: 'org.role.view' },
      { path: '/system/configs', title: '系统参数（高级）', icon: 'Tools',          perm: 'org.role.view' },
```

- [ ] **Step 4: 旧页改标题**

在 [Configs.vue:4-9](../../../oa-web/src/pages/system/Configs.vue) 把页内标题与副标题改名（h2 文本 `系统参数` → `系统参数（高级）`）：

```vue
      <h2 class="page-title">
        系统参数（高级）
      </h2>
      <p class="page-subtitle">
        高级：按键值直接增删改查，可新增任意参数键。日常配置请用「系统设置」页
      </p>
```

- [ ] **Step 5: 类型检查 + 构建**

Run: `cd /home/karl/Working/TianXing/OA/oa-web && pnpm build 2>&1 | tail -8`
Expected: `vue-tsc` 无类型错误，`vite build` 输出 `✓ built`。

- [ ] **Step 6: 提交**

```bash
cd /home/karl/Working/TianXing/OA
git add oa-web/src/pages/system/SystemSettings.vue oa-web/src/router/index.ts oa-web/src/config/menu.ts oa-web/src/pages/system/Configs.vue
git commit -m "feat(web): 系统设置页（schema 驱动·单页分组卡片）+ 路由/菜单 + 旧参数页降级为高级"
```

---

## Task 5: Logo / 背景落地（AppSidebar + 登录页）

**Files:**
- Modify: `oa-web/src/components/AppSidebar.vue:6-19`、`oa-web/src/pages/login/index.vue`

- [ ] **Step 1: 侧边栏 logo-area 显示上传的 Logo**

在 [AppSidebar.vue:6-19](../../../oa-web/src/components/AppSidebar.vue) 把 logo-area 改为「有图显图、无图回退 Cpu 图标」：

```vue
    <div class="logo-area">
      <img
        v-if="app.brandValue('sys.brand.logo')"
        :src="app.brandValue('sys.brand.logo')"
        class="logo-img"
        alt="logo"
      >
      <el-icon
        v-else
        :size="22"
        class="logo-icon"
      >
        <Cpu />
      </el-icon>
      <span
        v-if="!collapsed"
        class="logo-text"
      >{{ app.appName }}</span>
    </div>
```

并在 `<style>` 的 `.logo-area` 规则内补一条 `.logo-img` 尺寸（紧随 `.logo-icon` 一行，约 138 行）：

```scss
  .logo-icon { color: #67e8f9; }
  .logo-img { width: 26px; height: 26px; border-radius: 6px; object-fit: cover; flex: none; }
```

（`app` 已在 AppSidebar 注入并用于 `app.appName`，无需新增 import。）

- [ ] **Step 2: 登录页读取 logo / 背景**

在 [login/index.vue:167-178](../../../oa-web/src/pages/login/index.vue) 的 script 中，给 logo/背景新增本地 ref 并在 `getBranding` 后填充：

```ts
// 品牌配置（item1）：登录页系统名/版权/Logo/背景可后台自定义（公开 /system/branding）
const appName = ref('天行 OA')
const copyright = ref('© 2026 天行集团')
const logoUrl = ref('')
const loginBg = ref('')
onMounted(async () => {
  try {
    const b = await systemApi.getBranding()
    if (b?.['sys.app.name']) appName.value = b['sys.app.name']
    if (b?.['sys.brand.copyright']) copyright.value = b['sys.brand.copyright']
    logoUrl.value = b?.['sys.brand.logo'] || ''
    loginBg.value = b?.['sys.brand.loginBg'] || ''
  } catch {
    /* 后端未就绪时保留默认文案 */
  }
})
```

- [ ] **Step 3: 登录页模板套用 logo / 背景**

在 [login/index.vue:8-12](../../../oa-web/src/pages/login/index.vue) 的 `.logo` 块改为有图显图：

```vue
          <div class="logo">
            <img
              v-if="logoUrl"
              :src="logoUrl"
              class="logo-img"
              alt="logo"
            >
            <el-icon
              v-else
              :size="34"
            >
              <Cpu />
            </el-icon>
          </div>
```

并把品牌面板根元素 `<aside class="brand-panel">`（第 4 行）改为可选背景图：

```vue
    <aside
      class="brand-panel"
      :style="loginBg ? { backgroundImage: `url(${loginBg})`, backgroundSize: 'cover', backgroundPosition: 'center' } : undefined"
    >
```

在 `<style>` 内 `.brand-header .logo` 规则附近补 `.logo-img`：

```scss
  .logo {
    width: 52px; height: 52px;
    border-radius: $radius-lg;
    background: rgba(255,255,255,0.15);
    backdrop-filter: blur(10px);
    display: grid; place-items: center;
    overflow: hidden;
    .logo-img { width: 100%; height: 100%; object-fit: cover; }
  }
```

> 说明：`loginBg` 非空时 inline 背景图覆盖在 `.aurora` 极光之上；为空则保留默认极光渐变。图片走公开端点 `/api/v1/files/branding/:id`，登录页无 token 也能取。

- [ ] **Step 4: 构建验证**

Run: `cd /home/karl/Working/TianXing/OA/oa-web && pnpm build 2>&1 | tail -6`
Expected: `✓ built` 无类型错误。

- [ ] **Step 5: 提交**

```bash
cd /home/karl/Working/TianXing/OA
git add oa-web/src/components/AppSidebar.vue oa-web/src/pages/login/index.vue
git commit -m "feat(web): 品牌 Logo 落地侧边栏、登录页 Logo/背景生效（消费公开品牌图端点）"
```

---

## Task 6: 初始化向导同步（InitWizard.vue）

**Files:**
- Modify: `oa-web/src/components/system/InitWizard.vue`

- [ ] **Step 1: 引入组件与 helper**

在 [InitWizard.vue:148-152](../../../oa-web/src/components/system/InitWizard.vue) 的 import 区补：

```ts
import { reactive, ref, watch } from 'vue'
import { ElMessage } from 'element-plus'
import { systemApi } from '@/api/system'
import { useAppStore } from '@/stores/app'
import ImageUpload from '@/components/common/ImageUpload.vue'
import {
  TIMEZONE_OPTIONS, parseTimeRange, joinTimeRange,
} from '@/config/settingsSchema'
```

- [ ] **Step 2: Step1 品牌——Logo/背景换成图片上传**

在 [InitWizard.vue:36-53](../../../oa-web/src/components/system/InitWizard.vue) 把「企业 Logo」「登录页背景」两个 `el-form-item` 内的 `el-input` 替换为 `ImageUpload`：

```vue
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
```

- [ ] **Step 3: Step2 办公——时段选择器 + 时区下拉**

在 [InitWizard.vue:56-73](../../../oa-web/src/components/system/InitWizard.vue) 把办公时间/时区两项替换：

```vue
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
            @update:model-value="(v) => (form.officeTime = joinTimeRange(v as any))"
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
```

（确认步 Step4 的 `el-descriptions` 不变：`form.logo`/`form.loginBg` 仍为 URL 字符串，照常展示。）

- [ ] **Step 4: 构建验证**

Run: `cd /home/karl/Working/TianXing/OA/oa-web && pnpm build 2>&1 | tail -6`
Expected: `✓ built` 无类型错误。

- [ ] **Step 5: 提交**

```bash
cd /home/karl/Working/TianXing/OA
git add oa-web/src/components/system/InitWizard.vue
git commit -m "feat(web): 初始化向导同步——Logo/背景图片上传、办公时间时段选择器、时区下拉"
```

---

## Task 7: 冒烟断言 + README 计数 + 整体验证 + 安全审查

**Files:**
- Modify: `scripts/oa-dev.sh`（品牌 smoke 段 ~1901-1910 之后）、`README.md`

- [ ] **Step 1: 在品牌 smoke 段后追加公开图片端点断言**

在 [oa-dev.sh:1910](../../../scripts/oa-dev.sh)（`节假日列表 seed` 行）之后插入一个新块。沿用现有 helper（`_pass`/`_fail`/`_eq`/`_contains`、`${AUTH_H[@]}`、`$RUST_PORT`）：

```bash
  echo "── 24. 系统设置·公开品牌图片端点（仅 branding+image 内联，越权 404）──"
  # 造一张最小 PNG（1x1）上传为 bizType=branding，取回 id
  BIMG=$(mktemp --suffix=.png)
  printf '\x89PNG\r\n\x1a\n\x00\x00\x00\x0dIHDR\x00\x00\x00\x01\x00\x00\x00\x01\x08\x06\x00\x00\x00\x1f\x15\xc4\x89\x00\x00\x00\x0aIDATx\x9cc\x00\x01\x00\x00\x05\x00\x01\x0d\x0a\x2d\xb4\x00\x00\x00\x00IEND\xaeB\x60\x82' > "$BIMG"
  BUP=$(curl -fsS -X POST "${AUTH_H[@]}" -F "file=@$BIMG;type=image/png" "http://127.0.0.1:$RUST_PORT/api/v1/files?bizType=branding")
  BID=$(echo "$BUP" | python3 -c 'import sys,json;print(json.load(sys.stdin)["data"]["id"])' 2>/dev/null)
  if [[ -n "$BID" ]]; then _pass "品牌图片上传返回 id=$BID"; else _fail "品牌图片上传异常：$BUP"; fi
  # 公开取图（不带 token）→ 200 + content-type image/*
  BCODE=$(curl -s -o /dev/null -w '%{http_code}' "http://127.0.0.1:$RUST_PORT/api/v1/files/branding/$BID")
  _eq "$BCODE" "200" "公开品牌图端点 HTTP200（免登内联）"
  BCT=$(curl -s -o /dev/null -w '%{content_type}' "http://127.0.0.1:$RUST_PORT/api/v1/files/branding/$BID")
  _contains "$BCT" "image/" "公开品牌图返回 image/* 内联（非附件下载）"
  # 越权防护：拿一张非 branding 附件 id（bizType=smoke）→ 公开端点拒服务（返回业务码 4040）
  SMF=$(mktemp); printf 'not-an-image' > "$SMF"
  SUP=$(curl -fsS -X POST "${AUTH_H[@]}" -F "file=@$SMF" "http://127.0.0.1:$RUST_PORT/api/v1/files?bizType=smoke&bizId=br")
  SID=$(echo "$SUP" | python3 -c 'import sys,json;print(json.load(sys.stdin)["data"]["id"])' 2>/dev/null)
  SBODY=$(curl -s "http://127.0.0.1:$RUST_PORT/api/v1/files/branding/$SID")
  _contains "$SBODY" "品牌图片不存在" "越权防护：非 branding 附件经公开端点不外泄"
  # 清理
  curl -fsS -X DELETE "${AUTH_H[@]}" "http://127.0.0.1:$RUST_PORT/api/v1/files/$BID" >/dev/null 2>&1 || true
  [ -n "$SID" ] && curl -fsS -X DELETE "${AUTH_H[@]}" "http://127.0.0.1:$RUST_PORT/api/v1/files/$SID" >/dev/null 2>&1 || true
  rm -f "$BIMG" "$SMF"
```

新增断言 4 条（`_pass`×1 + `_eq`×1 + `_contains`×2）。

- [ ] **Step 2: 重启服务（带后端重建）并跑冒烟，记下新计数**

Run: `cd /home/karl/Working/TianXing/OA && ./scripts/oa-dev.sh restart && ./scripts/oa-dev.sh smoke 2>&1 | tail -20`
（起服务若被沙箱清理，用 `dangerouslyDisableSandbox`。）
Expected: 末尾 `PASS: <新总数>` 且 `FAIL: 0 🎉 全部通过`。记下 `<新总数>`（= 旧基线 + 4）。

- [ ] **Step 3: 同步 README 自引用计数**

先定位当前计数字符串：

Run: `cd /home/karl/Working/TianXing/OA && grep -rn "/0" README.md scripts/oa-dev.sh | grep -E "[0-9]{3}/0" | head`
然后把 README 与 smoke 自断言里的旧 `NNN/0` 全部改成 Step 2 实测的 `<新总数>/0`（两处必须一致，CI 有自引用断言）。

- [ ] **Step 4: 后端公开端点安全审查**

派 `security-reviewer` 子代理审查本次 `oa-file/src/lib.rs` 改动（公开端点越权/IDOR/路径穿越/信息泄露）。按其 Critical/High 结论修正；Medium/Low 记录。

- [ ] **Step 5: 全量验证（CI 红线自检）**

Run（后端）: `cd /home/karl/Working/TianXing/OA/oa-server && cargo fmt --all -- --check && cargo build --release --bin oa-server 2>&1 | tail -3`
Run（前端）: `cd /home/karl/Working/TianXing/OA/oa-web && pnpm lint && pnpm build 2>&1 | tail -5`
Expected: fmt 无 diff、cargo `Finished`、lint 0 error、`✓ built`。

- [ ] **Step 6: 提交**

```bash
cd /home/karl/Working/TianXing/OA
git add scripts/oa-dev.sh README.md
git commit -m "test(smoke): 公开品牌图片端点断言（内联/越权防护）+ 计数同步 README"
```

---

## Self-Review（计划对照 spec）

- **spec §5.1 控件映射** → Task 3 schema + Task 4 页面渲染全 7 类控件 ✓
- **spec §5.2 公开图片端点（三重安全闸）** → Task 1（biz_type=branding + image/* + 无 Disposition）+ Task 7 越权断言 + 安全审查 ✓
- **spec §5.3 ImageUpload** → Task 2 ✓
- **spec §5.4 SystemSettings 页（布局 B/统一保存）** → Task 4 ✓
- **spec §5.5 图片落地** → Task 5（spec 写 AppHeader，实际定位到 AppSidebar 品牌区更准——已在文件结构注明）+ 登录页 ✓
- **spec §5.6 向导同步** → Task 6 ✓
- **spec §5.7 旧页/菜单/路由** → Task 4 Step 2-4 ✓
- **spec §7 测试** → Task 7 ✓
- **类型一致性**：`parseTimeRange`/`joinTimeRange`/`splitCsv`/`allSettingKeys`/`SETTINGS_SCHEMA`/`TIMEZONE_OPTIONS`/`LOCALE_OPTIONS` 在 Task 3 定义，Task 4/6 一致引用 ✓；图片 URL 约定 `/api/v1/files/branding/{id}` 在 Task 1（产出）/2（写入）/5（消费）一致 ✓
- **占位符扫描**：无 TBD/TODO；每个代码步含完整代码与确切命令 ✓
- **偏差备注**：Logo 落地从 spec 的 AppHeader 修正到 AppSidebar 的 logo-area（品牌区真实所在）；smoke 计数用实测值而非硬编码（基线可能已漂移）。
