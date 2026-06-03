package com.tianxing.oa.flow;

import com.tianxing.oa.flow.extension.FieldPermResolver;
import org.flowable.engine.HistoryService;
import org.flowable.engine.RepositoryService;
import org.flowable.engine.RuntimeService;
import org.flowable.engine.TaskService;
import org.flowable.engine.history.HistoricProcessInstance;
import org.flowable.engine.repository.ProcessDefinition;
import org.flowable.engine.runtime.ProcessInstance;
import org.flowable.task.api.Task;
import org.junit.jupiter.api.Test;
import org.springframework.beans.factory.annotation.Autowired;
import org.springframework.boot.test.context.SpringBootTest;

import java.util.Arrays;
import java.util.List;
import java.util.Set;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertNotNull;
import static org.junit.jupiter.api.Assertions.assertTrue;

/**
 * Flowable 流程引擎集成测试（路线图 W4 「Flowable Test 集成测试」收尾）。
 *
 * webEnvironment=NONE：只启引擎与 Spring 上下文，不起 Web 容器（不触发 JwtAuthFilter），
 * 也不依赖 Rust（OrgClient 失败返回空、FlowEventPublisher 推送失败静默重试，均不影响断言）。
 *
 * 覆盖：
 * 1. 上下文可加载（@SpringBootTest 本身即验证）
 * 2. BpmnAutoDeployer 启动时自动部署了 11 条预置流程
 * 3. 引擎能完整跑通「发起 → 用户任务 → 完成 → 流程结束」生命周期
 * 4. FieldPermResolver 能从 leave 主管节点解析出 readonly 字段
 */
@SpringBootTest(webEnvironment = SpringBootTest.WebEnvironment.NONE)
class FlowEngineIntegrationTest {

    @Autowired
    private RepositoryService repositoryService;
    @Autowired
    private RuntimeService runtimeService;
    @Autowired
    private TaskService taskService;
    @Autowired
    private HistoryService historyService;
    @Autowired
    private FieldPermResolver fieldPermResolver;

    private static final List<String> PRESET_KEYS = Arrays.asList(
            "leave", "expense", "overtime", "seal-apply", "vehicle-apply", "business-trip",
            "entry", "resignation", "contract-approve", "outgoing-doc", "supply-apply");

    @Test
    void allPresetProcessesDeployed() {
        long count = repositoryService.createProcessDefinitionQuery().count();
        assertTrue(count >= 11, "应至少部署 11 条预置流程，实际 " + count);
        for (String key : PRESET_KEYS) {
            long n = repositoryService.createProcessDefinitionQuery()
                    .processDefinitionKey(key).count();
            assertTrue(n >= 1, "预置流程未部署: " + key);
        }
    }

    @Test
    void engineExecutesSimpleUserTaskProcess() {
        String bpmn = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>"
                + "<definitions xmlns=\"http://www.omg.org/spec/BPMN/20100524/MODEL\" "
                + "xmlns:flowable=\"http://flowable.org/bpmn\" targetNamespace=\"test\">"
                + "<process id=\"itTestProc\" isExecutable=\"true\">"
                + "<startEvent id=\"s\"/>"
                + "<sequenceFlow id=\"f1\" sourceRef=\"s\" targetRef=\"t\"/>"
                + "<userTask id=\"t\" name=\"审批\" flowable:assignee=\"tester\"/>"
                + "<sequenceFlow id=\"f2\" sourceRef=\"t\" targetRef=\"e\"/>"
                + "<endEvent id=\"e\"/>"
                + "</process></definitions>";
        repositoryService.createDeployment()
                .addString("itTestProc.bpmn20.xml", bpmn)
                .name("it-test")
                .deploy();

        ProcessInstance pi = runtimeService.startProcessInstanceByKey("itTestProc");
        assertNotNull(pi, "流程应能发起");

        Task task = taskService.createTaskQuery()
                .processInstanceId(pi.getId()).singleResult();
        assertNotNull(task, "应生成一个用户任务");
        assertEquals("tester", task.getAssignee(), "任务受理人应为固定 assignee");

        taskService.complete(task.getId());

        HistoricProcessInstance hpi = historyService.createHistoricProcessInstanceQuery()
                .processInstanceId(pi.getId()).singleResult();
        assertNotNull(hpi, "应有历史流程实例");
        assertNotNull(hpi.getEndTime(), "完成任务后流程应结束");
    }

    @Test
    void fieldPermResolverReadsReadonlyFromLeave() {
        ProcessDefinition leave = repositoryService.createProcessDefinitionQuery()
                .processDefinitionKey("leave").latestVersion().singleResult();
        assertNotNull(leave, "leave 流程应已部署");

        Set<String> readonly = fieldPermResolver.readonlyFields(leave.getId(), "approval_supervisor");
        assertTrue(readonly.contains("days"), "主管节点 days 应为只读，实际: " + readonly);
        assertTrue(readonly.contains("reason"), "主管节点 reason 应为只读，实际: " + readonly);
    }
}
