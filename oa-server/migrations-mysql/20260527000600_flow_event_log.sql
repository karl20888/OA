-- 由 sqlite2mysql.py 从 20260527000600_flow_event_log.sql 自动转换 ─ 上线前请人工 review
-- W6 业务事件归档：Rust 端 outbox 消费器把 flow.* 事件归档到本表，
-- 业务模块可按 process_key / business_key / instance_id / routing_key 检索"流程跑完后该干啥"
CREATE TABLE IF NOT EXISTS flow_event_log (
  id           BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  outbox_id    INTEGER NOT NULL,
  routing_key  VARCHAR(191)    NOT NULL,
  process_key  VARCHAR(191),
  business_key VARCHAR(191),
  instance_id  VARCHAR(191),
  task_id      TEXT,
  payload      TEXT    NOT NULL,             -- 完整 JSON
  consumed_at  VARCHAR(191)    NOT NULL DEFAULT (CURRENT_TIMESTAMP)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;
CREATE INDEX idx_fel_routing  ON flow_event_log(routing_key);
CREATE INDEX idx_fel_proc     ON flow_event_log(process_key, business_key);
CREATE INDEX idx_fel_instance ON flow_event_log(instance_id);


-- MySQL 表字符集统一（建表后追加）
-- 在生产 import 时，若未默认 utf8mb4，请加：
--   ALTER DATABASE oa_main CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci;
