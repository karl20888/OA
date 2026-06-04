package com.tianxing.oa.flow.service;

import com.tianxing.oa.flow.dto.CompleteTaskRequest;
import com.tianxing.oa.flow.dto.PageResp;
import com.tianxing.oa.flow.dto.TaskQuery;
import com.tianxing.oa.flow.exception.AccessDeniedException;
import com.tianxing.oa.flow.extension.CcResolver;
import com.tianxing.oa.flow.extension.FieldPermResolver;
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
import org.flowable.identitylink.api.IdentityLinkType;
import org.flowable.task.api.Task;
import org.flowable.task.api.history.HistoricTaskInstance;
import org.springframework.stereotype.Service;
import org.springframework.transaction.annotation.Transactional;

import java.util.*;

@Service
public class FlowTaskService {

    private final TaskService       taskService;
    private final RuntimeService    runtimeService;
    private final HistoryService    historyService;
    private final RepositoryService repositoryService;
    private final FlowEventPublisher events;
    private final FieldPermResolver fieldPerm;
    private final CcResolver ccResolver;
    private final ProcessDefinitionCache pdCache;
    private final TaskNotifier taskNotifier;

    public FlowTaskService(TaskService taskService,
                           RuntimeService runtimeService,
                           HistoryService historyService,
                           RepositoryService repositoryService,
                           FlowEventPublisher events,
                           FieldPermResolver fieldPerm,
                           CcResolver ccResolver,
                           ProcessDefinitionCache pdCache,
                           TaskNotifier taskNotifier) {
        this.taskService       = taskService;
        this.runtimeService    = runtimeService;
        this.historyService    = historyService;
        this.repositoryService = repositoryService;
        this.events            = events;
        this.fieldPerm         = fieldPerm;
        this.ccResolver        = ccResolver;
        this.pdCache           = pdCache;
        this.taskNotifier      = taskNotifier;
    }

    /** 我的待办（assignee = me OR candidateUser = me）。 */
    public PageResp<Map<String, Object>> search(TaskQuery q) {
        boolean finished = Boolean.TRUE.equals(q.getIncludeFinished());
        int page     = q.getPage()     != null ? Math.max(1, q.getPage())          : 1;
        int pageSize = q.getPageSize() != null ? Math.min(200, Math.max(1, q.getPageSize())) : 20;

        if (finished) {
            var hq = historyService.createHistoricTaskInstanceQuery().finished();
            if (q.getAssignee() != null && !q.getAssignee().isEmpty())
                hq.taskAssignee(q.getAssignee());
            if (q.getProcessKey() != null && !q.getProcessKey().isEmpty())
                hq.processDefinitionKey(q.getProcessKey());
            if (q.getBusinessKey() != null && !q.getBusinessKey().isEmpty())
                hq.processInstanceBusinessKey(q.getBusinessKey());
            if (q.getProcessInstanceId() != null && !q.getProcessInstanceId().isEmpty())
                hq.processInstanceId(q.getProcessInstanceId());
            if (q.getKeyword() != null && !q.getKeyword().isEmpty())
                hq.taskNameLikeIgnoreCase("%" + q.getKeyword() + "%");
            hq.orderByHistoricTaskInstanceEndTime().desc();
            long total = hq.count();
            List<HistoricTaskInstance> items = hq.listPage((page - 1) * pageSize, pageSize);
            List<Map<String, Object>> out = new ArrayList<>(items.size());
            for (HistoricTaskInstance t : items) out.add(toHistoricVO(t));
            return new PageResp<>(total, page, pageSize, out);
        }

        var rq = taskService.createTaskQuery().active();
        if (q.getAssignee() != null && !q.getAssignee().isEmpty()
                && q.getCandidateUser() != null && !q.getCandidateUser().isEmpty()) {
            rq.taskCandidateOrAssigned(q.getAssignee());
        } else if (q.getAssignee() != null && !q.getAssignee().isEmpty()) {
            rq.taskAssignee(q.getAssignee());
        } else if (q.getCandidateUser() != null && !q.getCandidateUser().isEmpty()) {
            rq.taskCandidateUser(q.getCandidateUser());
        }
        if (q.getProcessKey() != null && !q.getProcessKey().isEmpty())
            rq.processDefinitionKey(q.getProcessKey());
        if (q.getBusinessKey() != null && !q.getBusinessKey().isEmpty())
            rq.processInstanceBusinessKey(q.getBusinessKey());
        if (q.getProcessInstanceId() != null && !q.getProcessInstanceId().isEmpty())
            rq.processInstanceId(q.getProcessInstanceId());
        if (q.getKeyword() != null && !q.getKeyword().isEmpty())
            rq.taskNameLikeIgnoreCase("%" + q.getKeyword() + "%");

        rq.includeProcessVariables();
        rq.orderByTaskCreateTime().desc();
        long total = rq.count();
        List<Task> items = rq.listPage((page - 1) * pageSize, pageSize);

        // 批量取本页实例的 businessKey（一次查询替代逐条 ProcessInstanceQuery），消除 N+1。
        Set<String> instanceIds = new HashSet<>();
        for (Task t : items) {
            if (t.getProcessInstanceId() != null) instanceIds.add(t.getProcessInstanceId());
        }
        Map<String, String> businessKeys = new HashMap<>();
        if (!instanceIds.isEmpty()) {
            runtimeService.createProcessInstanceQuery()
                    .processInstanceIds(instanceIds)
                    .list()
                    .forEach(pi -> businessKeys.put(pi.getId(), pi.getBusinessKey()));
        }

        List<Map<String, Object>> out = new ArrayList<>(items.size());
        for (Task t : items) out.add(toRunningVO(t, businessKeys.get(t.getProcessInstanceId())));
        return new PageResp<>(total, page, pageSize, out);
    }

