<template>
  <div class="pref-page">
    <header class="page-header">
      <h2 class="page-title">
        偏好设置
      </h2>
      <p class="page-subtitle">
        主题 / 语言 / 布局 / 列表与通知偏好
      </p>
    </header>

    <section
      v-loading="loading"
      class="oa-card"
    >
      <el-form
        label-width="130px"
        class="form"
      >
        <el-form-item label="主题">
          <el-radio-group v-model="form.theme">
            <el-radio-button value="light">
              浅色
            </el-radio-button>
            <el-radio-button value="auto">
              跟随系统
            </el-radio-button>
            <el-radio-button value="dark">
              深色(预览)
            </el-radio-button>
          </el-radio-group>
        </el-form-item>
        <el-form-item label="语言">
          <el-select
            v-model="form.language"
            style="width: 200px"
          >
            <el-option
              label="简体中文"
              value="zh-CN"
            />
            <el-option
              label="English"
              value="en-US"
              disabled
            />
          </el-select>
          <span class="muted">英文本期暂未提供</span>
        </el-form-item>
        <el-form-item label="默认折叠侧边栏">
          <el-switch v-model="form.sidebarCollapsed" />
        </el-form-item>
        <el-form-item label="每页条数">
          <el-select
            v-model="form.pageSize"
            style="width: 120px"
          >
            <el-option
              v-for="n in [10, 20, 50, 100]"
              :key="n"
              :label="n"
              :value="n"
            />
          </el-select>
          <span class="muted">将逐步应用到各列表页</span>
        </el-form-item>
        <el-form-item label="字体大小">
          <el-radio-group v-model="form.fontSize">
            <el-radio-button value="small">
              小
            </el-radio-button>
            <el-radio-button value="normal">
              标准
            </el-radio-button>
            <el-radio-button value="large">
              大
            </el-radio-button>
          </el-radio-group>
          <span class="muted">立即应用到全局界面</span>
        </el-form-item>
        <el-form-item label="接收通知">
          <el-switch v-model="form.notifyEnabled" />
        </el-form-item>
        <el-form-item>
          <el-button
            type="primary"
            :loading="saving"
            @click="save"
          >
            保存
          </el-button>
          <el-button @click="load">
            还原
          </el-button>
        </el-form-item>
      </el-form>
    </section>
  </div>
</template>

<script setup lang="ts">
import { reactive, ref, onActivated } from 'vue'
import { ElMessage } from 'element-plus'
import { profileApi, type Preferences } from '@/api/profile'
import { useAppStore } from '@/stores/app'

const app = useAppStore()
const loading = ref(false)
const saving = ref(false)
const form = reactive<Preferences>({
  theme: 'light',
  language: 'zh-CN',
  sidebarCollapsed: false,
  pageSize: 20,
  notifyEnabled: true,
  fontSize: 'normal',
})

async function load() {
  loading.value = true
  try {
    Object.assign(form, await profileApi.getPreferences())
    if (!form.fontSize) form.fontSize = 'normal'
    // 加载后即应用字体大小（持久化偏好跨设备恢复）
    app.setFontSize(form.fontSize)
  } finally {
    loading.value = false
  }
}

async function save() {
  saving.value = true
  try {
    const saved = await profileApi.updatePreferences({ ...form })
    Object.assign(form, saved)
    // 立即生效项：侧边栏折叠 + 主题 + 字体大小
    app.setSidebarCollapsed(form.sidebarCollapsed)
    app.setTheme(form.theme)
    app.setFontSize(form.fontSize || 'normal')
    ElMessage.success('偏好已保存')
  } finally {
    saving.value = false
  }
}

onActivated(load)
</script>

<style scoped lang="scss">
@use '@/styles/variables.scss' as *;

.pref-page { display: flex; flex-direction: column; gap: $sp-5; }
.form { padding: $sp-6 $sp-5; max-width: 640px; }
.muted { margin-left: $sp-3; font-size: $fs-xs; color: $text-tertiary; }
</style>
