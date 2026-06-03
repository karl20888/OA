package com.tianxing.oa.flow.service;

import org.flowable.engine.RepositoryService;
import org.flowable.engine.repository.ProcessDefinition;
import org.springframework.stereotype.Component;

import java.util.concurrent.ConcurrentHashMap;

/**
 * 进程内流程定义缓存。
 *
 * <p>流程定义一经部署即不可变（同一 processDefinitionId 永远对应同一 key/name/category），
 * 故适合用 {@link ConcurrentHashMap} 做无失效缓存。用于消除待办/实例/历史列表逐条
 * {@code createProcessDefinitionQuery().singleResult()} 造成的 N+1 查询。
 *
 * <p>仅缓存列表 VO 所需的轻量字段（key/name/category/version），不持有 ProcessDefinition
 * 整对象，避免内存占用。
 */
@Component
public class ProcessDefinitionCache {

    private final RepositoryService repositoryService;
    private final ConcurrentHashMap<String, Meta> cache = new ConcurrentHashMap<>();

    public ProcessDefinitionCache(RepositoryService repositoryService) {
        this.repositoryService = repositoryService;
    }

    /** 按 processDefinitionId 取轻量元信息；缓存未命中则查库回填。defId 为空返回 null。 */
    public Meta get(String processDefinitionId) {
        if (processDefinitionId == null || processDefinitionId.isEmpty()) {
            return null;
        }
        return cache.computeIfAbsent(processDefinitionId, id -> {
            ProcessDefinition pd = repositoryService.createProcessDefinitionQuery()
                    .processDefinitionId(id)
                    .singleResult();
            if (pd == null) {
                return Meta.EMPTY;
            }
            return new Meta(pd.getKey(), pd.getName(), pd.getCategory(), pd.getVersion());
        });
    }

    /** 流程定义轻量元信息（不可变）。 */
    public static final class Meta {
        static final Meta EMPTY = new Meta(null, null, null, null);

        private final String key;
        private final String name;
        private final String category;
        private final Integer version;

        Meta(String key, String name, String category, Integer version) {
            this.key = key;
            this.name = name;
            this.category = category;
            this.version = version;
        }

        public String getKey() {
            return key;
        }

        public String getName() {
            return name;
        }

        public String getCategory() {
            return category;
        }

        public Integer getVersion() {
            return version;
        }
    }
}
