-- 由 sqlite2mysql.py 从 20260604140000_knowledge.sql 自动转换 ─ 上线前请人工 review
-- P3-B 知识库：分类树 + 文档（引用 sys_attachment 的 file_id 下载）
CREATE TABLE IF NOT EXISTS kb_category (
  id BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  name TEXT NOT NULL,
  parent_id INTEGER,
  sort_no INTEGER NOT NULL DEFAULT 0,
  created_at VARCHAR(191) NOT NULL DEFAULT (CURRENT_TIMESTAMP)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

CREATE TABLE IF NOT EXISTS kb_document (
  id BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  title TEXT NOT NULL,
  category_id INTEGER,
  file_id INTEGER,
  summary TEXT,
  uploader_id INTEGER,
  uploader_name TEXT,
  visible_scope TEXT NOT NULL DEFAULT ('all'),   -- all/login/dept
  download_perm TEXT NOT NULL DEFAULT ('login'),  -- all/login
  created_at VARCHAR(191) NOT NULL DEFAULT (CURRENT_TIMESTAMP)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;
CREATE INDEX idx_kb_doc_cat ON kb_document(category_id);

-- seed 几个常用分类
INSERT IGNORE INTO kb_category(id, name, parent_id, sort_no) VALUES
  (1, '规章制度', NULL, 1),
  (2, '模板下载', NULL, 2),
  (3, '培训资料', NULL, 3),
  (4, '行业文档', NULL, 4);


-- MySQL 表字符集统一（建表后追加）
-- 在生产 import 时，若未默认 utf8mb4，请加：
--   ALTER DATABASE oa_main CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci;
