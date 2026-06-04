//! 密码复杂度策略（需求 3.1 账号管理 / P1-B）
//!
//! 纯逻辑：从系统参数 `sys.password.*` 的键值 map 构造，提供统一的「校验」与「人类可读描述」。
//! 读取 sys_config 的异步逻辑放在能访问 DbPool 的 crate（见 `oa_auth::load_password_policy`），
//! 本模块零 db 依赖，便于在任意层复用与单测。
use std::collections::HashMap;

/// 密码复杂度规则。各 `require_*` 为 true 时要求密码至少含一个对应类别字符。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PasswordPolicy {
    pub min_len: usize,
    pub require_upper: bool,
    pub require_lower: bool,
    pub require_digit: bool,
    pub require_special: bool,
}

impl Default for PasswordPolicy {
    /// 默认：至少 8 位、需含数字（与迁移 seed 的默认值保持一致）。
    fn default() -> Self {
        Self {
            min_len: 8,
            require_upper: false,
            require_lower: false,
            require_digit: true,
            require_special: false,
        }
    }
}

impl PasswordPolicy {
    /// 从 `sys.password.*` 参数 map 构造；缺失项取默认值。
    /// 布尔值约定："1" / "true"（忽略大小写）为真，其余为假。
    pub fn from_map(m: &HashMap<String, String>) -> Self {
        let d = Self::default();
        let get_bool = |k: &str, dv: bool| {
            m.get(k)
                .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
                .unwrap_or(dv)
        };
        let min_len = m
            .get("sys.password.minLen")
            .and_then(|v| v.trim().parse::<usize>().ok())
            .unwrap_or(d.min_len)
            .max(1);
        Self {
            min_len,
            require_upper: get_bool("sys.password.requireUpper", d.require_upper),
            require_lower: get_bool("sys.password.requireLower", d.require_lower),
            require_digit: get_bool("sys.password.requireDigit", d.require_digit),
            require_special: get_bool("sys.password.requireSpecial", d.require_special),
        }
    }

    /// 校验密码，返回第一条不满足的中文错误（适合直接做 `AppError::Business`）。
    pub fn validate(&self, pwd: &str) -> Result<(), String> {
        if pwd.chars().count() < self.min_len {
            return Err(format!("密码长度至少 {} 位", self.min_len));
        }
        if self.require_upper && !pwd.chars().any(|c| c.is_ascii_uppercase()) {
            return Err("密码需包含大写字母".into());
        }
        if self.require_lower && !pwd.chars().any(|c| c.is_ascii_lowercase()) {
            return Err("密码需包含小写字母".into());
        }
        if self.require_digit && !pwd.chars().any(|c| c.is_ascii_digit()) {
            return Err("密码需包含数字".into());
        }
        if self.require_special && !pwd.chars().any(|c| !c.is_ascii_alphanumeric()) {
            return Err("密码需包含特殊字符".into());
        }
        Ok(())
    }

    /// 人类可读规则描述，供前端输入框 placeholder / 提示文案。
    pub fn describe(&self) -> String {
        let mut need = vec![];
        if self.require_upper {
            need.push("大写字母");
        }
        if self.require_lower {
            need.push("小写字母");
        }
        if self.require_digit {
            need.push("数字");
        }
        if self.require_special {
            need.push("特殊字符");
        }
        if need.is_empty() {
            format!("至少 {} 位", self.min_len)
        } else {
            format!("至少 {} 位，需包含{}", self.min_len, need.join("、"))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn map(pairs: &[(&str, &str)]) -> HashMap<String, String> {
        pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    }

    #[test]
    fn default_requires_8_and_digit() {
        let p = PasswordPolicy::default();
        assert!(p.validate("abcdefgh").is_err()); // 无数字
        assert!(p.validate("abc12345").is_ok()); // 8 位含数字
        assert!(p.validate("ab12").is_err()); // 太短
    }

    #[test]
    fn from_map_parses_flags() {
        let p = PasswordPolicy::from_map(&map(&[
            ("sys.password.minLen", "10"),
            ("sys.password.requireUpper", "1"),
            ("sys.password.requireSpecial", "true"),
            ("sys.password.requireDigit", "0"),
        ]));
        assert_eq!(p.min_len, 10);
        assert!(p.require_upper);
        assert!(p.require_special);
        assert!(!p.require_digit);
    }

    #[test]
    fn validate_enforces_each_class() {
        let p = PasswordPolicy {
            min_len: 6,
            require_upper: true,
            require_lower: true,
            require_digit: true,
            require_special: true,
        };
        assert!(p.validate("Ab1!cd").is_ok());
        assert!(p.validate("ab1!cd").is_err()); // 无大写
        assert!(p.validate("AB1!CD").is_err()); // 无小写
        assert!(p.validate("Abc!de").is_err()); // 无数字
        assert!(p.validate("Abc1de").is_err()); // 无特殊
    }

    #[test]
    fn min_len_never_zero() {
        let p = PasswordPolicy::from_map(&map(&[("sys.password.minLen", "0")]));
        assert_eq!(p.min_len, 1);
    }

    #[test]
    fn describe_is_human_readable() {
        let p = PasswordPolicy {
            min_len: 8,
            require_upper: false,
            require_lower: false,
            require_digit: true,
            require_special: false,
        };
        assert_eq!(p.describe(), "至少 8 位，需包含数字");
        let p2 = PasswordPolicy {
            min_len: 6,
            require_upper: false,
            require_lower: false,
            require_digit: false,
            require_special: false,
        };
        assert_eq!(p2.describe(), "至少 6 位");
    }
}
