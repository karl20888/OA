package com.tianxing.oa.flow.integration;

import org.slf4j.Logger;
import org.slf4j.LoggerFactory;
import org.springframework.beans.factory.annotation.Value;
import org.springframework.http.HttpEntity;
import org.springframework.http.HttpHeaders;
import org.springframework.http.MediaType;
import org.springframework.scheduling.annotation.EnableScheduling;
import org.springframework.scheduling.annotation.Scheduled;
import org.springframework.stereotype.Component;
import org.springframework.web.client.RestTemplate;

import javax.annotation.PreDestroy;
import java.util.LinkedHashMap;
import java.util.Map;
import java.util.concurrent.ConcurrentLinkedQueue;

/**
 * 流程事件发布器。
 *
 * 策略：
 * - publish() 把事件入队（O(1)，不阻塞业务事务）
 * - 定时任务（@Scheduled fixedDelay）批量推送到 Rust `/api/v1/internal/flow-events`
 * - Rust 端落 `flow_outbox` 表
 * - 推送失败的事件保留在内存队列，下次重试（"至少一次"语义）
 *
 * W4 阶段：内存队列；上线前升级为 Java 端 `flow_outbox` 表 + RabbitMQ。
 */
@Component
@EnableScheduling
public class FlowEventPublisher {

    private static final Logger log = LoggerFactory.getLogger(FlowEventPublisher.class);

    /** 内存队列上限：超限丢最旧并告警，防止 Rust 长时间不可达时内存无界膨胀。 */
    private static final int MAX_QUEUE = 10_000;

    private final RestTemplate http;
    private final String orgBaseUrl;
    /** 服务间内部令牌（== Rust flow.service_token），随推送带 X-Internal-Token。 */
    private final String internalToken;
    private final ConcurrentLinkedQueue<Pending> queue = new ConcurrentLinkedQueue<>();

    public FlowEventPublisher(RestTemplate http,
                              @Value("${oa.org.base-url}") String orgBaseUrl,
                              @Value("${oa.internal.token:}") String internalToken) {
        this.http          = http;
        this.orgBaseUrl    = orgBaseUrl;
        this.internalToken = internalToken;
    }

    public void publish(String routingKey, Map<String, Object> payload) {
        log.info("[flow-event] enqueue routing={} payload={}", routingKey, payload);
        queue.offer(new Pending(routingKey, payload));
        // 上限保护：超出则丢弃最旧事件（队首），避免下游长时间不可达时内存膨胀。
        while (queue.size() > MAX_QUEUE) {
            Pending dropped = queue.poll();
            if (dropped == null) break;
            log.warn("[flow-event] 队列超上限 {}，丢弃最旧事件 routing={}", MAX_QUEUE, dropped.routingKey);
        }
    }

    /** 每 2 秒批量投递；失败的留在队列等下次。 */
    @Scheduled(fixedDelay = 2000L, initialDelay = 3000L)
    public void drain() {
        if (queue.isEmpty()) return;
        int sent = 0, fail = 0;
        // 一次最多吃 50 个，避免 starvation
        for (int i = 0; i < 50; i++) {
            Pending p = queue.poll();
            if (p == null) break;
            if (push(p)) {
                sent++;
            } else {
                queue.offer(p);   // 失败重回队尾
                fail++;
                if (fail >= 3) break; // 连续失败就暂停本轮，等下次
            }
        }
        if (sent > 0 || fail > 0) {
            log.info("[flow-event] drained sent={} fail={} pending={}", sent, fail, queue.size());
        }
    }

    private boolean push(Pending p) {
        try {
            Map<String, Object> body = new LinkedHashMap<>();
            body.put("routingKey", p.routingKey);
            body.put("payload",    p.payload);

            HttpHeaders headers = new HttpHeaders();
            headers.setContentType(MediaType.APPLICATION_JSON);
            // 服务间令牌：推送为系统上下文（无用户 JWT），Rust /internal/* 据此放行
            if (internalToken != null && !internalToken.isEmpty()) {
                headers.set("X-Internal-Token", internalToken);
            }

            http.postForObject(
                    orgBaseUrl + "/api/v1/internal/flow-events",
                    new HttpEntity<>(body, headers),
                    String.class
            );
            return true;
        } catch (Exception e) {
            log.warn("[flow-event] push 失败 routing={}: {}", p.routingKey, e.toString());
            return false;
        }
    }

    /**
     * 关闭前做一次同步 best-effort flush：尽力把队列里剩余事件投递出去，
     * 投递失败的记录丢失条数。短期加固——非完整持久化。
     * TODO 上线前升级为 Java 端 `flow_outbox` 表 + RabbitMQ，进程退出零丢失。
     */
    @PreDestroy
    public void onShutdown() {
        int remaining = queue.size();
        if (remaining == 0) {
            log.info("[flow-event] shutdown, queue empty");
            return;
        }
        log.info("[flow-event] shutdown, best-effort flush {} pending events", remaining);
        int sent = 0, lost = 0;
        Pending p;
        while ((p = queue.poll()) != null) {
            if (push(p)) {
                sent++;
            } else {
                lost++;
            }
        }
        if (lost > 0) {
            log.error("[flow-event] shutdown flush 完成 sent={} 丢失={}（下游不可达，事件未持久化已丢失）",
                    sent, lost);
        } else {
            log.info("[flow-event] shutdown flush 完成 sent={} 丢失=0", sent);
        }
    }

    private static final class Pending {
        final String routingKey;
        final Map<String, Object> payload;
        Pending(String r, Map<String, Object> p) { this.routingKey = r; this.payload = p; }
    }
}
