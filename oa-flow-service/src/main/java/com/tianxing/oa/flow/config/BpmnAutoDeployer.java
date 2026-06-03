package com.tianxing.oa.flow.config;

import org.flowable.engine.RepositoryService;
import org.flowable.engine.repository.Deployment;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;
import org.springframework.boot.CommandLineRunner;
import org.springframework.core.annotation.Order;
import org.springframework.core.io.Resource;
import org.springframework.core.io.support.PathMatchingResourcePatternResolver;
import org.springframework.stereotype.Component;

import java.io.InputStream;
import java.security.MessageDigest;
import java.util.List;

/**
 * 启动时扫描 classpath:/processes/*.bpmn20.xml 自动部署。
 * 已经部署且内容一致的跳过；内容变化的会产生新版本。
 */
@Component
@Order(10)
public class BpmnAutoDeployer implements CommandLineRunner {

    private static final Logger log = LoggerFactory.getLogger(BpmnAutoDeployer.class);

    private final RepositoryService repo;

    public BpmnAutoDeployer(RepositoryService repo) {
        this.repo = repo;
    }

    @Override
    public void run(String... args) throws Exception {
        var resolver = new PathMatchingResourcePatternResolver();
        Resource[] resources = resolver.getResources("classpath:/processes/*.bpmn20.xml");
        log.info("发现 {} 个 BPMN 文件待自动部署", resources.length);

        for (Resource r : resources) {
            String name = r.getFilename();
            if (name == null) continue;
            byte[] bytes = r.getInputStream().readAllBytes();
            String md5 = md5(bytes);

            // 已部署版本中是否存在同名同内容的；存在则跳过
            List<Deployment> existing = repo.createDeploymentQuery()
                    .deploymentName(name)
                    .orderByDeploymentTime().desc()
                    .list();
            boolean skip = false;
            for (Deployment d : existing) {
                try (InputStream in = repo.getResourceAsStream(d.getId(), name)) {
                    if (in == null) continue;
                    if (md5.equals(md5(in.readAllBytes()))) {
                        log.info("BPMN [{}] 已部署且未变更 (deployment={}), 跳过", name, d.getId());
                        skip = true;
                        break;
                    }
                }
            }
            if (skip) continue;

            Deployment dep = repo.createDeployment()
                    .name(name)
                    .category("biz")
                    .addBytes(name, bytes)
                    .deploy();
            log.info("BPMN [{}] 已部署: deploymentId={}", name, dep.getId());
        }
    }

    private static String md5(byte[] bytes) {
        try {
            MessageDigest md = MessageDigest.getInstance("MD5");
            byte[] digest = md.digest(bytes);
            StringBuilder sb = new StringBuilder(digest.length * 2);
            for (byte b : digest) sb.append(String.format("%02x", b));
            return sb.toString();
        } catch (Exception e) {
            throw new RuntimeException(e);
        }
    }
}
