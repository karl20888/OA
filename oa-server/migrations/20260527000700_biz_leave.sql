-- W6 业务回写示意：请假业务模块。
-- outbox_consumer 在归档 flow.approved + process_key=leave 时同步写入本表。
CREATE TABLE IF NOT EXISTS biz_leave_record (
  id            INTEGER PRIMARY KEY AUTOINCREMENT,
  instance_id   VARCHAR(191)    NOT NULL UNIQUE,           -- Flowable 实例 ID
  business_key  VARCHAR(191),
  applicant_id  INTEGER,                            -- 申请人 user_id（从 payload.applicantId）
  applicant_username TEXT,
  days          REAL,
  reason        TEXT,
  outcome       TEXT,                               -- approve / reject
  approved_at   TEXT    NOT NULL DEFAULT (datetime('now','localtime'))
);
CREATE INDEX IF NOT EXISTS idx_leave_applicant ON biz_leave_record(applicant_id);
CREATE INDEX IF NOT EXISTS idx_leave_bizkey    ON biz_leave_record(business_key);
