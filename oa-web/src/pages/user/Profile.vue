<template>
  <div class="profile-page">
    <header class="page-header">
      <h2 class="page-title">
        个人资料
      </h2>
      <p class="page-subtitle">
        维护您的基本信息与登录密码
      </p>
    </header>

    <div class="grid">
      <!-- 左：概览卡 -->
      <section class="oa-card overview">
        <el-avatar
          :size="72"
          :src="p.avatarUrl || undefined"
          class="avatar"
        >
          {{ p.nickname?.[0] || 'U' }}
        </el-avatar>
        <div class="ov-name">
          {{ p.nickname || '—' }}
        </div>
        <div class="ov-sub">
          @{{ p.username }}
        </div>
        <div class="ov-roles">
          <el-tag
            v-for="r in p.roles || []"
            :key="r"
            size="small"
            effect="plain"
          >
            {{ r }}
          </el-tag>
        </div>
        <el-divider />
        <div class="ov-line">
          <span>部门</span><b>{{ p.deptName || '—' }}</b>
        </div>
        <div class="ov-line">
          <span>岗位</span><b>{{ p.positionName || '—' }}</b>
        </div>
        <div class="ov-line">
          <span>上次登录</span><b>{{ p.lastLoginAt || '—' }}</b>
        </div>
      </section>

      <!-- 右：编辑表单 -->
      <section class="oa-card edit">
        <div class="card-head">
          <span class="title">基本信息</span>
          <el-button
            link
            type="primary"
            :icon="Lock"
            @click="pwdOpen = true"
          >
            修改密码
          </el-button>
        </div>
        <el-form
          ref="formRef"
          v-loading="loading"
          :model="form"
          :rules="rules"
          label-width="90px"
          class="form"
        >
          <el-form-item
            label="昵称"
            prop="nickname"
          >
            <el-input v-model="form.nickname" />
          </el-form-item>
          <el-form-item label="真实姓名">
            <el-input v-model="form.realName" />
          </el-form-item>
          <el-form-item
            label="手机"
            prop="mobile"
          >
            <el-input
              v-model="form.mobile"
              placeholder="11 位手机号"
            />
          </el-form-item>
          <el-form-item
            label="邮箱"
            prop="email"
          >
            <el-input
              v-model="form.email"
              placeholder="name@example.com"
            />
          </el-form-item>
          <el-form-item label="性别">
            <el-radio-group v-model="form.gender">
              <el-radio :value="1">
                男
              </el-radio>
              <el-radio :value="2">
                女
              </el-radio>
              <el-radio :value="0">
                保密
              </el-radio>
            </el-radio-group>
          </el-form-item>
          <el-form-item label="头像 URL">
            <el-input
              v-model="form.avatarUrl"
              placeholder="可粘贴图片地址"
            />
          </el-form-item>
          <el-form-item>
            <el-button
              type="primary"
              :loading="saving"
              @click="save"
            >
              保存
            </el-button>
            <el-button @click="loadProfile">
              还原
            </el-button>
          </el-form-item>
        </el-form>
      </section>
    </div>

    <!-- 修改密码 -->
    <el-dialog
      v-model="pwdOpen"
      title="修改密码"
      width="420px"
      destroy-on-close
    >
      <el-form
        ref="pwdRef"
        :model="pwd"
        :rules="pwdRules"
        label-width="80px"
      >
        <el-form-item
          label="原密码"
          prop="oldPassword"
        >
          <el-input
            v-model="pwd.oldPassword"
            type="password"
            show-password
          />
        </el-form-item>
        <el-form-item
          label="新密码"
          prop="newPassword"
        >
          <el-input
            v-model="pwd.newPassword"
            type="password"
            show-password
            :placeholder="policy.describe"
          />
        </el-form-item>
        <el-form-item
          label="确认"
          prop="confirm"
        >
          <el-input
            v-model="pwd.confirm"
            type="password"
            show-password
          />
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="pwdOpen = false">
          取消
        </el-button>
        <el-button
          type="primary"
          :loading="pwdSaving"
          @click="submitPwd"
        >
          确认修改
        </el-button>
      </template>
    </el-dialog>
  </div>
</template>

<script setup lang="ts">
import { reactive, ref, onActivated } from 'vue'
import { useRouter } from 'vue-router'
import { ElMessage, ElMessageBox, type FormInstance, type FormRules } from 'element-plus'
import { Lock } from '@element-plus/icons-vue'
import { profileApi, type ProfileDTO } from '@/api/profile'
import { systemApi, type PasswordPolicy } from '@/api/system'
import { useAuthStore } from '@/stores/auth'

const auth = useAuthStore()
const router = useRouter()
const p = ref<Partial<ProfileDTO>>({})
const loading = ref(false)
const saving = ref(false)
const formRef = ref<FormInstance>()
const form = reactive({ nickname: '', realName: '', mobile: '', email: '', gender: 0 as number, avatarUrl: '' })

