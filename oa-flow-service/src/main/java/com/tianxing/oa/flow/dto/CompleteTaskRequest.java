package com.tianxing.oa.flow.dto;

import java.util.Map;

public class CompleteTaskRequest {
    /** approve / reject / refuse / 自定义；默认 approve。 */
    private String outcome;
    private String comment;
    private Map<String, Object> variables;

    public String getOutcome()        { return outcome; }
    public void   setOutcome(String v){ this.outcome = v; }
    public String getComment()        { return comment; }
    public void   setComment(String v){ this.comment = v; }
    public Map<String, Object> getVariables()        { return variables; }
    public void                setVariables(Map<String, Object> v){ this.variables = v; }
}