    /**
     * 任务归属校验:仅该任务的办理人(assignee)或候选人可操作,杜绝任意已认证用户凭 taskId
     * 越权完成/拒绝/转办他人任务。判据与「我的待办」列表一致(taskCandidateOrAssigned):
     * 能出现在你待办里的任务,你才能操作。
     */
    private void ensureTaskOperable(Task task, Long currentUserId) {
        if (currentUserId == null) {
            throw new AccessDeniedException("缺少操作用户身份，无法办理任务");
        }
        String uid = String.valueOf(currentUserId);
        if (uid.equals(task.getAssignee())) return;
        long matched = taskService.createTaskQuery()
                .taskId(task.getId())
                .taskCandidateOrAssigned(uid)
                .count();
        if (matched == 0) {
            throw new AccessDeniedException("无权操作该任务（非办理人或候选人）: " + task.getId());
        }
    }

    /** 完成任务（同意 / 自定义 outcome）。 */
    @Transactional
    public void complete(String taskId, CompleteTaskRequest req, Long currentUserId) {
        Task task = taskService.createTaskQuery().taskId(taskId).singleResult();
        if (task == null) throw new IllegalArgumentException("任务不存在或已完成: " + taskId);
        ensureTaskOperable(task, currentUserId);

        String acting = currentUserId != null ? String.valueOf(currentUserId) : task.getAssignee();
        // 若任务尚未 claim 但当前用户是 candidate，自动 claim 以便记录 assignee
        if (task.getAssignee() == null && acting != null) {
            taskService.claim(taskId, acting);
        }

        if (req != null && req.getComment() != null && !req.getComment().isEmpty()) {
            taskService.addComment(taskId, task.getProcessInstanceId(), req.getComment());
        }
        String outcome = (req != null && req.getOutcome() != null) ? req.getOutcome() : "approve";

        Map<String, Object> vars = new HashMap<>();
        if (req != null && req.getVariables() != null) vars.putAll(req.getVariables());
        // 字段权限校验：只校验业务变量（剔除流程内部跟踪字段）
        Map<String, Object> userVars = new HashMap<>(vars);
        userVars.remove("lastOutcome");
        userVars.remove("lastApprover");
        fieldPerm.validateModification(task.getProcessDefinitionId(), task.getTaskDefinitionKey(), userVars);
        vars.put("lastOutcome",  outcome);
        vars.put("lastApprover", acting);

        // 节点办结抄送(方案A)：在 complete 前读该 userTask 的 oa:cc 扩展，解析为被抄送人 userIds。
        // complete 后 task 已结束，故元信息提前捕获（task 对象字段此刻仍可读）。
        List<Long> ccUserIds = ccResolver.resolveCc(
                task.getProcessDefinitionId(), task.getTaskDefinitionKey());
        // 流程名(作抄送 title)：用进程内缓存按 processDefinitionId 取；缺则留空由 Rust 端回退。
        ProcessDefinitionCache.Meta ccPd = pdCache.get(task.getProcessDefinitionId());
        String ccProcessKey  = ccPd != null ? ccPd.getKey()  : null;
        String ccProcessName = ccPd != null ? ccPd.getName() : null;

        taskService.complete(taskId, vars);

        Map<String, Object> payload = new LinkedHashMap<>();
        payload.put("taskId",            taskId);
        payload.put("processInstanceId", task.getProcessInstanceId());
        payload.put("nodeKey",           task.getTaskDefinitionKey());
        payload.put("outcome",           outcome);
        payload.put("assignee",          acting);
        // 方案A 抄送：并入节点 oa:cc 解析结果，供 Rust outbox 写 flow_cc。
        payload.put("instanceId",        task.getProcessInstanceId());  // 与 processInstanceId 同值，兼容 Rust 取值
        payload.put("processKey",        ccProcessKey);
        payload.put("processName",       ccProcessName);
        payload.put("operatorId",        acting);                       // 操作人 id（字符串，与 assignee 同源），作 from_user_id
        payload.put("cc",                ccUserIds);                    // 被抄送人 userId 列表（可空）
        events.publish("flow.task.completed", payload);

        // 若流程已结束，发 flow.approved/rejected
        ProcessInstance running = runtimeService.createProcessInstanceQuery()
                .processInstanceId(task.getProcessInstanceId())
                .singleResult();
        if (running == null) {
            HistoricProcessInstance hpi = historyService.createHistoricProcessInstanceQuery()
                    .processInstanceId(task.getProcessInstanceId())
                    .singleResult();
            // 收集流程变量供业务模块回写
            Map<String, Object> finVars = new LinkedHashMap<>();
            historyService.createHistoricVariableInstanceQuery()
                    .processInstanceId(task.getProcessInstanceId())
                    .list()
                    .forEach(v -> finVars.put(v.getVariableName(), v.getValue()));

            Map<String, Object> finPayload = new LinkedHashMap<>();
            finPayload.put("instanceId",        task.getProcessInstanceId());
            finPayload.put("processKey",        hpi != null ? procKey(hpi.getProcessDefinitionId()) : null);
            finPayload.put("businessKey",       hpi != null ? hpi.getBusinessKey() : null);
            finPayload.put("applicantId",       finVars.get("applicantId"));
            finPayload.put("applicantUsername", finVars.get("applicantUsername"));
            finPayload.put("lastOutcome",       outcome);
            finPayload.put("vars",              finVars);
            events.publish("reject".equalsIgnoreCase(outcome) ? "flow.rejected" : "flow.approved", finPayload);
        } else {
            // 流程未结束：通知下一节点审批人「有一笔待审批」（item3 通知闭环）
            taskNotifier.publishPending(task.getProcessInstanceId());
        }
    }

