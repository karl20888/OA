<template>
  <div class="login-page">
    <!-- 左侧品牌区 -->
    <aside
      class="brand-panel"
      :style="loginBg ? { backgroundImage: `url(${loginBg})`, backgroundSize: 'cover', backgroundPosition: 'center' } : undefined"
    >
      <div class="aurora" />
      <div class="brand-content">
        <div class="brand-header">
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
          <div>
            <div class="brand-name">
              {{ appName }}
            </div>
            <div class="brand-tagline">
              TianXing Office Automation
            </div>
          </div>
        </div>

        <div class="brand-hero">
          <h1 class="title">
            让流程
            <span class="gradient">在线、可视、可控</span>
          </h1>
          <p class="desc">
            一体化办公平台，覆盖人事 / 行政 / 财务 / 业务 / 资产 / 公文 6 大场景
            <br>可视化流程引擎 · 千人千面工作台 · 数据驱动决策
          </p>
        </div>

        <div class="brand-features">
          <div
            v-for="f in features"
            :key="f.title"
            class="feature"
          >
            <el-icon
              class="icon"
              :size="20"
            >
              <component :is="f.icon" />
            </el-icon>
            <div>
              <div class="ft">
                {{ f.title }}
              </div>
              <div class="fd">
                {{ f.desc }}
              </div>
            </div>
          </div>
        </div>

        <div class="brand-footer">
          <span>{{ copyright }}</span>
          <span>v0.5 · 持续迭代中</span>
        </div>
      </div>
    </aside>

    <!-- 右侧表单区 -->
    <main class="form-panel">
      <div class="form-card">
        <header class="form-header">
          <h2>账号登录</h2>
          <p>欢迎回来，请使用您的天行账号登录</p>
        </header>

        <el-form
          ref="formRef"
          :model="form"
          :rules="rules"
          size="large"
          @submit.prevent="handleSubmit"
        >
          <el-form-item prop="username">
            <el-input
              v-model="form.username"
              placeholder="用户名"
              autocomplete="username"
            >
              <template #prefix>
                <el-icon><User /></el-icon>
              </template>
            </el-input>
          </el-form-item>
          <el-form-item prop="password">
            <el-input
              v-model="form.password"
              type="password"
              placeholder="密码"
              autocomplete="current-password"
              show-password
              @keyup.enter="handleSubmit"
            >
              <template #prefix>
                <el-icon><Lock /></el-icon>
              </template>
            </el-input>
          </el-form-item>

          <div class="form-row">
            <el-checkbox v-model="remember">
              记住我
            </el-checkbox>
            <a
              class="link"
              href="javascript:;"
            >忘记密码？</a>
          </div>

          <el-button
            type="primary"
            :loading="loading"
            native-type="submit"
            class="submit"
          >
            登 录
          </el-button>

          <template v-if="isDev">
            <div class="form-divider">
              <span>开发提示</span>
            </div>

            <div class="dev-hint">
              <el-tag
                size="small"
                type="info"
                effect="plain"
              >
                开发模式
              </el-tag>
              <span>默认账号：</span>
              <code @click="autoFill">admin / Admin@123456</code>
              <span style="color:#9ca3af">（点击自动填充）</span>
            </div>
          </template>
        </el-form>
      </div>
    </main>
  </div>
</template>

<script setup lang="ts">
import { reactive, ref, markRaw, onMounted } from 'vue'
import { systemApi } from '@/api/system'
import { useRouter, useRoute } from 'vue-router'
import { ElMessage, type FormInstance, type FormRules } from 'element-plus'
import {
  User, Lock, Cpu, Connection, Lightning, DataAnalysis, SetUp,
} from '@element-plus/icons-vue'
import { useAuthStore } from '@/stores/auth'
import { useAppStore } from '@/stores/app'

const auth = useAuthStore()
const app = useAppStore()
const router = useRouter()
const route = useRoute()
const formRef = ref<FormInstance>()
const loading = ref(false)
const remember = ref(true)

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

const isDev = import.meta.env.DEV
const form = reactive({
  username: isDev ? 'admin' : '',
  password: isDev ? 'Admin@123456' : '',
})

const rules: FormRules = {
  username: [{ required: true, min: 2, max: 64, message: '请输入用户名', trigger: 'blur' }],
  password: [{ required: true, min: 6, max: 128, message: '请输入密码', trigger: 'blur' }],
}

const features = [
  { icon: markRaw(Connection),  title: '一体化协同',  desc: '组织 · 流程 · 公文 · 资产 全打通' },
  { icon: markRaw(Lightning),   title: '高性能引擎',  desc: 'Rust + Flowable BPMN 2.0' },
  { icon: markRaw(DataAnalysis),title: '数据可视化',  desc: '集团 · 子公司 · 部门 三级大屏' },
  { icon: markRaw(SetUp),       title: '可扩展架构',  desc: '模块化 · 开放 API · 多租户预留' },
]

function autoFill() {
  form.username = 'admin'
  form.password = 'Admin@123456'
}

