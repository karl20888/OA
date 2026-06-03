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

    /** 直接主管 List（会签/或签 collection 用）。单值场景包成单元素 List。 */
    public List<String> supervisorList(Object applicantId) {
        return singletonOrEmpty(supervisor(applicantId));
    }

    /** 部门负责人 List（与 supervisorList 同语义，留扩展位）。 */
    public List<String> deptLeaderList(Object applicantId) {
        return singletonOrEmpty(deptLeader(applicantId));
    }

    /** 顶级负责人 List。 */
    public List<String> topLeaderList(Object applicantId) {
        Long id = toLong(applicantId);
        List<Long> ids = org.resolve("top_leader", id, null);
        return toStringList(ids);
    }

    /** 指定 user id List。单元素或空。 */
    public List<String> userList(Object userId) {
        return singletonOrEmpty(user(userId));
    }

    /** 按角色 code 解析为候选人 id 字符串 List（multiInstance collection 用）。 */
    public List<String> roleList(String roleCode) {
        List<Long> ids = org.resolve("role", null, roleCode);
        return toStringList(ids);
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

    /** 把单个 id 字符串包成 List；空串返回空 List。 */
    private static List<String> singletonOrEmpty(String id) {
        if (id == null || id.isEmpty()) return java.util.Collections.emptyList();
        return java.util.Collections.singletonList(id);
    }

    /** Long 列表转 String 列表（过滤 null）。 */
    private static List<String> toStringList(List<Long> ids) {
        if (ids == null || ids.isEmpty()) return java.util.Collections.emptyList();
        List<String> out = new java.util.ArrayList<>(ids.size());
        for (Long id : ids) {
            if (id != null) out.add(String.valueOf(id));
        }
        return out;
    }
}
