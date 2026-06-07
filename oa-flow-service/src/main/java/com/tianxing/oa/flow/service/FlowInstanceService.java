package com.tianxing.oa.flow.service;

import com.tianxing.oa.flow.dto.InstanceQuery;
import com.tianxing.oa.flow.dto.PageResp;
import com.tianxing.oa.flow.dto.StartInstanceRequest;
import com.tianxing.oa.flow.exception.AccessDeniedException;
import com.tianxing.oa.flow.integration.FlowEventPublisher;
import org.flowable.bpmn.model.BpmnModel;
import org.flowable.bpmn.model.FlowElement;
import org.flowable.engine.HistoryService;
import org.flowable.engine.RepositoryService;
import org.flowable.engine.RuntimeService;
import org.flowable.engine.TaskService;
import org.flowable.engine.history.HistoricActivityInstance;
import org.flowable.engine.history.HistoricProcessInstance;
import org.flowable.engine.runtime.ProcessInstance;
import org.flowable.task.api.Task;
import org.springframework.stereotype.Service;
import org.springframework.transaction.annotation.Transactional;

import java.util.*;
import java.time.OffsetDateTime;
import java.time.ZoneId;

@Service
public class FlowInstanceService {

    private final RuntimeService    runtimeService;
    private final HistoryService    historyService;
    private final RepositoryService repositoryService;
    private final TaskService       taskService;
    private final FlowEventPublisher events;
    private final ProcessDefinitionCache pdCache;
    private final TaskNotifier taskNotifier;

    public FlowInstanceService(RuntimeService runtimeService,
                               HistoryService historyService,
                               RepositoryService repositoryService,
                               TaskService taskService,
                               FlowEventPublisher events,
                               ProcessDefinitionCache pdCache,
                               TaskNotifier taskNotifier) {
        this.runtimeService    = runtimeService;
        this.historyService    = historyService;
        this.repositoryService = repositoryService;
        this.taskService       = taskService;
        this.events            = events;
        this.pdCache           = pdCache;
        this.taskNotifier      = taskNotifier;
    }

    /** 启动实例。 */
    public Map<String, Object> start(StartInstanceRequest req) {
        Objects.requireNonNull(req.getProcessKey(), "processKey is required");

        Map<String, Object> vars = new HashMap<>();
        if (req.getVariables() != null) vars.putAll(req.getVariables());
        if (req.getFormData()  != null) vars.putAll(req.getFormData());
        if (req.getApplicantId()        != null) vars.put("applicantId",       req.getApplicantId());
        if (req.getApplicantUsername() != null)  vars.put("applicantUsername", req.getApplicantUsername());

        ProcessInstance pi = runtimeService.createProcessInstanceBuilder()
                .processDefinitionKey(req.getProcessKey())
                .businessKey(req.getBusinessKey())
                .variables(vars)
                .start();

        Map<String, Object> payload = new LinkedHashMap<>();
        payload.put("instanceId",  pi.getId());
        payload.put("processKey",  req.getProcessKey());
        payload.put("businessKey", pi.getBusinessKey());
        payload.put("applicantId", req.getApplicantId());
        events.publish("flow.started", payload);
        // 通知第一个审批人「有一笔待审批」（item3 通知闭环）：发 flow.task.created
        taskNotifier.publishPending(pi.getId());

        return getDetail(pi.getId());
    }

    /** 取实例详情（含表单变量 + 当前任务 + 流程图节点高亮信息）。 */
    public Map<String, Object> getDetail(String instanceId) {
        HistoricProcessInstance hpi = historyService.createHistoricProcessInstanceQuery()
                .processInstanceId(instanceId)
                .singleResult();
        if (hpi == null) return null;

        ProcessDefinitionCache.Meta pd = pdCache.get(hpi.getProcessDefinitionId());

        Map<String, Object> m = new LinkedHashMap<>();
        m.put("id",                hpi.getId());
        m.put("processKey",        pd != null ? pd.getKey()  : null);
        m.put("processName",       pd != null ? pd.getName() : null);
        m.put("processDefinitionId", hpi.getProcessDefinitionId());
        m.put("processVersion",    pd != null ? pd.getVersion() : null);
        m.put("businessKey",       hpi.getBusinessKey());
        m.put("startUserId",       hpi.getStartUserId());
        m.put("startTime",         hpi.getStartTime());
        m.put("endTime",           hpi.getEndTime());
        m.put("durationInMillis",  hpi.getDurationInMillis());
        m.put("status",            hpi.getEndTime() != null
                ? (hpi.getDeleteReason() != null ? "terminated" : "completed")
                : "running");
        m.put("deleteReason",      hpi.getDeleteReason());

        // 变量（历史变量为全量）
        Map<String, Object> vars = new LinkedHashMap<>();
        historyService.createHistoricVariableInstanceQuery()
                .processInstanceId(instanceId)
                .list()
                .forEach(v -> vars.put(v.getVariableName(), v.getValue()));
        m.put("variables", vars);

        // 当前进行中的任务
        List<Map<String, Object>> currentTasks = new ArrayList<>();
        Set<String> currentNodeKeys = new LinkedHashSet<>();
        for (Task t : taskService.createTaskQuery().processInstanceId(instanceId).list()) {
            currentTasks.add(taskBrief(t));
            currentNodeKeys.add(t.getTaskDefinitionKey());
        }
        m.put("currentTasks", currentTasks);
        m.put("currentNodeKeys", currentNodeKeys);

        return m;
    }

