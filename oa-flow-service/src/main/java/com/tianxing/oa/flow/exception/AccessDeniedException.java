package com.tianxing.oa.flow.exception;

/**
 * 流程操作越权异常：当前用户既非该任务的办理人/候选人，也非该实例的发起人。
 * 由 {@link GlobalExceptionHandler} 映射为 HTTP 403。
 */
public class AccessDeniedException extends RuntimeException {
    public AccessDeniedException(String message) {
        super(message);
    }
}
