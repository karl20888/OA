-- P1.6 消息中心增强（item2）：通知置顶。
ALTER TABLE sys_notification ADD COLUMN is_pinned INTEGER NOT NULL DEFAULT 0;
CREATE INDEX IF NOT EXISTS idx_notif_pinned ON sys_notification(user_id, is_pinned, id);
