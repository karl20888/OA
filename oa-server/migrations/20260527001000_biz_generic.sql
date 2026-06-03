-- 通用业务归档表（覆盖 leave/expense/overtime 之外的剩余流程）
-- 凡 flow.approved/rejected 且 process_key 不在专用业务分支中的，由 outbox_consumer 默认写入此表
CREATE TABLE IF NOT EXISTS biz_generic_record (
  id            INTEGER PRIMARY KEY AUTOINCREMENT,
  instance_id   VARCHAR(191)    NOT NULL UNIQUE,
  process_key   VARCHAR(191)    NOT NULL,
  business_key  VARCHAR(191),
  applicant_id  INTEGER,
  applicant_username TEXT,
  outcome       TEXT,
  payload       TEXT    NOT NULL,           -- 完整 vars JSON
  approved_at   TEXT    NOT NULL DEFAULT (datetime('now','localtime'))
);
CREATE INDEX IF NOT EXISTS idx_gen_applicant ON biz_generic_record(applicant_id);
CREATE INDEX IF NOT EXISTS idx_gen_proc      ON biz_generic_record(process_key);
CREATE INDEX IF NOT EXISTS idx_gen_bizkey    ON biz_generic_record(business_key);
