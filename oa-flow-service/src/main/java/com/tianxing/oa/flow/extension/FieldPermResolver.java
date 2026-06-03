package com.tianxing.oa.flow.extension;

import org.flowable.bpmn.model.BpmnModel;
import org.flowable.bpmn.model.ExtensionElement;
import org.flowable.bpmn.model.FlowElement;
import org.flowable.bpmn.model.UserTask;
import org.flowable.engine.RepositoryService;
import org.springframework.stereotype.Component;

import java.util.*;

/**
 * 解析 BPMN userTask 节点上的 oa:fieldPerm 扩展元素：
 *   <userTask id="approval_supervisor" ...>
 *     <extensionElements>
 *       <oa:fieldPerm field="amount" mode="readonly"/>
 *       <oa:fieldPerm field="reason" mode="edit"/>
 *     </extensionElements>
 *   </userTask>
 *
 * - mode=readonly：该节点不允许修改该字段
 * - mode=edit / 未声明：允许修改
 *
 * 校验语义：complete 任务时，传入的 variables（被改字段）必须不在 readonly 集合内。
 */
@Component
public class FieldPermResolver {

    private final RepositoryService repository;

    public FieldPermResolver(RepositoryService repository) {
        this.repository = repository;
    }

    /** 取指定节点上的 readonly 字段集。 */
    public Set<String> readonlyFields(String processDefinitionId, String activityId) {
        if (processDefinitionId == null || activityId == null) return Collections.emptySet();
        BpmnModel model = repository.getBpmnModel(processDefinitionId);
        if (model == null) return Collections.emptySet();
        FlowElement el = model.getFlowElement(activityId);
        if (!(el instanceof UserTask)) return Collections.emptySet();
        UserTask ut = (UserTask) el;

        Set<String> out = new HashSet<>();
        Map<String, List<ExtensionElement>> ext = ut.getExtensionElements();
        if (ext == null) return out;
        List<ExtensionElement> perms = ext.get("fieldPerm");
        if (perms == null) return out;
        for (ExtensionElement e : perms) {
            String field = e.getAttributeValue(null, "field");
            String mode  = e.getAttributeValue(null, "mode");
            if (field == null || field.isEmpty()) continue;
            if ("readonly".equalsIgnoreCase(mode)) out.add(field);
        }
        return out;
    }

    /**
     * 校验：被修改字段不能在 readonly 集合中。
     * @throws IllegalArgumentException 越权时抛出
     */
    public void validateModification(String processDefinitionId, String activityId,
                                     Map<String, Object> changedVars) {
        if (changedVars == null || changedVars.isEmpty()) return;
        Set<String> readonly = readonlyFields(processDefinitionId, activityId);
        if (readonly.isEmpty()) return;
        for (String key : changedVars.keySet()) {
            if (readonly.contains(key)) {
                throw new IllegalArgumentException(
                        "字段 [" + key + "] 在当前节点为只读，不允许修改 (fieldPerm.mode=readonly)");
            }
        }
    }
}
