package com.tianxing.oa.flow.extension;

import com.tianxing.oa.flow.integration.OrgClient;
import org.flowable.bpmn.model.BpmnModel;
import org.flowable.bpmn.model.ExtensionElement;
import org.flowable.bpmn.model.FlowElement;
import org.flowable.bpmn.model.UserTask;
import org.flowable.engine.RepositoryService;
import org.springframework.stereotype.Component;

import java.util.ArrayList;
import java.util.Collections;
import java.util.LinkedHashSet;
import java.util.List;
import java.util.Map;

/**
 * 解析 BPMN userTask 上的 oa:cc 办结抄送扩展：
 *   <oa:cc type="role" value="hr_manager"/>
 *   <oa:cc type="user" value="1001"/>
 * type=role → 经 OrgClient 展开为该角色全部用户 id；type=user → 直接取 value。
 * 返回去重后的被抄送人 user_id 列表（供节点办结时并入 flow.task.completed 事件）。
 */
@Component
public class CcResolver {

    private final RepositoryService repository;
    private final OrgClient org;

    public CcResolver(RepositoryService repository, OrgClient org) {
        this.repository = repository;
        this.org = org;
    }

    public List<Long> resolveCc(String processDefinitionId, String activityId) {
        if (processDefinitionId == null || activityId == null) return Collections.emptyList();
        BpmnModel model = repository.getBpmnModel(processDefinitionId);
        if (model == null) return Collections.emptyList();
        FlowElement el = model.getFlowElement(activityId);
        if (!(el instanceof UserTask)) return Collections.emptyList();
        Map<String, List<ExtensionElement>> ext = ((UserTask) el).getExtensionElements();
        if (ext == null) return Collections.emptyList();
        List<ExtensionElement> ccs = ext.get("cc");
        if (ccs == null || ccs.isEmpty()) return Collections.emptyList();

        LinkedHashSet<Long> out = new LinkedHashSet<>();
        for (ExtensionElement e : ccs) {
            String type  = e.getAttributeValue(null, "type");
            String value = e.getAttributeValue(null, "value");
            if (value == null || value.isEmpty()) continue;
            if ("role".equalsIgnoreCase(type)) {
                out.addAll(org.resolve("role", null, value));
            } else { // user（缺省也按 user 处理）
                try {
                    out.add(Long.parseLong(value.trim()));
                } catch (NumberFormatException ignore) {
                    /* 非法 user id 跳过 */
                }
            }
        }
        return new ArrayList<>(out);
    }
}
