package com.tianxing.oa.flow.dto;

public class InstanceQuery {
    private Long   applicantId;
    private String processKey;
    private String businessKey;
    /** running / completed / terminated / all */
    private String status;
    private String keyword;
    private Integer page;
    private Integer pageSize;

    public Long   getApplicantId()        { return applicantId; }
    public void   setApplicantId(Long v)  { this.applicantId = v; }
    public String getProcessKey()        { return processKey; }
    public void   setProcessKey(String v){ this.processKey = v; }
    public String getBusinessKey()        { return businessKey; }
    public void   setBusinessKey(String v){ this.businessKey = v; }
    public String getStatus()        { return status; }
    public void   setStatus(String v){ this.status = v; }
    public String getKeyword()        { return keyword; }
    public void   setKeyword(String v){ this.keyword = v; }
    public Integer getPage()        { return page; }
    public void    setPage(Integer v){ this.page = v; }
    public Integer getPageSize()        { return pageSize; }
    public void    setPageSize(Integer v){ this.pageSize = v; }
}
