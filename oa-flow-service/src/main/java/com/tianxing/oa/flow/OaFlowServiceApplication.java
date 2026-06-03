package com.tianxing.oa.flow;

import org.springframework.boot.SpringApplication;
import org.springframework.boot.autoconfigure.SpringBootApplication;

@SpringBootApplication
public class OaFlowServiceApplication {

    public static void main(String[] args) {
        SpringApplication.run(OaFlowServiceApplication.class, args);
        System.out.println("\n========================================");
        System.out.println("  天行 OA 流程子服务（Java + Flowable）已启动");
        System.out.println("  Internal API: http://127.0.0.1:8081/api/internal/v1/flow-engine/healthz");
        System.out.println("  Actuator:     http://127.0.0.1:8081/actuator/health");
        System.out.println("========================================\n");
    }
}
