-- P3-B 知识库：分类树 + 文档（引用 sys_attachment 的 file_id 下载）
CREATE TABLE IF NOT EXISTS kb_category (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  name TEXT NOT NULL,
  parent_id INTEGER,
  sort_no INTEGER NOT NULL DEFAULT 0,
  created_at TEXT NOT NULL DEFAULT (datetime('now','localtime'))
);

CREATE TABLE IF NOT EXISTS kb_document (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  title TEXT NOT NULL,
  category_id INTEGER,
  file_id INTEGER,
  summary TEXT,
  uploader_id INTEGER,
  uploader_name TEXT,
  visible_scope TEXT NOT NULL DEFAULT 'all',   -- all/login/dept
  download_perm TEXT NOT NULL DEFAULT 'login',  -- all/login
  created_at TEXT NOT NULL DEFAULT (datetime('now','localtime'))
);
CREATE INDEX IF NOT EXISTS idx_kb_doc_cat ON kb_document(category_id);

-- seed 几个常用分类
INSERT OR IGNORE INTO kb_category(id, name, parent_id, sort_no) VALUES
  (1, '规章制度', NULL, 1),
  (2, '模板下载', NULL, 2),
  (3, '培训资料', NULL, 3),
  (4, '行业文档', NULL, 4);
