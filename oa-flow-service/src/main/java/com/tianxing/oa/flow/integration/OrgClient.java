package com.tianxing.oa.flow.integration;

import org.slf4j.Logger;
import org.slf4j.LoggerFactory;
import org.springframework.beans.factory.annotation.Value;
import org.springframework.http.HttpEntity;
import org.springframework.http.HttpHeaders;
import org.springframework.http.HttpMethod;
import org.springframework.http.MediaType;
import org.springframework.stereotype.Component;
import org.springframework.web.client.RestTemplate;

import java.util.*;

/**
 * Rust 主体内部 API 客户端。
 * 主调 POST /api/v1/internal/org/resolve 解析候选人。
 */
@Component
public class OrgClient {

    private static final Logger log = LoggerFactory.getLogger(OrgClient.class);

    private final RestTemplate http;
    private final String baseUrl;
    /** 服务间内部令牌（== Rust flow.service_token），随回调带 X-Internal-Token。 */
    private final String internalToken;

    public OrgClient(RestTemplate http,
                     @Value("${oa.org.base-url}") String baseUrl,
                     @Value("${oa.internal.token:}") String internalToken) {
        this.http          = http;
        this.baseUrl       = baseUrl;
        this.internalToken = internalToken;
    }

    /**
     * 解析候选人。
     *
     * @param kind        supervisor / dept_leader / top_leader / role / user / position
     * @param applicantId 申请人 ID（supervisor / dept_leader 必填）
     * @param ref         具体引用（role_code / user_id / position_code）
     * @return user_id 列表；至少一个（Rust 端保证兜底 super_admin）
     */
    @SuppressWarnings("unchecked")
    public List<Long> resolve(String kind, Long applicantId, String ref) {
        Map<String, Object> body = new LinkedHashMap<>();
        body.put("kind", kind);
        if (applicantId != null) body.put("applicantId", applicantId);
        if (ref != null)         body.put("ref", ref);

        HttpHeaders headers = new HttpHeaders();
        headers.setContentType(MediaType.APPLICATION_JSON);
        // 服务间令牌：流程执行期为系统上下文（无用户 JWT），Rust /internal/* 据此放行
        if (internalToken != null && !internalToken.isEmpty()) {
            headers.set("X-Internal-Token", internalToken);
        }

        String url = baseUrl + "/api/v1/internal/org/resolve";
        try {
            Map<String, Object> resp = http.exchange(
                    url, HttpMethod.POST,
                    new HttpEntity<>(body, headers),
                    Map.class
            ).getBody();
            if (resp == null) return Collections.emptyList();
            Map<String, Object> data = (Map<String, Object>) resp.get("data");
            if (data == null) return Collections.emptyList();
            Object ids = data.get("userIds");
            if (!(ids instanceof List)) return Collections.emptyList();
            List<Long> out = new ArrayList<>();
            for (Object o : (List<?>) ids) {
                if (o instanceof Number) out.add(((Number) o).longValue());
            }
            return out;
        } catch (Exception e) {
            log.warn("调 Rust /internal/org/resolve 失败 kind={}, applicantId={}, ref={}: {}",
                    kind, applicantId, ref, e.toString());
            return Collections.emptyList();
        }
    }

    /** 取候选人首个；空时返回 null。 */
    public Long resolveFirst(String kind, Long applicantId, String ref) {
        List<Long> ids = resolve(kind, applicantId, ref);
        return ids.isEmpty() ? null : ids.get(0);
    }
}
