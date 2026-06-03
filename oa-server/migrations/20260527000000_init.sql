-- 骨架阶段占位迁移：让 sqlx::migrate! 宏可正常编译
-- 后续按 docs/设计文档/03-数据库设计.md 全量补齐
CREATE TABLE IF NOT EXISTS oa_meta (
  id      INTEGER PRIMARY KEY AUTOINCREMENT,
  name    TEXT NOT NULL,
  value   TEXT,
  created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP
);

INSERT INTO oa_meta(name, value) VALUES ('schema_version', '0.1.0');
