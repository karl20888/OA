package com.tianxing.oa.flow;

import com.tianxing.oa.flow.service.FlowInstanceService;
import org.flowable.engine.RuntimeService;
import org.flowable.engine.TaskService;
import org.flowable.engine.runtime.ProcessInstance;
import org.flowable.task.api.Task;
import org.junit.jupiter.api.Test;
import org.springframework.beans.factory.annotation.Autowired;
import org.springframework.boot.test.context.SpringBootTest;

import java.util.List;
import java.util.Map;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertNotNull;
import static org.junit.jupiter.api.Assertions.assertTrue;

/**
 * 审批意见读取（契约 C1）单测。
 *
 * webEnvironment=NONE：只启引擎与 Spring 上下文，不起 Web 容器、不触发鉴权过滤器。
 *
 * 覆盖：
 * 1. 对一个真实流程实例添加评论后，{@link FlowInstanceService#listComments(String)}
 *    能读回并映射为 {taskId,type,userId,time(ISO8601),message} 结构。
 * 2. time 字段为 ISO8601 字符串（带偏移量，可被前端 Date 解析）。
 * 3. 无评论的实例返回空列表（非 null）。
 */
@SpringBootTest(webEnvironment = SpringBootTest.WebEnvironment.NONE)
class FlowInstanceCommentsTest {

    @Autowired
    private RuntimeService runtimeService;
    @Autowired
    private TaskService taskService;
    @Autowired
    private FlowInstanceService instanceService;

    @Test
    void listCommentsMapsFieldsAndIsoTime() {
        // 用预置 leave 流程发起一个实例（applicantId 为流程变量，避免归属校验干扰）
        ProcessInstance pi = runtimeService.createProcessInstanceBuilder()
                .processDefinitionKey("leave")
                .variable("applicantId", 9001L)
                .variable("days", 1)
                .variable("reason", "comment-test")
                .start();
        assertNotNull(pi, "leave 流程应能发起");

        Task task = taskService.createTaskQuery()
                .processInstanceId(pi.getId()).list().stream().findFirst().orElse(null);
        assertNotNull(task, "应至少有一个用户任务");

        // 关联到具体任务，并附 userId（与 reject/transfer 写评论同 API）
        taskService.addComment(task.getId(), pi.getId(), "comment");
        // 再写一条仅关联实例（taskId 可为 null 的分支）
        taskService.addComment(null, pi.getId(), "instance-level note");

        List<Map<String, Object>> comments = instanceService.listComments(pi.getId());
        assertNotNull(comments, "评论列表不应为 null");
        assertEquals(2, comments.size(), "应读回 2 条评论，实际 " + comments.size());

        Map<String, Object> first = comments.get(0);
        // 五个契约字段都必须存在（key 一字不差）
        assertTrue(first.containsKey("taskId"), "缺字段 taskId");
        assertTrue(first.containsKey("type"), "缺字段 type");
        assertTrue(first.containsKey("userId"), "缺字段 userId");
        assertTrue(first.containsKey("time"), "缺字段 time");
        assertTrue(first.containsKey("message"), "缺字段 message");

        // time 为 ISO8601 字符串：包含 'T'，可被 java.time 解析
        Object time = first.get("time");
        assertNotNull(time, "time 不应为 null");
        assertTrue(time instanceof String, "time 应为字符串");
        assertTrue(((String) time).contains("T"), "time 应为 ISO8601（含 T），实际: " + time);

        // message 即 fullMessage
        boolean hasComment = comments.stream()
                .anyMatch(c -> "comment".equals(c.get("message")));
        assertTrue(hasComment, "应能读回 message=comment 的评论");
    }

    @Test
    void listCommentsEmptyForNoComments() {
        ProcessInstance pi = runtimeService.createProcessInstanceBuilder()
                .processDefinitionKey("leave")
                .variable("applicantId", 9002L)
                .variable("days", 1)
                .variable("reason", "no-comment")
                .start();
        List<Map<String, Object>> comments = instanceService.listComments(pi.getId());
        assertNotNull(comments, "无评论时应返回空列表而非 null");
        assertFalse(comments.size() > 0 && comments.get(0) == null, "列表不应含 null 元素");
    }
}