    /** 拒绝：终止流程（最简策略；后续 changeState 支持回退到上一节点）。 */
    @Transactional
    public void reject(String taskId, String comment, Long currentUserId) {
        Task task = taskService.createTaskQuery().taskId(taskId).singleResult();
        if (task == null) throw new IllegalArgumentException("任务不存在或已完成: " + taskId);
        ensureTaskOperable(task, currentUserId);

        if (comment != null && !comment.isEmpty()) {
            taskService.addComment(taskId, task.getProcessInstanceId(), comment);
        }
        String reason = comment == null ? "rejected" : ("rejected: " + comment);
        runtimeService.deleteProcessInstance(task.getProcessInstanceId(), reason);

        Map<String, Object> payload = new LinkedHashMap<>();
        payload.put("instanceId",  task.getProcessInstanceId());
        payload.put("taskId",      taskId);
        payload.put("nodeKey",     task.getTaskDefinitionKey());
        payload.put("assignee",    currentUserId != null ? String.valueOf(currentUserId) : task.getAssignee());
        payload.put("reason",      reason);
        events.publish("flow.rejected", payload);
    }

    /** 转办。 */
    @Transactional
    public void transfer(String taskId, String toUserId, String comment, Long currentUserId) {
        Task task = taskService.createTaskQuery().taskId(taskId).singleResult();
        if (task == null) throw new IllegalArgumentException("任务不存在或已完成: " + taskId);
        ensureTaskOperable(task, currentUserId);
        if (toUserId == null || toUserId.isEmpty()) {
            throw new IllegalArgumentException("toUserId 必填");
        }
        if (comment != null && !comment.isEmpty()) {
            taskService.addComment(taskId, task.getProcessInstanceId(),
                    "[转办给 " + toUserId + "] " + comment);
        }
        taskService.setAssignee(taskId, toUserId);
        Map<String, Object> payload = new LinkedHashMap<>();
        payload.put("taskId",   taskId);
        payload.put("fromUser", currentUserId != null ? String.valueOf(currentUserId) : task.getAssignee());
        payload.put("toUser",   toUserId);
        events.publish("flow.task.transferred", payload);
    }

