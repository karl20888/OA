package com.tianxing.oa.flow.dto;

public class TaskQuery {
    /** 当前任务受理人；多个用逗号分隔。 */
    private String assignee;
    /** 候选人 ID（不一定 == assignee）。 */
    private String candidateUser;
    private String processKey;
    private String businessKey;
    private String processInstanceId;
    /** 模糊匹配标题。 */
    private String keyword;
    /** 申请人 ID。 */
    private Long applicantId;
    /** 是否包含已办（historic）。 */
    private Boolean includeFinished;
    private Integer page;
    private Integer pageSize;

    public String getAssignee()        { return assignee; }
    public void   setAssignee(String v){ this.assignee = v; }
    public String getCandidateUser()        { return candidateUser; }
    public void   setCandidateUser(String v){ this.candidateUser = v; }
    public String getProcessKey()        { return processKey; }
    public void   setProcessKey(String v){ this.processKey = v; }
    public String getBusinessKey()        { return businessKey; }
    public void   setBusinessKey(String v){ this.businessKey = v; }
    public String getProcessInstanceId()        { return processInstanceId; }
    public void   setProcessInstanceId(String v){ this.processInstanceId = v; }
    public String getKeyword()        { return keyword; }
    public void   setKeyword(String v){ this.keyword = v; }
    public Long   getApplicantId()        { return applicantId; }
    public void   setApplicantId(Long v)  { this.applicantId = v; }
    public Boolean getIncludeFinished()        { return includeFinished; }
    public void    setIncludeFinished(Boolean v){ this.includeFinished = v; }
    public Integer getPage()        { return page; }
    public void    setPage(Integer v){ this.page = v; }
    public Integer getPageSize()        { return pageSize; }
    public void    setPageSize(Integer v){ this.pageSize = v; }
}
