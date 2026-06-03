-- 由 sqlite2mysql.py 从 20260527000700_biz_leave.sql 自动转换 ─ 上线前请人工 review
-- W6 业务回写示意：请假业务模块。
-- outbox_consumer 在归档 flow.approved + process_key=leave 时同步写入本表。
CREATE TABLE IF NOT EXISTS biz_leave_record (
  id            BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  instance_id   VARCHAR(191)    NOT NULL UNIQUE,           -- Flowable 实例 ID
  business_key  VARCHAR(191),
  applicant_id  INTEGER,                            -- 申请人 user_id（从 payload.applicantId）
  applicant_username TEXT,
  days REAL,
  reason        TEXT,
  outcome       TEXT,                               -- approve / reject
  approved_at   TEXT    NOT NULL DEFAULT (CURRENT_TIMESTAMP)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;
CREATE INDEX idx_leave_applicant ON biz_leave_record(applicant_id);
CREATE INDEX idx_leave_bizkey    ON biz_leave_record(business_key);


-- MySQL 表字符集统一（建表后追加）
-- 在生产 import 时，若未默认 utf8mb4，请加：
--   ALTER DATABASE oa_main CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci;
