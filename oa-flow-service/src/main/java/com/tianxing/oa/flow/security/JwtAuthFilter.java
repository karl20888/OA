package com.tianxing.oa.flow.security;

import io.jsonwebtoken.Claims;
import io.jsonwebtoken.Jwts;
import io.jsonwebtoken.security.Keys;
import org.flowable.common.engine.impl.identity.Authentication;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;
import org.springframework.beans.factory.annotation.Value;
import org.springframework.stereotype.Component;
import org.springframework.web.filter.OncePerRequestFilter;

import javax.crypto.SecretKey;
import javax.servlet.FilterChain;
import javax.servlet.ServletException;
import javax.servlet.http.HttpServletRequest;
import javax.servlet.http.HttpServletResponse;
import java.io.IOException;
import java.nio.charset.StandardCharsets;

/**
 * 内部端点鉴权过滤器（①-4）。
 *
 * <p>职责一：复用 Rust 主体签发的 HS256 access token（共享 secret），解出 uid / sub
 * 写入 {@link CurrentUser}，下游业务直接读。
 *
 * <p>职责二（①-4 新增）：对受保护的 {@code /api/internal/v1/flow-engine/**}（healthz 除外）
 * 强制鉴权——无有效凭证一律返回 401，不再放行。凭证满足以下任一即可：
 * <ul>
 *   <li>合法 JWT（Rust 网关透传的用户 Authorization，jjwt 校验通过）；或</li>
 *   <li>合法 {@code X-Internal-Token}（== 配置的 {@code oa.internal.token} == Rust
 *       {@code flow.service_token}），用于流程执行期无用户上下文的纯系统调用。</li>
 * </ul>
 * 这样：带用户 JWT 的正常审批调用照常；纯系统调用走 X-Internal-Token；
 * 裸连 8081 无任何凭证 → 401。
 *
 * <p>非受保护路径（actuator/prometheus、Flowable 内部等）行为不变：尽力解析 JWT 后放行。
 */
@Component
public class JwtAuthFilter extends OncePerRequestFilter {

    private static final Logger log = LoggerFactory.getLogger(JwtAuthFilter.class);
    private static final String BEARER = "Bearer ";
    /** 受保护前缀（含 context-path /api）。 */
    private static final String PROTECTED_PREFIX = "/api/internal/v1/flow-engine/";

    private final SecretKey key;
    private final String internalToken;

    public JwtAuthFilter(
            @Value("${oa.jwt.secret}") String secret,
            @Value("${oa.internal.token:}") String internalToken) {
        this.key = Keys.hmacShaKeyFor(secret.getBytes(StandardCharsets.UTF_8));
        this.internalToken = internalToken;
    }

    @Override
    protected void doFilterInternal(HttpServletRequest req, HttpServletResponse resp, FilterChain chain)
            throws ServletException, IOException {
        try {
            // 凭证一：解析 JWT（成功则写入 CurrentUser），失败仅记日志、jwtValid=false。
            boolean jwtValid = false;
            String header = req.getHeader("Authorization");
            if (header != null && header.startsWith(BEARER)) {
                String token = header.substring(BEARER.length()).trim();
                try {
                    Claims claims = Jwts.parserBuilder()
                            .setSigningKey(key)
                            .build()
                            .parseClaimsJws(token)
                            .getBody();
                    // 仅 access token 可操作流程引擎；refresh token 即便验签通过也拒绝（typ 序列化为小写）。
                    String typ = claims.get("typ", String.class);
                    if (!"access".equals(typ)) {
                        log.debug("JWT typ={} 非 access，拒绝该凭证操作流程引擎", typ);
                    } else {
                        Long userId = claims.get("uid", Long.class);
                        if (userId == null) {
                            Number n = claims.get("uid", Number.class);
                            userId = (n != null ? n.longValue() : null);
                        }
                        String username = claims.getSubject();
                        CurrentUser.set(new CurrentUser.UserContext(userId, username));
                        // 同步设置 Flowable 操作人（数字 uid 字符串形式）：addComment/历史 actor 据此落库
                        // Comment.userId，使前端「审批意见」能按数字 id 解析作者姓名。仅在有 uid 时设，
                        // 避免给匿名/无 uid 凭证写入脏操作人；务必在 finally 清理，防 servlet 线程池复用串号。
                        if (userId != null) {
                            Authentication.setAuthenticatedUserId(String.valueOf(userId));
                        }
                        jwtValid = true;
                    }
                } catch (Exception ex) {
                    log.debug("JWT 解析失败: {}", ex.toString());
                }
            }

            // 受保护端点强制鉴权（healthz 白名单匿名放行）。
            if (isProtected(req) && !isHealthz(req)) {
                String xToken = req.getHeader("X-Internal-Token");
                boolean internalTokenValid = internalToken != null && !internalToken.isEmpty()
                        && internalToken.equals(xToken);
                if (!jwtValid && !internalTokenValid) {
                    resp.setStatus(HttpServletResponse.SC_UNAUTHORIZED);
                    resp.setContentType("application/json;charset=UTF-8");
                    resp.getWriter().write(
                            "{\"code\":2001,\"message\":\"unauthorized: missing or invalid credential\",\"data\":null}");
                    return;
                }
            }

            chain.doFilter(req, resp);
        } finally {
            CurrentUser.clear();
            // 清理 Flowable thread-local 操作人，防止 servlet 线程池复用导致跨请求串号 / 登出后泄漏。
            Authentication.setAuthenticatedUserId(null);
        }
    }

    private static boolean isProtected(HttpServletRequest req) {
        String uri = req.getRequestURI();
        return uri != null && uri.startsWith(PROTECTED_PREFIX);
    }

    private static boolean isHealthz(HttpServletRequest req) {
        String uri = req.getRequestURI();
        return uri != null && uri.endsWith("/healthz");
    }
}
