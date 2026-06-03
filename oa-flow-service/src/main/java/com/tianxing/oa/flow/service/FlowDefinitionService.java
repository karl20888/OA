package com.tianxing.oa.flow.service;

import org.flowable.engine.RepositoryService;
import org.flowable.engine.repository.Deployment;
import org.flowable.engine.repository.ProcessDefinition;
import org.springframework.stereotype.Service;

import java.io.ByteArrayInputStream;
import java.nio.charset.StandardCharsets;
import java.util.*;
import java.util.stream.Collectors;

@Service
public class FlowDefinitionService {

    private final RepositoryService repo;

    public FlowDefinitionService(RepositoryService repo) {
        this.repo = repo;
    }

    /** 列出当前激活的最新版本流程定义。 */
    public List<Map<String, Object>> list(String category, String keyword) {
        var q = repo.createProcessDefinitionQuery().latestVersion().active();
        if (category != null && !category.isEmpty()) q.processDefinitionCategory(category);
        if (keyword  != null && !keyword.isEmpty())  q.processDefinitionNameLike("%" + keyword + "%");
        return q.orderByProcessDefinitionKey().asc().list().stream()
                .map(this::toMap).collect(Collectors.toList());
    }

    /** 按 key 取最新激活版本。 */
    public Map<String, Object> getByKey(String key) {
        ProcessDefinition pd = repo.createProcessDefinitionQuery()
                .processDefinitionKey(key)
                .latestVersion()
                .singleResult();
        if (pd == null) return null;
        Map<String, Object> m = toMap(pd);
        m.put("bpmnXml", loadBpmnXml(pd));
        return m;
    }

    /** 部署 BPMN（XML 字符串）。 */
    public Map<String, Object> deploy(String name, String category, String bpmnXml) {
        Objects.requireNonNull(bpmnXml, "bpmnXml is required");
        Deployment dep = repo.createDeployment()
                .name(name == null ? "ad-hoc" : name)
                .category(category == null ? "biz" : category)
                .addInputStream("flow.bpmn20.xml",
                        new ByteArrayInputStream(bpmnXml.getBytes(StandardCharsets.UTF_8)))
                .deploy();

        ProcessDefinition pd = repo.createProcessDefinitionQuery()
                .deploymentId(dep.getId())
                .singleResult();

        Map<String, Object> out = new LinkedHashMap<>();
        out.put("deploymentId", dep.getId());
        if (pd != null) {
            out.put("processDefinitionId", pd.getId());
            out.put("processKey",          pd.getKey());
            out.put("name",                pd.getName());
            out.put("version",             pd.getVersion());
        }
        return out;
    }

    private String loadBpmnXml(ProcessDefinition pd) {
        try (var in = repo.getResourceAsStream(pd.getDeploymentId(), pd.getResourceName())) {
            if (in == null) return null;
            return new String(in.readAllBytes(), StandardCharsets.UTF_8);
        } catch (Exception e) {
            return null;
        }
    }

    private Map<String, Object> toMap(ProcessDefinition pd) {
        Map<String, Object> m = new LinkedHashMap<>();
        m.put("id",          pd.getId());
        m.put("key",         pd.getKey());
        m.put("name",        pd.getName());
        m.put("category",    pd.getCategory());
        m.put("description", pd.getDescription());
        m.put("version",     pd.getVersion());
        m.put("deploymentId",pd.getDeploymentId());
        m.put("resourceName",pd.getResourceName());
        m.put("suspended",   pd.isSuspended());
        return m;
    }
}
