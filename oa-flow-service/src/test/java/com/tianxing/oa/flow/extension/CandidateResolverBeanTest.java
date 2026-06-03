package com.tianxing.oa.flow.extension;

import com.tianxing.oa.flow.integration.OrgClient;
import org.junit.jupiter.api.Test;

import java.util.Arrays;
import java.util.Collections;
import java.util.List;

import static org.junit.jupiter.api.Assertions.*;
import static org.mockito.Mockito.*;

class CandidateResolverBeanTest {

    @Test
    void roleList_returnsAllCandidatesAsStrings() {
        OrgClient org = mock(OrgClient.class);
        when(org.resolve(eq("role"), isNull(), eq("hr"))).thenReturn(Arrays.asList(11L, 22L, 33L));
        CandidateResolverBean bean = new CandidateResolverBean(org);

        List<String> ids = bean.roleList("hr");

        assertEquals(Arrays.asList("11", "22", "33"), ids);
    }

    @Test
    void supervisorList_singleElementFromResolveFirst() {
        OrgClient org = mock(OrgClient.class);
        when(org.resolveFirst(eq("supervisor"), eq(7L), isNull())).thenReturn(99L);
        CandidateResolverBean bean = new CandidateResolverBean(org);

        assertEquals(Collections.singletonList("99"), bean.supervisorList(7L));
        assertEquals(Collections.singletonList("99"), bean.deptLeaderList(7L));
    }

    @Test
    void topLeaderList_usesFullResolve() {
        OrgClient org = mock(OrgClient.class);
        when(org.resolve(eq("top_leader"), eq(7L), isNull())).thenReturn(Arrays.asList(1L, 2L));
        CandidateResolverBean bean = new CandidateResolverBean(org);

        assertEquals(Arrays.asList("1", "2"), bean.topLeaderList(7L));
    }

    @Test
    void userList_and_emptyCases() {
        OrgClient org = mock(OrgClient.class);
        when(org.resolveFirst(eq("supervisor"), eq(7L), isNull())).thenReturn(null);
        CandidateResolverBean bean = new CandidateResolverBean(org);

        assertEquals(Collections.singletonList("42"), bean.userList(42L));
        assertTrue(bean.supervisorList(7L).isEmpty());   // resolveFirst null → 空 List
        assertTrue(bean.userList(null).isEmpty());        // user(null) → "" → 空 List
    }
}
