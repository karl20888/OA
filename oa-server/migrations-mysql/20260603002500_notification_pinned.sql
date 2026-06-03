-- 由 sqlite2mysql.py 从 20260603002500_notification_pinned.sql 自动转换 ─ 上线前请人工 review
-- P1.6 消息中心增强（item2）：通知置顶。
ALTER TABLE sys_notification ADD COLUMN is_pinned INTEGER NOT NULL DEFAULT 0;
CREATE INDEX idx_notif_pinned ON sys_notification(user_id, is_pinned, id);


-- MySQL 表字符集统一（建表后追加）
-- 在生产 import 时，若未默认 utf8mb4，请加：
--   ALTER DATABASE oa_main CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci;
