package com.tianxing.oa.flow.dto;

import java.util.Map;

public class StartInstanceRequest {
    private String processKey;
    private String businessKey;
    private Long   applicantId;
    private String applicantUsername;
    private Map<String, Object> variables;
    /** 表单原始数据（与 variables 等价；建议优先填 variables）。 */
    private Map<String, Object> formData;

    public String getProcessKey()        { return processKey; }
    public void   setProcessKey(String v){ this.processKey = v; }
    public String getBusinessKey()        { return businessKey; }
    public void   setBusinessKey(String v){ this.businessKey = v; }
    public Long   getApplicantId()        { return applicantId; }
    public void   setApplicantId(Long v)  { this.applicantId = v; }
    public String getApplicantUsername()        { return applicantUsername; }
    public void   setApplicantUsername(String v){ this.applicantUsername = v; }
    public Map<String, Object> getVariables()        { return variables; }
    public void                setVariables(Map<String, Object> v){ this.variables = v; }
    public Map<String, Object> getFormData()        { return formData; }
    public void                setFormData(Map<String, Object> v){ this.formData = v; }
}