    /** Claim（领取任务，从候选人变 assignee）。 */
    public void claim(String taskId, String userId) {
        taskService.claim(taskId, userId);
    }

    /**
     * 加签：在当前任务上追加 participant；不改变流程推进。
     * 后续可扩展为前加签/后加签（创建顺序子任务）。
     */
    @Transactional
    public void countersign(String taskId, List<String> userIds, String comment, Long currentUserId) {
        Task task = taskService.createTaskQuery().taskId(taskId).singleResult();
        if (task == null) throw new IllegalArgumentException("任务不存在或已完成: " + taskId);
        ensureTaskOperable(task, currentUserId);
        if (userIds == null || userIds.isEmpty()) {
            throw new IllegalArgumentException("加签 userIds 不能为空");
        }
        for (String uid : userIds) {
            if (uid == null || uid.isEmpty()) continue;
            taskService.addUserIdentityLink(taskId, uid, IdentityLinkType.PARTICIPANT);
        }
        if (comment != null && !comment.isEmpty()) {
            taskService.addComment(taskId, task.getProcessInstanceId(),
                    "[加签 " + String.join(",", userIds) + "] " + comment);
        }
        Map<String, Object> payload = new LinkedHashMap<>();
        payload.put("taskId",  taskId);
        payload.put("addedBy", currentUserId != null ? String.valueOf(currentUserId) : task.getAssignee());
        payload.put("users",   userIds);
        events.publish("flow.task.countersigned", payload);
    }

