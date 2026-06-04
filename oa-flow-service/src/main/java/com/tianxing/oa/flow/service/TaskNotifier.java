package com.tianxing.oa.flow.service;

import com.tianxing.oa.flow.integration.FlowEventPublisher;
import org.flowable.engine.RuntimeService;
import org.flowable.engine.TaskService;
import org.flowable.engine.runtime.ProcessInstance;
import org.flowable.identitylink.api.IdentityLink;
import org.flowable.identitylink.api.IdentityLinkType;
import org.flowable.task.api.Task;
import org.springframework.stereotype.Component;

import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;

/**
 * 待办通知发布器（item3 通知闭环）。
 *
 * 查某实例当前所有「活动中」任务，逐个发 {@code flow.task.created} 事件，
 * 由 Rust outbox 消费转为申请人下一审批人的「有一笔待审批」站内通知。
 *
 * 设计：沿用项目「service 层显式 events.publish」模式（不引入 Flowable 引擎全局监听器配置），
 * 在 {@code FlowInstanceService.start()}（提交即通知首审）与
 * {@code FlowTaskService.complete()} 未结束分支（流转即通知次审）各调用一次，覆盖全链路。
 *
 * 幂等：payload 携带 taskId，Rust 端以 taskId 做去重键，事件「至少一次」重投不会重复通知。
 * 本系统 assignee 为数字 user_id 字符串（见 CandidateResolverBean），Rust 端可直接 parse。
 */
@Component
public class TaskNotifier {

    private final TaskService taskService;
    private final RuntimeService runtimeService;
    private final FlowEventPublisher events;
    private final ProcessDefinitionCache pdCache;

    public TaskNotifier(TaskService taskService,
                        RuntimeService runtimeService,
                        FlowEventPublisher events,
                        ProcessDefinitionCache pdCache) {
        this.taskService    = taskService;
        this.runtimeService = runtimeService;
        this.events         = events;
        this.pdCache        = pdCache;
    }

    /** 查实例当前活动任务，逐个发 flow.task.created（含 assignee/candidateUsers）。 */
    public void publishPending(String instanceId) {
        ProcessInstance pi = runtimeService.createProcessInstanceQuery()
                .processInstanceId(instanceId)
                .singleResult();
        if (pi == null) return; // 流程已结束，无待办

        String businessKey = pi.getBusinessKey();
        Object applicantId = runtimeService.getVariable(instanceId, "applicantId");
        ProcessDefinitionCache.Meta pd = pdCache.get(pi.getProcessDefinitionId());
        String processKey  = pd != null ? pd.getKey()  : null;
        String processName = pd != null ? pd.getName() : null;

        for (Task t : taskService.createTaskQuery().processInstanceId(instanceId).active().list()) {
            // 候选人（会签 / 候选组节点 assignee 为空时，由 candidateUsers 兜底通知）
            List<String> candidates = new ArrayList<>();
            for (IdentityLink il : taskService.getIdentityLinksForTask(t.getId())) {
                if (il.getUserId() != null && IdentityLinkType.CANDIDATE.equals(il.getType())) {
                    candidates.add(il.getUserId());
                }
            }

            Map<String, Object> payload = new LinkedHashMap<>();
            payload.put("taskId",            t.getId());
            payload.put("instanceId",        instanceId);
            payload.put("processInstanceId", instanceId);
            payload.put("nodeKey",           t.getTaskDefinitionKey());
            payload.put("taskName",          t.getName());
            payload.put("assignee",          t.getAssignee());      // 数字 user_id 字符串
            payload.put("candidateUsers",    candidates);
            payload.put("processKey",        processKey);
            payload.put("processName",       processName);
            payload.put("businessKey",       businessKey);
            payload.put("applicantId",       applicantId);
            events.publish("flow.task.created", payload);
        }
    }
}
