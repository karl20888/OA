use argon2::{
    password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};

/// 使用 argon2id 对明文密码哈希
pub fn hash(password: &str) -> Result<String, argon2::password_hash::Error> {
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();
    Ok(argon2
        .hash_password(password.as_bytes(), &salt)?
        .to_string())
}

/// 校验明文密码与哈希是否匹配
pub fn verify(password: &str, hash_str: &str) -> bool {
    match PasswordHash::new(hash_str) {
        Ok(parsed) => Argon2::default()
            .verify_password(password.as_bytes(), &parsed)
            .is_ok(),
        Err(_) => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // ── 原有往返测试（保留）──────────────────────────────────────────
    #[test]
    fn hash_and_verify_roundtrip() {
        let h = hash("Admin@123456").unwrap();
        assert!(verify("Admin@123456", &h));
        assert!(!verify("wrong", &h));
    }

    // ── 错误口令被明确拒绝 ───────────────────────────────────────────
    #[test]
    fn wrong_password_is_rejected() {
        let h = hash("correct_password_123").unwrap();
        assert!(!verify("CORRECT_PASSWORD_123", &h), "大小写不同应拒绝");
        assert!(!verify("correct_password_12", &h), "少一位应拒绝");
        assert!(!verify("correct_password_1234", &h), "多一位应拒绝");
        assert!(!verify("", &h), "空串应拒绝");
    }

    // ── 相同口令每次产生不同哈希（盐随机），但两者都能验证原口令 ────
    #[test]
    fn same_password_produces_different_hashes() {
        let pw = "SamePassword@999";
        let h1 = hash(pw).unwrap();
        let h2 = hash(pw).unwrap();
        assert_ne!(h1, h2, "两次哈希结果应因随机盐而不同");
        assert!(verify(pw, &h1));
        assert!(verify(pw, &h2));
    }

    // ── 非法 hash 串（非 argon2 格式）不 panic，返回 false ──────────
    #[test]
    fn invalid_hash_string_returns_false_not_panic() {
        assert!(!verify("anypassword", "not-a-valid-hash"));
        assert!(!verify("anypassword", ""));
        assert!(!verify("anypassword", "$argon2id$garbage$garbage$garbage"));
        // 看上去像 bcrypt 的串也不应 panic
        assert!(!verify(
            "pw",
            "$2b$12$invalidbcrypthashvalue.xxxxxxxxxxxxxxxxxxxxxxxxxxxx"
        ));
    }

    // ── 空口令也能正常哈希和验证（边界） ────────────────────────────
    #[test]
    fn empty_password_hashes_and_verifies() {
        let h = hash("").unwrap();
        assert!(verify("", &h));
        assert!(!verify("notempty", &h));
    }

    // ── 包含 Unicode/多字节字符的口令 ───────────────────────────────
    #[test]
    fn unicode_password_roundtrip() {
        let pw = "密码@Test123🔒";
        let h = hash(pw).unwrap();
        assert!(verify(pw, &h));
        assert!(!verify("密码@Test123", &h));
    }
}