    /** 历史活动列表（按时间正序）。 */
    public List<Map<String, Object>> history(String instanceId) {
        List<HistoricActivityInstance> hist = historyService.createHistoricActivityInstanceQuery()
                .processInstanceId(instanceId)
                .orderByHistoricActivityInstanceStartTime().asc()
                .list();
        List<Map<String, Object>> out = new ArrayList<>(hist.size());
        for (HistoricActivityInstance h : hist) {
            Map<String, Object> m = new LinkedHashMap<>();
            m.put("activityId",   h.getActivityId());
            m.put("activityName", h.getActivityName());
            m.put("activityType", h.getActivityType());
            m.put("assignee",     h.getAssignee());
            m.put("startTime",    h.getStartTime());
            m.put("endTime",      h.getEndTime());
            m.put("durationInMillis", h.getDurationInMillis());
            m.put("taskId",       h.getTaskId());
            out.add(m);
        }
        return out;
    }

    /**
     * 审批意见列表（契约 C1）：读 Flowable 评论（taskService.addComment 写入的），
     * 映射为 {taskId,type,userId,time(ISO8601),message}。按时间正序。
     * time 用系统默认时区转 ISO8601 带偏移量字符串，前端 new Date() 可直接解析。
     */
    public List<Map<String, Object>> listComments(String instanceId) {
        List<org.flowable.engine.task.Comment> comments =
                taskService.getProcessInstanceComments(instanceId);
        List<Map<String, Object>> out = new ArrayList<>(comments.size());
        for (org.flowable.engine.task.Comment c : comments) {
            Map<String, Object> m = new LinkedHashMap<>();
            m.put("taskId",  c.getTaskId());
            m.put("type",    c.getType());
            m.put("userId",  c.getUserId());
            m.put("time",    toIso(c.getTime()));
            m.put("message", c.getFullMessage());
            out.add(m);
        }
        out.sort(Comparator.comparing(
                x -> (String) x.get("time"),
                Comparator.nullsLast(Comparator.naturalOrder())));
        return out;
    }

    /** java.util.Date → ISO8601 带偏移量字符串（系统默认时区），null 安全。 */
    private static String toIso(Date d) {
        if (d == null) return null;
        return OffsetDateTime.ofInstant(d.toInstant(), ZoneId.systemDefault()).toString();
    }

    /**
     * 实例归属校验:仅该实例的发起人(applicantId)可撤回/终止,杜绝任意已认证用户凭 instanceId
     * 越权作废他人流程实例。applicantId 在 start() 时作为流程变量写入,运行期实例必有。
     */
    private void ensureInstanceOwner(String instanceId, Long currentUserId) {
        if (currentUserId == null) {
            throw new AccessDeniedException("缺少操作用户身份，无法操作流程实例");
        }
        Object applicant = runtimeService.getVariable(instanceId, "applicantId");
        if (applicant != null && !String.valueOf(currentUserId).equals(String.valueOf(applicant))) {
            throw new AccessDeniedException("无权操作该流程实例（非发起人）: " + instanceId);
        }
    }

    /** 撤回（仅当还有未完成的任务）。 */
    @Transactional
    public void withdraw(String instanceId, String reason, Long currentUserId) {
        ensureInstanceOwner(instanceId, currentUserId);
        runtimeService.deleteProcessInstance(instanceId, reason == null ? "withdrawn" : reason);
        Map<String, Object> payload = new LinkedHashMap<>();
        payload.put("instanceId", instanceId);
        payload.put("reason",     reason);
        events.publish("flow.withdrawn", payload);
    }

