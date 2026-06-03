-- 报销业务回写表（W6 业务回写扩展第 2 条）
CREATE TABLE IF NOT EXISTS biz_expense_record (
  id            INTEGER PRIMARY KEY AUTOINCREMENT,
  instance_id   VARCHAR(191)    NOT NULL UNIQUE,
  business_key  VARCHAR(191),
  applicant_id  INTEGER,
  applicant_username TEXT,
  amount        REAL,
  category      TEXT,
  title         TEXT,
  outcome       TEXT,
  approved_at   TEXT    NOT NULL DEFAULT (datetime('now','localtime'))
);
CREATE INDEX IF NOT EXISTS idx_expense_applicant ON biz_expense_record(applicant_id);
CREATE INDEX IF NOT EXISTS idx_expense_bizkey    ON biz_expense_record(business_key);
