-- 人员调动留痕（需求3.2 / item7）：每次跨部门调动记一条，不走审批、直接生效。
CREATE TABLE IF NOT EXISTS org_transfer_log (
  id             INTEGER PRIMARY KEY AUTOINCREMENT,
  user_id        INTEGER NOT NULL,
  user_name      TEXT,
  from_dept_id   INTEGER,
  from_dept_name TEXT,
  to_dept_id     INTEGER,
  to_dept_name   TEXT,
  operator_id    INTEGER,
  operator_name  TEXT,
  reason         TEXT,
  created_at     TEXT NOT NULL DEFAULT (datetime('now','localtime'))
);
CREATE INDEX IF NOT EXISTS idx_transfer_user ON org_transfer_log(user_id);
CREATE INDEX IF NOT EXISTS idx_transfer_time ON org_transfer_log(created_at);
