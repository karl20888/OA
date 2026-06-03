package com.tianxing.oa.flow.api;

import com.tianxing.oa.flow.dto.InstanceQuery;
import com.tianxing.oa.flow.dto.PageResp;
import com.tianxing.oa.flow.dto.StartInstanceRequest;
import com.tianxing.oa.flow.security.CurrentUser;
import com.tianxing.oa.flow.service.FlowInstanceService;
import org.springframework.web.bind.annotation.*;

import java.util.HashMap;
import java.util.List;
import java.util.Map;

@RestController
@RequestMapping("/internal/v1/flow-engine")
public class InstanceController {

    private final FlowInstanceService svc;

    public InstanceController(FlowInstanceService svc) {
        this.svc = svc;
    }

    @PostMapping("/instances")
    public Map<String, Object> start(@RequestBody StartInstanceRequest req) {
        // 若调用方未显式给 applicantId，使用当前 JWT 中的 uid
        if (req.getApplicantId() == null) {
            CurrentUser.UserContext me = CurrentUser.get();
            if (!me.isAnonymous()) {
                req.setApplicantId(me.getUserId());
                if (req.getApplicantUsername() == null) {
                    req.setApplicantUsername(me.getUsername());
                }
            }
        }
        return svc.start(req);
    }

    @GetMapping("/instances/{id}")
    public Map<String, Object> get(@PathVariable String id) {
        Map<String, Object> r = svc.getDetail(id);
        if (r == null) {
            Map<String, Object> err = new HashMap<>();
            err.put("error", "not_found");
            err.put("id",    id);
            return err;
        }
        return r;
    }

    @GetMapping("/instances/{id}/history")
    public List<Map<String, Object>> history(@PathVariable String id) {
        return svc.history(id);
    }

    @GetMapping("/instances/{id}/comments")
    public List<Map<String, Object>> comments(@PathVariable String id) {
        return svc.listComments(id);
    }

    @PostMapping("/instances/{id}/withdraw")
    public Map<String, Object> withdraw(@PathVariable String id, @RequestBody(required = false) ReasonReq req) {
        svc.withdraw(id, req != null ? req.getReason() : null, currentUserId());
        Map<String, Object> ok = new HashMap<>();
        ok.put("ok", true);
        return ok;
    }

    @PostMapping("/instances/{id}/terminate")
    public Map<String, Object> terminate(@PathVariable String id, @RequestBody(required = false) ReasonReq req) {
        svc.terminate(id, req != null ? req.getReason() : null, currentUserId());
        Map<String, Object> ok = new HashMap<>();
        ok.put("ok", true);
        return ok;
    }

    private static Long currentUserId() {
        CurrentUser.UserContext me = CurrentUser.get();
        return me.isAnonymous() ? null : me.getUserId();
    }

    @PostMapping("/instances/search")
    public PageResp<Map<String, Object>> search(@RequestBody InstanceQuery q) {
        return svc.search(q);
    }

    public static class ReasonReq {
        private String reason;
        public String getReason()        { return reason; }
        public void   setReason(String v){ this.reason = v; }
    }
}