async function handleSubmit() {
  if (!formRef.value) return
  const ok = await formRef.value.validate().catch(() => false)
  if (!ok) return
  loading.value = true
  try {
    await auth.login(form.username, form.password)
    app.loadFromServer() // 同步该用户的个性化偏好（item3 跨设备）
    ElMessage({ type: 'success', message: `欢迎，${auth.user?.nickname}`, duration: 1500 })
    const redirect = (route.query.redirect as string) || '/portal'
    router.replace(redirect)
  } finally {
    loading.value = false
  }
}
</script>

<style scoped lang="scss">
@use '@/styles/variables.scss' as *;

.login-page {
  display: grid;
  grid-template-columns: 1.1fr 1fr;
  height: 100vh;
  background: $bg-page;
}

// ── 左侧品牌区 ──
.brand-panel {
  position: relative;
  overflow: hidden;
  background: $gradient-ocean;
  color: #fff;
}
.aurora {
  position: absolute; inset: 0;
  background:
    radial-gradient(circle at 20% 20%, rgba(34,211,238,0.35), transparent 50%),
    radial-gradient(circle at 80% 60%, rgba(99,102,241,0.4),  transparent 50%),
    radial-gradient(circle at 50% 100%,rgba(255,255,255,0.18), transparent 60%);
  filter: blur(30px);
  animation: aurora 12s ease-in-out infinite alternate;
}
@keyframes aurora {
  0%   { transform: translate(0, 0) scale(1); }
  50%  { transform: translate(4%, -3%) scale(1.05); }
  100% { transform: translate(-3%, 2%) scale(0.97); }
}

.brand-content {
  position: relative;
  padding: $sp-12 $sp-16;
  height: 100%;
  display: flex; flex-direction: column;
}

.brand-header {
  display: flex; align-items: center; gap: $sp-3;
  .logo {
    width: 52px; height: 52px;
    border-radius: $radius-lg;
    background: rgba(255,255,255,0.15);
    backdrop-filter: blur(10px);
    display: grid; place-items: center;
    overflow: hidden;
    .logo-img { width: 100%; height: 100%; object-fit: cover; }
  }
  .brand-name { font-size: $fs-xl; font-weight: 700; }
  .brand-tagline { font-size: $fs-xs; opacity: 0.7; letter-spacing: 0.5px; }
}

.brand-hero {
  margin-top: $sp-16;
  .title {
    font-size: 44px;
    line-height: 1.15;
    font-weight: 700;
    margin: 0 0 $sp-4;
    .gradient {
      background: linear-gradient(120deg, #67e8f9, #fef3c7);
      -webkit-background-clip: text; background-clip: text;
      -webkit-text-fill-color: transparent;
    }
  }
  .desc { font-size: $fs-md; line-height: 1.7; opacity: 0.85; max-width: 480px; }
}

.brand-features {
  margin-top: $sp-10;
  display: grid; grid-template-columns: 1fr 1fr; gap: $sp-5 $sp-6;
  max-width: 520px;
  .feature {
    display: flex; gap: $sp-3; align-items: flex-start;
    .icon {
      flex-shrink: 0;
      width: 36px; height: 36px;
      border-radius: $radius-md;
      background: rgba(255,255,255,0.14);
      display: grid; place-items: center;
    }
    .ft { font-weight: 600; font-size: $fs-md; }
    .fd { font-size: $fs-xs; opacity: 0.72; margin-top: 2px; }
  }
}

.brand-footer {
  margin-top: auto;
  display: flex; justify-content: space-between;
  font-size: $fs-xs; opacity: 0.6;
}

// ── 右侧表单区 ──
.form-panel {
  display: grid; place-items: center;
}
.form-card {
  width: 420px;
  padding: $sp-8;
}
.form-header {
  margin-bottom: $sp-8;
  h2 { font-size: $fs-3xl; font-weight: 600; margin: 0 0 $sp-2; }
  p  { color: $text-tertiary; margin: 0; }
}
.form-row {
  display: flex; justify-content: space-between; align-items: center;
  margin-bottom: $sp-5;
  .link { color: var(--brand-primary); font-size: $fs-sm; }
  .link:hover { text-decoration: underline; }
}
.submit {
  width: 100%; height: 44px; font-size: $fs-md; letter-spacing: 4px;
}
.form-divider {
  text-align: center; margin: $sp-6 0 $sp-4; position: relative;
  &::before {
    content: ''; position: absolute; left: 0; right: 0; top: 50%;
    border-top: 1px dashed $border-base;
  }
  span {
    position: relative; background: $bg-card; padding: 0 $sp-3;
    color: $text-tertiary; font-size: $fs-xs;
  }
}
.dev-hint {
  text-align: center; font-size: $fs-xs; color: $text-secondary;
  display: flex; justify-content: center; gap: $sp-2; align-items: center; flex-wrap: wrap;
  code {
    background: $bg-active; padding: 2px 8px; border-radius: $radius-sm;
    font-family: 'JetBrains Mono', ui-monospace, monospace;
    cursor: pointer; user-select: all;
    &:hover { background: $brand-primary-light; }
  }
}

// 响应式
@media (max-width: 980px) {
  .login-page { grid-template-columns: 1fr; }
  .brand-panel { display: none; }
  .form-panel  { background: $gradient-ocean; }
  .form-card   { background: $bg-card; border-radius: $radius-xl; box-shadow: $shadow-xl; }
}
</style>