const rules: FormRules = {
  nickname: [{ required: true, message: '请输入昵称', trigger: 'blur' }],
  mobile: [{ pattern: /^1\d{10}$/, message: '手机号格式不正确', trigger: 'blur' }],
  email: [{ type: 'email', message: '邮箱格式不正确', trigger: 'blur' }],
}

async function loadProfile() {
  loading.value = true
  try {
    const data = await profileApi.getProfile()
    p.value = data
    Object.assign(form, {
      nickname: data.nickname || '',
      realName: data.realName || '',
      mobile: data.mobile || '',
      email: data.email || '',
      gender: data.gender ?? 0,
      avatarUrl: data.avatarUrl || '',
    })
  } finally {
    loading.value = false
  }
}

async function save() {
  const ok = await formRef.value?.validate().catch(() => false)
  if (!ok) return
  saving.value = true
  try {
    const updated = await profileApi.updateProfile({
      nickname: form.nickname,
      realName: form.realName || undefined,
      mobile: form.mobile || undefined,
      email: form.email || undefined,
      gender: form.gender,
      avatarUrl: form.avatarUrl || undefined,
    })
    ElMessage.success('资料已更新')
    p.value = updated
    auth.patchUser({ nickname: updated.nickname, avatarUrl: updated.avatarUrl ?? null })
  } finally {
    saving.value = false
  }
}

// 修改密码
const pwdOpen = ref(false)
const pwdSaving = ref(false)
const pwdRef = ref<FormInstance>()
const pwd = reactive({ oldPassword: '', newPassword: '', confirm: '' })
// 密码复杂度策略（系统参数 sys.password.*，可后台配置）：placeholder 与校验动态取，
// 完整复杂度由后端兜底（返回错误经 ElMessage 提示）。
const policy = ref<PasswordPolicy>({
  minLen: 6, requireUpper: false, requireLower: false,
  requireDigit: false, requireSpecial: false, describe: '请输入新密码',
})
async function loadPolicy() {
  try { policy.value = await systemApi.getPasswordPolicy() } catch { /* 保留默认 */ }
}
const pwdRules: FormRules = {
  oldPassword: [{ required: true, message: '请输入原密码', trigger: 'blur' }],
  newPassword: [{
    required: true,
    validator: (_r, v, cb) =>
      (!v || v.length < policy.value.minLen ? cb(new Error(policy.value.describe)) : cb()),
    trigger: 'blur',
  }],
  confirm: [{
    validator: (_r, v, cb) => (v === pwd.newPassword ? cb() : cb(new Error('两次输入不一致'))),
    trigger: 'blur',
  }],
}

async function submitPwd() {
  const ok = await pwdRef.value?.validate().catch(() => false)
  if (!ok) return
  pwdSaving.value = true
  try {
    await profileApi.changePassword({ oldPassword: pwd.oldPassword, newPassword: pwd.newPassword })
    pwdOpen.value = false
    // 改密会吊销当前 token，必须重新登录
    await ElMessageBox.alert('密码已修改，请使用新密码重新登录。', '修改成功', { type: 'success' }).catch(() => {})
    auth.logout()
    router.replace('/login')
  } finally {
    pwdSaving.value = false
  }
}

onActivated(() => { loadProfile(); loadPolicy() })
</script>

<style scoped lang="scss">
@use '@/styles/variables.scss' as *;

.profile-page { display: flex; flex-direction: column; gap: $sp-5; }
.grid { display: grid; grid-template-columns: 280px 1fr; gap: $sp-5; align-items: start; }
@media (max-width: 880px) { .grid { grid-template-columns: 1fr; } }

.overview {
  padding: $sp-6 $sp-5;
  text-align: center;
  .avatar { background: $gradient-primary; color: #fff; font-weight: 600; font-size: 28px; }
  .ov-name { margin-top: $sp-3; font-size: $fs-lg; font-weight: 600; color: $text-primary; }
  .ov-sub { font-size: $fs-sm; color: $text-tertiary; }
  .ov-roles { margin-top: $sp-3; display: flex; gap: $sp-2; flex-wrap: wrap; justify-content: center; }
  .ov-line {
    display: flex; justify-content: space-between;
    padding: $sp-2 0; font-size: $fs-sm;
    span { color: $text-tertiary; }
    b { color: $text-primary; font-weight: 500; }
  }
}

.edit {
  .card-head {
    display: flex; justify-content: space-between; align-items: center;
    padding: $sp-4 $sp-5;
    border-bottom: 1px solid $border-light;
    .title { font-weight: 600; color: $text-primary; }
  }
  .form { padding: $sp-5; max-width: 520px; }
}
</style>
