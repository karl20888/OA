use chrono::{Duration, Utc};
use jsonwebtoken::{
    decode, encode, errors::Error as JwtError, DecodingKey, EncodingKey, Header, Validation,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TokenType {
    Access,
    Refresh,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Claims {
    /// 用户名
    pub sub: String,
    /// 用户 ID
    pub uid: i64,
    /// token 类型
    pub typ: TokenType,
    /// 签发时间（秒）
    pub iat: i64,
    /// 过期时间（秒）
    pub exp: i64,
    /// JWT ID
    pub jti: String,
    /// token 版本（与 sys_user.token_version 对齐；登出/改密/禁用/离职 +1 即令旧 token 失效）
    pub tv: i64,
}

#[derive(Clone)]
pub struct JwtTokenProvider {
    enc: EncodingKey,
    dec: DecodingKey,
    access_hours: i64,
    refresh_hours: i64,
}

impl JwtTokenProvider {
    pub fn new(secret: &str, access_hours: i64, refresh_hours: i64) -> Self {
        Self {
            enc: EncodingKey::from_secret(secret.as_bytes()),
            dec: DecodingKey::from_secret(secret.as_bytes()),
            access_hours,
            refresh_hours,
        }
    }

    pub fn sign_access(
        &self,
        user_id: i64,
        username: &str,
        token_version: i64,
    ) -> Result<String, JwtError> {
        self.sign(
            user_id,
            username,
            TokenType::Access,
            self.access_hours,
            token_version,
        )
    }

    pub fn sign_refresh(
        &self,
        user_id: i64,
        username: &str,
        token_version: i64,
    ) -> Result<String, JwtError> {
        Ok(self
            .sign_refresh_with_jti(user_id, username, token_version)?
            .0)
    }

    /// 签发 refresh token 并返回其 jti，供「一次性轮换」记录到 sys_user.refresh_jti。
    pub fn sign_refresh_with_jti(
        &self,
        user_id: i64,
        username: &str,
        token_version: i64,
    ) -> Result<(String, String), JwtError> {
        self.sign_full(
            user_id,
            username,
            TokenType::Refresh,
            self.refresh_hours,
            token_version,
        )
    }

    fn sign(
        &self,
        user_id: i64,
        username: &str,
        typ: TokenType,
        hours: i64,
        token_version: i64,
    ) -> Result<String, JwtError> {
        Ok(self
            .sign_full(user_id, username, typ, hours, token_version)?
            .0)
    }

    /// 签发并返回 (token, jti)。
    fn sign_full(
        &self,
        user_id: i64,
        username: &str,
        typ: TokenType,
        hours: i64,
        token_version: i64,
    ) -> Result<(String, String), JwtError> {
        let now = Utc::now();
        let jti = uuid_v7_string();
        let claims = Claims {
            sub: username.into(),
            uid: user_id,
            typ,
            iat: now.timestamp(),
            exp: (now + Duration::hours(hours)).timestamp(),
            jti: jti.clone(),
            tv: token_version,
        };
        let token = encode(&Header::default(), &claims, &self.enc)?;
        Ok((token, jti))
    }

    pub fn verify(&self, token: &str) -> Result<Claims, JwtError> {
        let data = decode::<Claims>(token, &self.dec, &Validation::default())?;
        Ok(data.claims)
    }
}

fn uuid_v7_string() -> String {
    // 简单使用 v4，避免引入额外依赖；后续切 v7
    use rand::RngCore;
    let mut bytes = [0u8; 16];
    rand::thread_rng().fill_bytes(&mut bytes);
    format!(
        "{:02x}{:02x}{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}",
        bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7],
        bytes[8], bytes[9], bytes[10], bytes[11], bytes[12], bytes[13], bytes[14], bytes[15],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn provider() -> JwtTokenProvider {
        JwtTokenProvider::new("test-secret-test-secret-test-secret-test", 1, 24)
    }

    // ── 原有往返测试（保留）──────────────────────────────────────────
    #[test]
    fn sign_and_verify_roundtrip() {
        let p = provider();
        let token = p.sign_access(42, "alice", 7).unwrap();
        let claims = p.verify(&token).unwrap();
        assert_eq!(claims.sub, "alice");
        assert_eq!(claims.uid, 42);
        assert_eq!(claims.typ, TokenType::Access);
        assert_eq!(claims.tv, 7);

        // refresh token 同样写入 tv，且类型为 Refresh
        let rt = p.sign_refresh(42, "alice", 7).unwrap();
        let rc = p.verify(&rt).unwrap();
        assert_eq!(rc.typ, TokenType::Refresh);
        assert_eq!(rc.tv, 7);
    }

    // ── access 与 refresh 的 typ 字段互不混淆 ──────────────────────
    #[test]
    fn access_and_refresh_types_are_distinct() {
        let p = provider();
        let at = p.sign_access(1, "bob", 0).unwrap();
        let rt = p.sign_refresh(1, "bob", 0).unwrap();

        let ac = p.verify(&at).unwrap();
        let rc = p.verify(&rt).unwrap();

        assert_eq!(ac.typ, TokenType::Access);
        assert_eq!(rc.typ, TokenType::Refresh);
        // 两种 token 的 jti 应当不同（各自独立生成）
        assert_ne!(ac.jti, rc.jti);
    }

    // ── token_version（tv）被正确写入并读回 ──────────────────────────
    #[test]
    fn token_version_is_preserved() {
        let p = provider();
        for tv in [0i64, 1, 999, i64::MAX] {
            let tok = p.sign_access(10, "user", tv).unwrap();
            let c = p.verify(&tok).unwrap();
            assert_eq!(c.tv, tv, "tv={tv} 未正确写入/读回");
        }
    }

    // ── sign_refresh_with_jti：返回的 jti 与 claims.jti 一致 ────────
    #[test]
    fn sign_refresh_with_jti_matches_claims_jti() {
        let p = provider();
        let (token, jti) = p.sign_refresh_with_jti(5, "carol", 3).unwrap();
        let claims = p.verify(&token).unwrap();
        assert_eq!(
            claims.jti, jti,
            "sign_refresh_with_jti 返回的 jti 与 claims.jti 不一致"
        );
        assert_eq!(claims.typ, TokenType::Refresh);
        assert_eq!(claims.uid, 5);
        assert_eq!(claims.tv, 3);
    }

    // ── 每次签发都生成不同 jti（防 jti 固化 bug）────────────────────
    #[test]
    fn each_token_has_unique_jti() {
        let p = provider();
        let (_, jti1) = p.sign_refresh_with_jti(1, "x", 0).unwrap();
        let (_, jti2) = p.sign_refresh_with_jti(1, "x", 0).unwrap();
        assert_ne!(jti1, jti2, "连续两次签发的 jti 不应相同");
    }

    // ── 用错误 secret 验签应失败 ────────────────────────────────────
    #[test]
    fn verify_with_wrong_secret_fails() {
        let p1 = provider();
        let p2 = JwtTokenProvider::new("other-secret-other-secret-other-secret", 1, 24);

        let token = p1.sign_access(1, "u", 0).unwrap();
        assert!(p2.verify(&token).is_err(), "错误 secret 不应验签成功");
    }

    // ── 已过期 token 验签应失败 ──────────────────────────────────────
    // 用 hours=0 生成"已过期（exp == iat）"token 再验证
    #[test]
    fn expired_token_fails_verification() {
        // 用 hours=-1 构造已明确过期的 token（exp 在过去 1 小时）
        let p_expired = JwtTokenProvider::new("test-secret-test-secret-test-secret-test", -1, -1);
        let expired_token = p_expired.sign_access(1, "u", 0).unwrap();
        // 用正常 provider 验签（同 secret，但 exp 已过）
        let verifier = provider();
        assert!(
            verifier.verify(&expired_token).is_err(),
            "已过期 token 不应通过验证"
        );
    }

    // ── 篡改 token payload 后验签应失败 ──────────────────────────────
    #[test]
    fn tampered_token_fails_verification() {
        let p = provider();
        let token = p.sign_access(1, "u", 0).unwrap();
        // JWT 由三段 base64 组成，把最后一段（签名）改掉一个字符
        let mut parts: Vec<&str> = token.splitn(3, '.').collect();
        assert_eq!(parts.len(), 3);
        let mut sig = parts[2].to_string();
        // 翻转最后一个字符
        let last = sig.pop().unwrap_or('A');
        sig.push(if last == 'A' { 'B' } else { 'A' });
        parts[2] = Box::leak(sig.into_boxed_str());
        let bad_token = parts.join(".");
        assert!(p.verify(&bad_token).is_err(), "篡改签名后不应验签成功");
    }
}
