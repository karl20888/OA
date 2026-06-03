package com.tianxing.oa.flow.api;

import org.flowable.engine.ProcessEngine;
import org.flowable.engine.RepositoryService;
import org.springframework.web.bind.annotation.GetMapping;
import org.springframework.web.bind.annotation.RequestMapping;
import org.springframework.web.bind.annotation.RestController;

import java.time.Instant;
import java.util.HashMap;
import java.util.Map;

@RestController
@RequestMapping("/internal/v1/flow-engine")
public class FlowEngineInternalController {

    private final ProcessEngine processEngine;
    private final RepositoryService repositoryService;

    public FlowEngineInternalController(ProcessEngine processEngine, RepositoryService repositoryService) {
        this.processEngine = processEngine;
        this.repositoryService = repositoryService;
    }

    @GetMapping("/healthz")
    public Map<String, Object> healthz() {
        Map<String, Object> body = new HashMap<>();
        body.put("status", "ok");
        body.put("service", "oa-flow-service");
        body.put("engine", processEngine.getName());
        body.put("flowableVersion", ProcessEngine.VERSION);
        body.put("deployments", repositoryService.createDeploymentQuery().count());
        body.put("processDefinitions", repositoryService.createProcessDefinitionQuery().count());
        body.put("timestamp", Instant.now().toEpochMilli());
        return body;
    }
}
