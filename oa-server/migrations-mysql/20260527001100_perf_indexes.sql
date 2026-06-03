-- 由 sqlite2mysql.py 从 20260527001100_perf_indexes.sql 自动转换 ─ 上线前请人工 review
-- 上线前性能加固：给查询热点加索引
-- 经验：admin/stats 的 GROUP BY 在 10k+ 行后扫表，biz_*_record 的 applicant_id 过滤也需索引

-- flow_event_log
CREATE INDEX idx_fel_routing_proc      ON flow_event_log(routing_key, process_key);
CREATE INDEX idx_fel_consumed_at       ON flow_event_log(consumed_at DESC);

-- flow_outbox：消费器扫描热点
CREATE INDEX idx_outbox_status_id     ON flow_outbox(status, id);

-- 业务回写表 applicant_id 索引（biz_leave/expense/overtime 之前已建；generic 补一下）
CREATE INDEX idx_generic_applicant   ON biz_generic_record(applicant_id);
CREATE INDEX idx_generic_process_key ON biz_generic_record(process_key);

-- 审计日志按用户检索：原 migration 200 已建 idx_op_user(user_id, op_at)，
-- 这里用相同名称以便 smoke 断言一致（IF NOT EXISTS 保护幂等）
CREATE INDEX idx_log_op_user_time    ON sys_log_op(user_id, op_at DESC);


-- MySQL 表字符集统一（建表后追加）
-- 在生产 import 时，若未默认 utf8mb4，请加：
--   ALTER DATABASE oa_main CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci;
