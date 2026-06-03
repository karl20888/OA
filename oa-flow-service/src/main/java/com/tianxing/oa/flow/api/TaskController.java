package com.tianxing.oa.flow.api;

import com.tianxing.oa.flow.dto.CompleteTaskRequest;
import com.tianxing.oa.flow.dto.PageResp;
import com.tianxing.oa.flow.dto.TaskQuery;
import com.tianxing.oa.flow.dto.TransferTaskRequest;
import com.tianxing.oa.flow.security.CurrentUser;
import com.tianxing.oa.flow.service.FlowTaskService;
import org.springframework.web.bind.annotation.*;

import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;

@RestController
@RequestMapping("/internal/v1/flow-engine")
public class TaskController {

    private final FlowTaskService svc;

    public TaskController(FlowTaskService svc) {
        this.svc = svc;
    }

    @PostMapping("/tasks/search")
    public PageResp<Map<String, Object>> search(@RequestBody TaskQuery q) {
        return svc.search(q);
    }

    @PostMapping("/tasks/{id}/complete")
    public Map<String, Object> complete(@PathVariable String id,
                                        @RequestBody(required = false) CompleteTaskRequest req) {
        Long uid = currentUserId();
        svc.complete(id, req, uid);
        return ok();
    }

    @PostMapping("/tasks/{id}/reject")
    public Map<String, Object> reject(@PathVariable String id,
                                      @RequestBody(required = false) RejectReq req) {
        Long uid = currentUserId();
        svc.reject(id, req != null ? req.getComment() : null, uid);
        return ok();
    }

    @PostMapping("/tasks/{id}/transfer")
    public Map<String, Object> transfer(@PathVariable String id,
                                        @RequestBody TransferTaskRequest req) {
        Long uid = currentUserId();
        svc.transfer(id, req.getToUserId(), req.getComment(), uid);
        return ok();
    }

    @PostMapping("/tasks/{id}/claim")
    public Map<String, Object> claim(@PathVariable String id,
                                     @RequestBody(required = false) Map<String, Object> req) {
        Long uid = currentUserId();
        String user = (req != null && req.get("userId") != null)
                ? String.valueOf(req.get("userId"))
                : (uid != null ? String.valueOf(uid) : null);
        if (user == null) throw new IllegalArgumentException("userId 必填");
        svc.claim(id, user);
        return ok();
    }

    @PostMapping("/tasks/{id}/countersign")
    public Map<String, Object> countersign(@PathVariable String id,
                                           @RequestBody CountersignReq req) {
        Long uid = currentUserId();
        List<String> users = new ArrayList<>();
        if (req != null && req.getUserIds() != null) {
            for (Object u : req.getUserIds()) {
                if (u == null) continue;
                users.add(String.valueOf(u));
            }
        }
        svc.countersign(id, users, req != null ? req.getComment() : null, uid);
        return ok();
    }

    @PostMapping("/tasks/{id}/return")
    public Map<String, Object> returnToNode(@PathVariable String id,
                                            @RequestBody ReturnReq req) {
        Long uid = currentUserId();
        svc.returnToNode(id,
                req != null ? req.getTargetActivityId() : null,
                req != null ? req.getComment()          : null,
                uid);
        return ok();
    }

    private static Long currentUserId() {
        CurrentUser.UserContext me = CurrentUser.get();
        return me.isAnonymous() ? null : me.getUserId();
    }

    private static Map<String, Object> ok() {
        Map<String, Object> m = new HashMap<>();
        m.put("ok", true);
        return m;
    }

    public static class RejectReq {
        private String comment;
        public String getComment()        { return comment; }
        public void   setComment(String v){ this.comment = v; }
    }

    public static class CountersignReq {
        private List<Object> userIds;
        private String       comment;
        public List<Object> getUserIds()        { return userIds; }
        public void         setUserIds(List<Object> v){ this.userIds = v; }
        public String       getComment()        { return comment; }
        public void         setComment(String v){ this.comment = v; }
    }

    public static class ReturnReq {
        private String targetActivityId;
        private String comment;
        public String getTargetActivityId()        { return targetActivityId; }
        public void   setTargetActivityId(String v){ this.targetActivityId = v; }
        public String getComment()        { return comment; }
        public void   setComment(String v){ this.comment = v; }
    }
}
