-- W7 公文管理模块 oa-doc（需求 §3.5 / 设计文档 14）。
-- MVP 范围：发文(拟稿/签发/文号自动生成) + 收文(登记/办结/督办) + 统计。
-- 后续扩展：流程审批化拟稿核稿签发、wangEditor 富文本、扫描件 OCR、归档台账导出。

-- 发文
CREATE TABLE IF NOT EXISTS doc_outgoing (
  id           INTEGER PRIMARY KEY AUTOINCREMENT,
  doc_no       VARCHAR(191)    NOT NULL UNIQUE,          -- 文号(自动生成)
  title        TEXT    NOT NULL,
  category     TEXT,                              -- 通知/通报/决定/函...
  urgency      VARCHAR(191)    NOT NULL DEFAULT 'normal', -- normal/urgent/flash
  content      TEXT,
  status       VARCHAR(191)    NOT NULL DEFAULT 'draft',  -- draft 拟稿 / reviewing 核稿 / issued 已发 / archived 归档
  drafter_id   INTEGER,
  drafter_name TEXT,
  dept_name    TEXT,
  issued_date  TEXT,
  remark       TEXT,
  created_at   TEXT    NOT NULL DEFAULT (datetime('now','localtime')),
  created_by   INTEGER,
  updated_at   TEXT    NOT NULL DEFAULT (datetime('now','localtime')),
  updated_by   INTEGER,
  deleted_at   TEXT
);
CREATE INDEX IF NOT EXISTS idx_doc_out_status ON doc_outgoing(status);

-- 收文
CREATE TABLE IF NOT EXISTS doc_incoming (
  id            INTEGER PRIMARY KEY AUTOINCREMENT,
  doc_no        TEXT,                             -- 来文文号
  title         TEXT    NOT NULL,
  source        TEXT,                             -- 来文单位
  urgency       VARCHAR(191)    NOT NULL DEFAULT 'normal',
  received_date TEXT,
  handler_id    INTEGER,                          -- 承办人
  handler_name  TEXT,
  status        VARCHAR(191)    NOT NULL DEFAULT 'registered', -- registered 登记 / handling 办理 / done 办结 / archived 归档
  due_date      TEXT,                             -- 督办截止
  remark        TEXT,
  created_at    TEXT    NOT NULL DEFAULT (datetime('now','localtime')),
  created_by    INTEGER,
  updated_at    TEXT    NOT NULL DEFAULT (datetime('now','localtime')),
  updated_by    INTEGER,
  deleted_at    TEXT
);
CREATE INDEX IF NOT EXISTS idx_doc_in_status ON doc_incoming(status);

-- 样例 seed
INSERT OR IGNORE INTO doc_outgoing(id, doc_no, title, category, status, drafter_name, dept_name, issued_date, created_by, updated_by) VALUES
  (1, '天行发〔2026〕001号', '关于开展年度安全检查的通知', '通知', 'issued', '行政部', '行政部', '2026-05-10', 1, 1),
  (2, '天行发〔2026〕002号', '关于调整办公时间的通知', '通知', 'draft', '行政部', '行政部', NULL, 1, 1);

INSERT OR IGNORE INTO doc_incoming(id, doc_no, title, source, status, handler_name, received_date, due_date, created_by, updated_by) VALUES
  (1, '集团〔2026〕012号', '关于报送季度经营数据的函', '集团总部', 'handling', '财务部', '2026-05-20', '2026-06-05', 1, 1),
  (2, '市府〔2026〕088号', '关于安全生产专项检查的通知', '市政府', 'registered', '行政部', '2026-05-25', '2026-06-10', 1, 1);
