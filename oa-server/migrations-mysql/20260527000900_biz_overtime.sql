-- 由 sqlite2mysql.py 从 20260527000900_biz_overtime.sql 自动转换 ─ 上线前请人工 review
-- 加班业务回写表（W6 业务回写扩展第 3 条）
CREATE TABLE IF NOT EXISTS biz_overtime_record (
  id            BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  instance_id   VARCHAR(191)    NOT NULL UNIQUE,
  business_key  VARCHAR(191),
  applicant_id  INTEGER,
  applicant_username TEXT,
  hours REAL,
  reason        TEXT,
  ot_date       TEXT,
  outcome       TEXT,
  approved_at   TEXT    NOT NULL DEFAULT (CURRENT_TIMESTAMP)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;
CREATE INDEX idx_overtime_applicant ON biz_overtime_record(applicant_id);


-- MySQL 表字符集统一（建表后追加）
-- 在生产 import 时，若未默认 utf8mb4，请加：
--   ALTER DATABASE oa_main CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci;
