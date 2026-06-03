package com.tianxing.oa.flow.dto;

import java.util.List;

public class PageResp<T> {
    private long total;
    private int  page;
    private int  pageSize;
    private List<T> items;

    public PageResp() {}
    public PageResp(long total, int page, int pageSize, List<T> items) {
        this.total = total; this.page = page; this.pageSize = pageSize; this.items = items;
    }

    public long getTotal()        { return total; }
    public void setTotal(long v)  { this.total = v; }
    public int  getPage()         { return page; }
    public void setPage(int v)    { this.page = v; }
    public int  getPageSize()       { return pageSize; }
    public void setPageSize(int v)  { this.pageSize = v; }
    public List<T> getItems()         { return items; }
    public void    setItems(List<T> v){ this.items = v; }
}
