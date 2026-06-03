package com.tianxing.oa.flow.extension;

import com.tianxing.oa.flow.integration.FlowEventPublisher;
import org.flowable.engine.delegate.DelegateExecution;
import org.flowable.engine.delegate.JavaDelegate;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;
import org.springframework.stereotype.Component;

import java.util.LinkedHashMap;
import java.util.Map;

/**
 * 超时提醒 Delegate：boundaryEvent 触发时进入。
 * 不影响主任务（cancelActivity="false"），只通过 outbox 发 flow.task.timeout 事件。
 * BPMN 用法：
 *   <boundaryEvent id="t1" attachedToRef="approval_supervisor" cancelActivity="false">
 *     <timerEventDefinition><timeDuration>PT24H</timeDuration></timerEventDefinition>
 *   </boundaryEvent>
 *   <sequenceFlow sourceRef="t1" targetRef="remind-1"/>
 *   <serviceTask id="remind-1" flowable:delegateExpression="${remindDelegate}"/>
 *   <sequenceFlow sourceRef="remind-1" targetRef="end-remind"/>
 *   <endEvent id="end-remind"/>
 */
@Component("remindDelegate")
public class RemindDelegate implements JavaDelegate {

    private static final Logger log = LoggerFactory.getLogger(RemindDelegate.class);

    private final FlowEventPublisher events;

    public RemindDelegate(FlowEventPublisher events) {
        this.events = events;
    }

    @Override
    public void execute(DelegateExecution exec) {
        Map<String, Object> payload = new LinkedHashMap<>();
        payload.put("instanceId",  exec.getProcessInstanceId());
        payload.put("nodeKey",     exec.getCurrentActivityId());
        payload.put("applicantId", exec.getVariable("applicantId"));
        payload.put("businessKey", exec.getProcessInstanceBusinessKey());
        payload.put("action",      "remind");
        log.info("[remind] 超时提醒触发: instance={}, node={}, biz={}",
                exec.getProcessInstanceId(), exec.getCurrentActivityId(),
                exec.getProcessInstanceBusinessKey());
        events.publish("flow.task.timeout", payload);
    }
}
