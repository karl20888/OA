import { ref, computed } from 'vue'
import { systemApi, type PasswordPolicy } from '@/api/system'

/**
 * 统一的密码策略 composable：拉取 `/system/password-policy`，提供动态 placeholder
 * （后端人话 describe）与完整复杂度校验器（逐条复刻后端 `password_policy.rs::validate`）。
 *
 * 新建用户 / 重置密码 / 个人改密三处共用，确保前后端口径一致；前端校验仅为体验，
 * 后端才是权威关口。
 */
export function usePasswordPolicy() {
  const policy = ref<PasswordPolicy>({
    minLen: 8,
    requireUpper: false,
    requireLower: false,
    requireDigit: true,
    requireSpecial: false,
    describe: '请输入密码',
  })

  async function loadPolicy() {
    try {
      policy.value = await systemApi.getPasswordPolicy()
    } catch {
      /* 后端未就绪时保留默认值 */
    }
  }

  /** 逐条校验，返回首条不满足的中文提示；全通过返回 null。与后端逐条对齐。 */
  function checkPassword(pwd: string): string | null {
    const p = policy.value
    if (!pwd || pwd.length < p.minLen) return `密码长度至少 ${p.minLen} 位`
    if (p.requireUpper && !/[A-Z]/.test(pwd)) return '密码需包含大写字母'
    if (p.requireLower && !/[a-z]/.test(pwd)) return '密码需包含小写字母'
    if (p.requireDigit && !/[0-9]/.test(pwd)) return '密码需包含数字'
    if (p.requireSpecial && !/[^A-Za-z0-9]/.test(pwd)) return '密码需包含特殊字符'
    return null
  }

  /** Element Plus 表单校验器（必填 + 复杂度）。 */
  function validator(_rule: unknown, value: string, callback: (err?: Error) => void) {
    const err = checkPassword(value)
    if (err) callback(new Error(err))
    else callback()
  }

  /** placeholder 用后端人话描述（如「至少 8 位，需包含数字、大写字母」）。 */
  const placeholder = computed(() => policy.value.describe)

  return { policy, loadPolicy, checkPassword, validator, placeholder }
}
