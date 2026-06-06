-- 由 sqlite2mysql.py 从 20260606170000_doc_incoming_supervise.sql 自动转换 ─ 上线前请人工 review
-- P3-E3 公文督办：收文办理进度字段。
-- supervisor_name(督办人) + due_date(督办截止) 列已在;此处补 progress(办理进度 0-100)。
-- 配套新增端点:督办指派(更新督办人/截止)、进度更新、逾期催办(发 sys_notification 提醒承办人)。
ALTER TABLE doc_incoming ADD COLUMN progress INTEGER DEFAULT 0;


-- MySQL 表字符集统一（建表后追加）
-- 在生产 import 时，若未默认 utf8mb4，请加：
--   ALTER DATABASE oa_main CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci;
