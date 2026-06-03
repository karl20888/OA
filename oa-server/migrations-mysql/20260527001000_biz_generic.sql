-- 由 sqlite2mysql.py 从 20260527001000_biz_generic.sql 自动转换 ─ 上线前请人工 review
-- 通用业务归档表（覆盖 leave/expense/overtime 之外的剩余流程）
-- 凡 flow.approved/rejected 且 process_key 不在专用业务分支中的，由 outbox_consumer 默认写入此表
CREATE TABLE IF NOT EXISTS biz_generic_record (
  id            BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  instance_id   VARCHAR(191)    NOT NULL UNIQUE,
  process_key   VARCHAR(191)    NOT NULL,
  business_key  VARCHAR(191),
  applicant_id  INTEGER,
  applicant_username TEXT,
  outcome       TEXT,
  payload       TEXT    NOT NULL,           -- 完整 vars JSON
  approved_at   TEXT    NOT NULL DEFAULT (CURRENT_TIMESTAMP)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;
CREATE INDEX idx_gen_applicant ON biz_generic_record(applicant_id);
CREATE INDEX idx_gen_proc      ON biz_generic_record(process_key);
CREATE INDEX idx_gen_bizkey    ON biz_generic_record(business_key);


-- MySQL 表字符集统一（建表后追加）
-- 在生产 import 时，若未默认 utf8mb4，请加：
--   ALTER DATABASE oa_main CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci;
