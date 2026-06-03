package com.tianxing.oa.flow.extension;

import com.tianxing.oa.flow.integration.OrgClient;
import org.springframework.stereotype.Component;

import java.util.List;

/**
 * 候选人解析器，作为 SpEL bean "candidate" 注册。
 * BPMN 内可以这样用：
 *   <userTask flowable:assignee="${candidate.supervisor(applicantId)}"/>
 *   <userTask flowable:candidateUsers="${candidate.role('hr_manager')}"/>
 */
@Component("candidate")
public class CandidateResolverBean {

    private final OrgClient org;

    public CandidateResolverBean(OrgClient org) {
        this.org = org;
    }

    /** 直接主管（按申请人 dept 链向上查 leader）。 */
    public String supervisor(Object applicantId) {
        Long id = toLong(applicantId);
        Long uid = org.resolveFirst("supervisor", id, null);
        return uid == null ? "" : String.valueOf(uid);
    }

    /** 部门负责人（与 supervisor 同语义，留扩展位）。 */
    public String deptLeader(Object applicantId) {
        return supervisor(applicantId);
    }

    /** 顶级负责人 / CEO。 */
    public String topLeader(Object applicantId) {
        Long id = toLong(applicantId);
        Long uid = org.resolveFirst("top_leader", id, null);
        return uid == null ? "" : String.valueOf(uid);
    }

    /** 按角色 code 解析为逗号分隔的多候选人字符串（Flowable candidateUsers 接受）。 */
    public String role(String roleCode) {
        List<Long> ids = org.resolve("role", null, roleCode);
        return joinIds(ids);
    }

    /** 指定 user id。 */
    public String user(Object userId) {
        Long id = toLong(userId);
        return id == null ? "" : String.valueOf(id);
    }

    private static Long toLong(Object v) {
        if (v == null) return null;
        if (v instanceof Number)  return ((Number) v).longValue();
        try { return Long.parseLong(v.toString()); }
        catch (Exception e) { return null; }
    }

    private static String joinIds(List<Long> ids) {
        if (ids == null || ids.isEmpty()) return "";
        StringBuilder sb = new StringBuilder();
        for (int i = 0; i < ids.size(); i++) {
            if (i > 0) sb.append(',');
            sb.append(ids.get(i));
        }
        return sb.toString();
    }
}
