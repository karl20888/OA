package com.tianxing.oa.flow.dto;

public class TransferTaskRequest {
    private String toUserId;
    private String comment;

    public String getToUserId()        { return toUserId; }
    public void   setToUserId(String v){ this.toUserId = v; }
    public String getComment()         { return comment; }
    public void   setComment(String v) { this.comment = v; }
}
