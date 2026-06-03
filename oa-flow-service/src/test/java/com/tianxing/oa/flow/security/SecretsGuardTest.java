package com.tianxing.oa.flow.security;

import org.junit.jupiter.api.Test;

import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;

/**
 * {@link SecretsGuard} 弱口令判据单测（不起 Spring 上下文，纯逻辑校验）。
 *
 * <p>对齐 Rust {@code oa-bin guard_secrets}：验证 dev 默认占位值会被判为弱（prod 下应拒绝），
 * 而真实强随机值放行；并验证 prod 守卫在弱令牌时确实抛异常拒绝启动。
 *
 * <p>本测试与 {@link SecretsGuard} 同包，以访问其包级私有判据方法，无需为测试放宽生产可见性。
 */
class SecretsGuardTest {

    /** dev 默认 token（application.yml: ${OA_INTERNAL_TOKEN:dev-only-shared-token}）应判为弱。 */
    @Test
    void devDefaultTokenIsWeak() {
        assertTrue(SecretsGuard.isWeakToken("dev-only-shared-token"), "dev 默认 token 应判为弱");
        assertTrue(SecretsGuard.isWeakToken(""), "空 token 应判为弱");
        assertTrue(SecretsGuard.isWeakToken(null), "null token 应判为弱");
        assertTrue(SecretsGuard.isWeakToken("short"), "长度<16 应判为弱");
        assertTrue(SecretsGuard.isWeakToken("please-change-this-token-now"), "含 please-change 应判为弱");
    }

    /** dev 默认 jwt.secret（含 dev-secret/please-change）应判为弱。 */
    @Test
    void devDefaultSecretIsWeak() {
        assertTrue(
                SecretsGuard.isWeakSecret(
                        "tianxing-oa-dev-secret-please-change-in-prod-environment-do-not-use"),
                "dev 默认 secret 应判为弱");
        assertTrue(SecretsGuard.isWeakSecret(""), "空 secret 应判为弱");
        assertTrue(SecretsGuard.isWeakSecret(null), "null secret 应判为弱");
        assertTrue(SecretsGuard.isWeakSecret("0123456789abcdef0123456789abcde"), "长度<32 应判为弱");
    }

    /** 真实强随机值应放行（≥阈值且不含占位关键字）。 */
    @Test
    void strongSecretsPass() {
        assertFalse(
                SecretsGuard.isWeakToken("Z7q3K9mP2sV8xR1tW5nB4cL6"),
                "16+ 位随机 token 应放行");
        assertFalse(
                SecretsGuard.isWeakSecret(
                        "Z7q3K9mP2sV8xR1tW5nB4cL6jH0dF2gA9eU3iO8yT1pQ"),
                "32+ 位随机 secret 应放行");
    }

    /** prod 守卫：弱 token 应抛异常拒绝启动。 */
    @Test
    void guardRejectsWeakTokenInProd() {
        SecretsGuard guard = new SecretsGuard(
                "dev-only-shared-token",
                "Z7q3K9mP2sV8xR1tW5nB4cL6jH0dF2gA9eU3iO8yT1pQ");
        assertThrows(IllegalStateException.class, guard::afterPropertiesSet);
    }

    /** prod 守卫：弱 secret 应抛异常拒绝启动。 */
    @Test
    void guardRejectsWeakSecretInProd() {
        SecretsGuard guard = new SecretsGuard(
                "Z7q3K9mP2sV8xR1tW5nB4cL6",
                "tianxing-oa-dev-secret-please-change-in-prod-environment-do-not-use");
        assertThrows(IllegalStateException.class, guard::afterPropertiesSet);
    }

    /** prod 守卫：双强值应通过（不抛异常）。 */
    @Test
    void guardPassesWithStrongSecrets() {
        SecretsGuard guard = new SecretsGuard(
                "Z7q3K9mP2sV8xR1tW5nB4cL6",
                "Z7q3K9mP2sV8xR1tW5nB4cL6jH0dF2gA9eU3iO8yT1pQ");
        guard.afterPropertiesSet();
    }
}
