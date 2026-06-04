-- 通知幂等键（需求复测 item3 通知闭环）。
-- flow.started / flow.task.created / 抄送 / flow.approved 等事件为「至少一次」投递，
-- 用 dedup_key 唯一索引 + INSERT OR IGNORE 天然去重，避免重复站内信。
-- 既有行 dedup_key 为 NULL；SQLite/MySQL 的 UNIQUE 索引均允许多个 NULL，不影响历史数据。
ALTER TABLE sys_notification ADD COLUMN dedup_key VARCHAR(191);
CREATE UNIQUE INDEX IF NOT EXISTS idx_notif_dedup ON sys_notification(dedup_key);
