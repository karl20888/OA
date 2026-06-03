-- W6 业务事件归档：Rust 端 outbox 消费器把 flow.* 事件归档到本表，
-- 业务模块可按 process_key / business_key / instance_id / routing_key 检索"流程跑完后该干啥"
CREATE TABLE IF NOT EXISTS flow_event_log (
  id           INTEGER PRIMARY KEY AUTOINCREMENT,
  outbox_id    INTEGER NOT NULL,
  routing_key  VARCHAR(191)    NOT NULL,
  process_key  VARCHAR(191),
  business_key VARCHAR(191),
  instance_id  VARCHAR(191),
  task_id      TEXT,
  payload      TEXT    NOT NULL,             -- 完整 JSON
  consumed_at  VARCHAR(191)    NOT NULL DEFAULT (datetime('now','localtime'))
);
CREATE INDEX IF NOT EXISTS idx_fel_routing  ON flow_event_log(routing_key);
CREATE INDEX IF NOT EXISTS idx_fel_proc     ON flow_event_log(process_key, business_key);
CREATE INDEX IF NOT EXISTS idx_fel_instance ON flow_event_log(instance_id);
