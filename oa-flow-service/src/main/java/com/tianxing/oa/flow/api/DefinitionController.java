package com.tianxing.oa.flow.api;

import com.tianxing.oa.flow.service.FlowDefinitionService;
import org.springframework.web.bind.annotation.*;

import java.util.HashMap;
import java.util.List;
import java.util.Map;

/**
 * 流程定义 REST API。
 *
 * 通过 application.yml 的 context-path=/api，实际路径前缀 = /api/internal/v1/flow-engine
 */
@RestController
@RequestMapping("/internal/v1/flow-engine")
public class DefinitionController {

    private final FlowDefinitionService svc;

    public DefinitionController(FlowDefinitionService svc) {
        this.svc = svc;
    }

    @GetMapping("/definitions")
    public List<Map<String, Object>> list(@RequestParam(required = false) String category,
                                          @RequestParam(required = false) String keyword) {
        return svc.list(category, keyword);
    }

    @GetMapping("/definitions/{key}")
    public Map<String, Object> get(@PathVariable String key) {
        Map<String, Object> r = svc.getByKey(key);
        if (r == null) {
            Map<String, Object> err = new HashMap<>();
            err.put("error", "not_found");
            err.put("key",   key);
            return err;
        }
        return r;
    }

    @PostMapping("/deployments")
    public Map<String, Object> deploy(@RequestBody DeployRequest req) {
        return svc.deploy(req.getName(), req.getCategory(), req.getBpmnXml());
    }

    public static class DeployRequest {
        private String name;
        private String category;
        private String bpmnXml;
        public String getName()        { return name; }
        public void   setName(String v){ this.name = v; }
        public String getCategory()        { return category; }
        public void   setCategory(String v){ this.category = v; }
        public String getBpmnXml()        { return bpmnXml; }
        public void   setBpmnXml(String v){ this.bpmnXml = v; }
    }
}
