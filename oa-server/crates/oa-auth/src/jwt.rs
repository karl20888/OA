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

/// 验证码有效期（秒）：短过期 + 前端每次刷新换新 token，缓解无状态 token 的重放。
const CAPTCHA_TTL_SECS: i64 = 120;

/// 验证码 token 的 claims：与 [`Claims`] 完全独立——只承载验证码答案与过期，
/// 不含 uid/typ/jti/tv，故 captcha token 与 access/refresh token 因结构不同无法互相冒充。
#[derive(Debug, Clone, Serialize, Deserialize)]
struct CaptchaClaims {
    /// 固定为 "captcha"，标识用途
    sub: String,
    /// 答案的 keyed SHA-256 摘要（hex）——明文答案不入 token，无 secret 无法逆推。
    digest: String,
    /// 签发时间（秒）
    iat: i64,
    /// 过期时间（秒）
    exp: i64,
}

#[derive(Clone)]
pub struct JwtTokenProvider {
    enc: EncodingKey,
    dec: DecodingKey,
    /// 原始 secret 字节：仅用于验证码答案的 keyed 摘要（captcha digest）。
    secret: Vec<u8>,
    access_hours: i64,
    refresh_hours: i64,
}

impl JwtTokenProvider {
    pub fn new(secret: &str, access_hours: i64, refresh_hours: i64) -> Self {
        Self {
            enc: EncodingKey::from_secret(secret.as_bytes()),
            dec: DecodingKey::from_secret(secret.as_bytes()),
            secret: secret.as_bytes().to_vec(),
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

    /// 签发验证码 token：承载小写答案 `code`，默认 120 秒过期，复用同一 enc key。
    pub fn sign_captcha(&self, code: &str) -> Result<String, JwtError> {
        self.sign_captcha_ttl(code, CAPTCHA_TTL_SECS)
    }

    /// 内部：以指定 ttl 签发验证码 token（测试用负 ttl 构造过期 token）。
    fn sign_captcha_ttl(&self, code: &str, ttl_secs: i64) -> Result<String, JwtError> {
        let now = Utc::now();
        let claims = CaptchaClaims {
            sub: "captcha".into(),
            // 只存答案的 keyed 摘要，明文答案不入 token。
            digest: crate::captcha::digest(&self.secret, &code.to_ascii_lowercase()),
            iat: now.timestamp(),
            exp: (now + Duration::seconds(ttl_secs)).timestamp(),
        };
        encode(&Header::default(), &claims, &self.enc)
    }

    /// 校验验证码 token：验签 + 验 exp（失败返回 `Err`），再以 keyed 摘要比对用户输入
    /// （忽略大小写与首尾空白）。`Ok(true)` 答案匹配，`Ok(false)` 答案不符。
    pub fn verify_captcha(&self, token: &str, input: &str) -> Result<bool, JwtError> {
        // 默认 leeway 为 60s，会把 120s 有效期实际放大到 ~180s；验证码讲求短时效，
        // 收紧到 5s（仅容忍轻微时钟偏移），同时缩小重放窗口。
        let mut validation = Validation::default();
        validation.leeway = 5;
        let data = decode::<CaptchaClaims>(token, &self.dec, &validation)?;
        let want = crate::captcha::digest(&self.secret, &input.trim().to_ascii_lowercase());
        Ok(want == data.claims.digest)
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

    // ── 验证码 token：忽略大小写/空白比对，错答案返回 Ok(false) ───────
    #[test]
    fn captcha_sign_then_verify_matches_case_insensitive() {
        let p = provider();
        let token = p.sign_captcha("ab3k").unwrap();
        assert_eq!(p.verify_captcha(&token, "ab3k"), Ok(true), "答案应匹配");
        assert_eq!(p.verify_captcha(&token, "AB3K"), Ok(true), "应忽略大小写");
        assert_eq!(
            p.verify_captcha(&token, " ab3k "),
            Ok(true),
            "应忽略首尾空白"
        );
        assert_eq!(
            p.verify_captcha(&token, "zzzz"),
            Ok(false),
            "错答案应返回 false"
        );
    }

    // ── 安全：token 因答案而异，且只认自己的答案（摘要确实嵌入 token）──
    #[test]
    fn captcha_tokens_differ_by_answer() {
        let p = provider();
        // 同一时刻、不同答案 → digest 不同 → token 不同
        let t1 = p.sign_captcha_ttl("aaaa", 120).unwrap();
        let t2 = p.sign_captcha_ttl("bbbb", 120).unwrap();
        assert_ne!(t1, t2, "不同答案应产生不同 token");
        assert_eq!(p.verify_captcha(&t1, "aaaa"), Ok(true), "t1 只认 aaaa");
        assert_eq!(p.verify_captcha(&t1, "bbbb"), Ok(false), "t1 不认 bbbb");
    }

    // ── 验证码 token：错误 secret 验签失败 ──────────────────────────
    #[test]
    fn captcha_verify_with_wrong_secret_fails() {
        let p1 = provider();
        let p2 = JwtTokenProvider::new("other-secret-other-secret-other-secret", 1, 24);
        let token = p1.sign_captcha("ab3k").unwrap();
        assert!(
            p2.verify_captcha(&token, "ab3k").is_err(),
            "错误 secret 不应验签成功"
        );
    }

    // ── 验证码 token：过期后验签失败 ────────────────────────────────
    #[test]
    fn captcha_expired_token_fails() {
        let p = provider();
        // ttl 远小于 leeway(5s) → 确定过期
        let token = p.sign_captcha_ttl("ab3k", -30).unwrap();
        assert!(
            p.verify_captcha(&token, "ab3k").is_err(),
            "过期验证码不应通过"
        );
    }

    // ── 安全隔离：access token 因结构不同不能冒充验证码 token ────────
    #[test]
    fn access_token_cannot_be_used_as_captcha() {
        let p = provider();
        let at = p.sign_access(1, "u", 0).unwrap();
        // access token 缺少 digest 字段 → 反序列化为 CaptchaClaims 失败
        assert!(
            p.verify_captcha(&at, "x").is_err(),
            "access token 不应被当作验证码 token"
        );
    }
}
