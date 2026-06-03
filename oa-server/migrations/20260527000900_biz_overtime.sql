-- 加班业务回写表（W6 业务回写扩展第 3 条）
CREATE TABLE IF NOT EXISTS biz_overtime_record (
  id            INTEGER PRIMARY KEY AUTOINCREMENT,
  instance_id   VARCHAR(191)    NOT NULL UNIQUE,
  business_key  TEXT,
  applicant_id  INTEGER,
  applicant_username TEXT,
  hours         REAL,
  reason        TEXT,
  ot_date       TEXT,
  outcome       TEXT,
  approved_at   TEXT    NOT NULL DEFAULT (datetime('now','localtime'))
);
CREATE INDEX IF NOT EXISTS idx_overtime_applicant ON biz_overtime_record(applicant_id);