    /** 终止。 */
    @Transactional
    public void terminate(String instanceId, String reason, Long currentUserId) {
        ensureInstanceOwner(instanceId, currentUserId);
        runtimeService.deleteProcessInstance(instanceId, reason == null ? "terminated" : reason);
        Map<String, Object> payload = new LinkedHashMap<>();
        payload.put("instanceId", instanceId);
        payload.put("reason",     reason);
        events.publish("flow.terminated", payload);
    }

    /** 实例搜索（历史 + 运行）。 */
    public PageResp<Map<String, Object>> search(InstanceQuery q) {
        var hq = historyService.createHistoricProcessInstanceQuery();
        if (q.getApplicantId() != null) {
            hq.variableValueEquals("applicantId", q.getApplicantId());
        }
        if (q.getProcessKey()  != null && !q.getProcessKey().isEmpty())  hq.processDefinitionKey(q.getProcessKey());
        if (q.getBusinessKey() != null && !q.getBusinessKey().isEmpty()) hq.processInstanceBusinessKey(q.getBusinessKey());
        if (q.getStatus() != null) {
            switch (q.getStatus()) {
                case "running":     hq.unfinished(); break;
                case "completed":   hq.finished();   break;
                default: /* all */
            }
        }
        hq.orderByProcessInstanceStartTime().desc();

        int page     = q.getPage()     != null ? Math.max(1, q.getPage())          : 1;
        int pageSize = q.getPageSize() != null ? Math.min(200, Math.max(1, q.getPageSize())) : 20;
        long total = hq.count();
        List<HistoricProcessInstance> items = hq.listPage((page - 1) * pageSize, pageSize);

        // 进行中实例：批量查活动任务，聚合出「当前步骤」节点名（避免逐条 N+1）。
        List<String> runningIds = new ArrayList<>();
        for (HistoricProcessInstance h : items) {
            if (h.getEndTime() == null) runningIds.add(h.getId());
        }
        Map<String, String> currentNodeByInstance = new HashMap<>();
        if (!runningIds.isEmpty()) {
            for (Task t : taskService.createTaskQuery().processInstanceIdIn(runningIds).list()) {
                String nodeName = t.getName();
                if (nodeName == null || nodeName.isEmpty()) {
                    BpmnModel model = repositoryService.getBpmnModel(t.getProcessDefinitionId());
                    if (model != null) {
                        FlowElement el = model.getFlowElement(t.getTaskDefinitionKey());
                        if (el != null) nodeName = el.getName();
                    }
                }
                if (nodeName == null || nodeName.isEmpty()) nodeName = t.getTaskDefinitionKey();
                currentNodeByInstance.merge(t.getProcessInstanceId(), nodeName,
                        (a, b) -> a + "、" + b);
            }
        }

        List<Map<String, Object>> out = new ArrayList<>(items.size());
        for (HistoricProcessInstance h : items) {
            ProcessDefinitionCache.Meta pd = pdCache.get(h.getProcessDefinitionId());
            Map<String, Object> m = new LinkedHashMap<>();
            m.put("id",          h.getId());
            m.put("processKey",  pd != null ? pd.getKey()  : null);
            m.put("processName", pd != null ? pd.getName() : null);
            m.put("businessKey", h.getBusinessKey());
            m.put("startTime",   h.getStartTime());
            m.put("endTime",     h.getEndTime());
            m.put("status",      h.getEndTime() != null
                    ? (h.getDeleteReason() != null ? "terminated" : "completed")
                    : "running");
            // 当前步骤：进行中=活动节点名（多任务顿号拼接），已完成/已终止=已结束
            m.put("currentNode", h.getEndTime() != null ? null
                    : currentNodeByInstance.getOrDefault(h.getId(), null));
            out.add(m);
        }
        return new PageResp<>(total, page, pageSize, out);
    }

    private Map<String, Object> taskBrief(Task t) {
        BpmnModel model = repositoryService.getBpmnModel(t.getProcessDefinitionId());
        String nodeName = t.getName();
        if ((nodeName == null || nodeName.isEmpty()) && model != null) {
            FlowElement el = model.getFlowElement(t.getTaskDefinitionKey());
            if (el != null) nodeName = el.getName();
        }
        Map<String, Object> m = new LinkedHashMap<>();
        m.put("id",                t.getId());
        m.put("name",              nodeName);
        m.put("nodeKey",           t.getTaskDefinitionKey());
        m.put("assignee",          t.getAssignee());
        m.put("createTime",        t.getCreateTime());
        m.put("dueDate",           t.getDueDate());
        m.put("formKey",           t.getFormKey());
        return m;
    }
}
