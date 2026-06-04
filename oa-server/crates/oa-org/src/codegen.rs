//! 组织域编码自动生成（去编码改造 P1-E）。
//!
//! 公司/部门/岗位/角色的 `*_code` 列保持 NOT NULL UNIQUE（零 schema 变更），但前端不再手填，
//! 改由后端「新建时自动生成」。格式 `{PREFIX}_{base36毫秒}`，如 `COMP_lq9k3a2f`。
//!
//! 毫秒级时间戳保证单调递增 + 极低碰撞概率；base36 压缩为短小可读串。参考 oa-flow-proxy 的
//! businessKey 用 `SystemTime::now().duration_since(UNIX_EPOCH).as_millis()` 取毫秒的写法。
use std::time::{SystemTime, UNIX_EPOCH};

/// 把无符号整数编码为 base36（0-9a-z）小写串。0 → "0"。
fn to_base36(mut n: u128) -> String {
    const DIGITS: &[u8; 36] = b"0123456789abcdefghijklmnopqrstuvwxyz";
    if n == 0 {
        return "0".to_string();
    }
    let mut buf = Vec::new();
    while n > 0 {
        buf.push(DIGITS[(n % 36) as usize]);
        n /= 36;
    }
    buf.reverse();
    // 全部为 ASCII，from_utf8 不会失败
    String::from_utf8(buf).unwrap_or_default()
}

/// 当前 UNIX 毫秒时间戳（时钟异常回退为 0）。
fn now_millis() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0)
}

/// 生成形如 `{prefix}_{base36毫秒}` 的编码。
fn gen_code(prefix: &str) -> String {
    format!("{prefix}_{}", to_base36(now_millis()))
}

pub fn gen_company_code() -> String {
    gen_code("COMP")
}

pub fn gen_dept_code() -> String {
    gen_code("DEPT")
}

pub fn gen_position_code() -> String {
    gen_code("POS")
}

pub fn gen_role_code() -> String {
    gen_code("ROLE")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base36_basic() {
        assert_eq!(to_base36(0), "0");
        assert_eq!(to_base36(35), "z");
        assert_eq!(to_base36(36), "10");
    }

    #[test]
    fn codes_have_expected_prefix() {
        assert!(gen_company_code().starts_with("COMP_"));
        assert!(gen_dept_code().starts_with("DEPT_"));
        assert!(gen_position_code().starts_with("POS_"));
        assert!(gen_role_code().starts_with("ROLE_"));
    }

    #[test]
    fn code_body_is_nonempty() {
        let c = gen_company_code();
        // PREFIX_ 之后必有 base36 串
        assert!(c.split('_').nth(1).is_some_and(|b| !b.is_empty()));
    }
}