    /**
     * 退回到指定节点。
     * @param taskId         当前任务 ID
     * @param targetActivityId 目标节点 activityId（必须是该流程定义中存在的 userTask / startEvent）
     */
    @Transactional
    public void returnToNode(String taskId, String targetActivityId, String comment, Long currentUserId) {
        Task task = taskService.createTaskQuery().taskId(taskId).singleResult();
        if (task == null) throw new IllegalArgumentException("任务不存在或已完成: " + taskId);
        ensureTaskOperable(task, currentUserId);
        if (targetActivityId == null || targetActivityId.isEmpty()) {
            throw new IllegalArgumentException("targetActivityId 必填");
        }
        // 校验目标节点是否在历史里出现过（即之前走过的节点）
        HistoricActivityInstance hit = historyService.createHistoricActivityInstanceQuery()
                .processInstanceId(task.getProcessInstanceId())
                .activityId(targetActivityId)
                .orderByHistoricActivityInstanceStartTime().desc()
                .listPage(0, 1)
                .stream().findFirst().orElse(null);
        if (hit == null) {
            throw new IllegalArgumentException("目标节点 [" + targetActivityId + "] 不在该实例的历史轨迹中");
        }
        if (comment != null && !comment.isEmpty()) {
            taskService.addComment(taskId, task.getProcessInstanceId(),
                    "[退回 " + targetActivityId + "] " + comment);
        }
        runtimeService.createChangeActivityStateBuilder()
                .processInstanceId(task.getProcessInstanceId())
                .moveActivityIdTo(task.getTaskDefinitionKey(), targetActivityId)
                .changeState();

        Map<String, Object> payload = new LinkedHashMap<>();
        payload.put("taskId",      taskId);
        payload.put("fromNode",    task.getTaskDefinitionKey());
        payload.put("targetNode",  targetActivityId);
        payload.put("returnedBy",  currentUserId != null ? String.valueOf(currentUserId) : task.getAssignee());
        events.publish("flow.task.returned", payload);
    }

    private Map<String, Object> toRunningVO(Task t, String businessKey) {
        // 流程定义元信息走进程内缓存（不可变），变量随 includeProcessVariables 已带出，
        // businessKey 由调用方批量查得，统统不再逐条发查询。
        ProcessDefinitionCache.Meta pd = pdCache.get(t.getProcessDefinitionId());

        String nodeName = t.getName();
        if ((nodeName == null || nodeName.isEmpty()) && t.getProcessDefinitionId() != null) {
            BpmnModel model = repositoryService.getBpmnModel(t.getProcessDefinitionId());
            if (model != null) {
                FlowElement el = model.getFlowElement(t.getTaskDefinitionKey());
                if (el != null) nodeName = el.getName();
            }
        }

        Map<String, Object> vars = t.getProcessVariables();
        Map<String, Object> m = new LinkedHashMap<>();
        m.put("id",                t.getId());
        m.put("name",              nodeName);
        m.put("nodeKey",           t.getTaskDefinitionKey());
        m.put("processInstanceId", t.getProcessInstanceId());
        m.put("processKey",        pd != null ? pd.getKey()  : null);
        m.put("processName",       pd != null ? pd.getName() : null);
        m.put("processCategory",   pd != null ? pd.getCategory() : null);
        m.put("businessKey",       businessKey);
        m.put("assignee",          t.getAssignee());
        m.put("owner",             t.getOwner());
        m.put("createTime",        t.getCreateTime());
        m.put("dueDate",           t.getDueDate());
        m.put("formKey",           t.getFormKey());
        m.put("priority",          t.getPriority());
        m.put("variables",         vars != null ? vars : Collections.emptyMap());
        m.put("finished",          false);
        return m;
    }

    private Map<String, Object> toHistoricVO(HistoricTaskInstance t) {
        ProcessDefinitionCache.Meta pd = pdCache.get(t.getProcessDefinitionId());
        Map<String, Object> m = new LinkedHashMap<>();
        m.put("id",                t.getId());
        m.put("name",              t.getName());
        m.put("nodeKey",           t.getTaskDefinitionKey());
        m.put("processInstanceId", t.getProcessInstanceId());
        m.put("processKey",        pd != null ? pd.getKey()  : null);
        m.put("processName",       pd != null ? pd.getName() : null);
        m.put("processCategory",   pd != null ? pd.getCategory() : null);
        m.put("assignee",          t.getAssignee());
        m.put("createTime",        t.getCreateTime());
        m.put("endTime",           t.getEndTime());
        m.put("durationInMillis",  t.getDurationInMillis());
        m.put("finished",          true);
        return m;
    }

    private String procKey(String processDefinitionId) {
        ProcessDefinitionCache.Meta pd = pdCache.get(processDefinitionId);
        return pd != null ? pd.getKey() : null;
    }
}
