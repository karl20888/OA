package com.tianxing.oa.flow.security;

import org.slf4j.Logger;
import org.slf4j.LoggerFactory;
import org.springframework.beans.factory.InitializingBean;
import org.springframework.beans.factory.annotation.Value;
import org.springframework.context.annotation.Profile;
import org.springframework.stereotype.Component;

/**
 * 弱/占位密钥启动守卫（对齐 Rust {@code oa-bin guard_secrets}）。
 *
 * <p>仅在 {@code prod} profile 生效（{@link Profile @Profile("prod")}）：若服务间内部令牌
 * {@code oa.internal.token}（== Rust {@code flow.service_token} == {@code OA_INTERNAL_TOKEN}）
 * 或共享 JWT secret {@code oa.jwt.secret} 仍是弱/占位值，则 {@link #afterPropertiesSet()}
 * 抛异常，拒绝启动并打印明确原因。
 *
 * <p>判据与 Rust 侧对称：
 * <ul>
 *   <li>token：空 / 长度 &lt; 16 / 含 {@code dev-only} / {@code dev-secret} / {@code please-change}；</li>
 *   <li>secret：空 / 长度 &lt; 32 / 含 {@code please-change} / {@code dev-secret}。</li>
 * </ul>
 *
 * <p>dev profile 因 {@code @Profile("prod")} 根本不会实例化本 Bean，H2 内存库 + 默认占位值照常启动，
 * 完全不受影响。本类只加守卫，不改既有鉴权逻辑（见 {@link JwtAuthFilter}）。
 */
@Component
@Profile("prod")
public class SecretsGuard implements InitializingBean {

    private static final Logger log = LoggerFactory.getLogger(SecretsGuard.class);

    private final String internalToken;
    private final String jwtSecret;

    public SecretsGuard(
            @Value("${oa.internal.token:}") String internalToken,
            @Value("${oa.jwt.secret:}") String jwtSecret) {
        this.internalToken = internalToken;
        this.jwtSecret = jwtSecret;
    }

    @Override
    public void afterPropertiesSet() {
        if (isWeakToken(internalToken)) {
            throw new IllegalStateException(
                    "生产 profile(prod) 检测到弱/占位 oa.internal.token，拒绝启动。"
                            + "请通过环境变量 OA_INTERNAL_TOKEN 注入 ≥16 位随机令牌，"
                            + "且须与 Rust flow.service_token(OA__FLOW__SERVICE_TOKEN) 同值。");
        }
        if (isWeakSecret(jwtSecret)) {
            throw new IllegalStateException(
                    "生产 profile(prod) 检测到弱/占位 oa.jwt.secret，拒绝启动。"
                            + "请通过环境变量注入 ≥32 位随机密钥，且须与 Rust jwt.secret(OA__JWT__SECRET) 同值。");
        }
        log.info("✅ SecretsGuard 通过：oa.internal.token / oa.jwt.secret 均非弱/占位值（prod profile）。");
    }

    /** token 弱判据：空 / 长度 < 16 / 含 dev-only / dev-secret / please-change。 */
    static boolean isWeakToken(String token) {
        return token == null
                || token.length() < 16
                || token.contains("dev-only")
                || token.contains("dev-secret")
                || token.contains("please-change");
    }

    /** secret 弱判据：空 / 长度 < 32 / 含 please-change / dev-secret。 */
    static boolean isWeakSecret(String secret) {
        return secret == null
                || secret.length() < 32
                || secret.contains("please-change")
                || secret.contains("dev-secret");
    }
}
