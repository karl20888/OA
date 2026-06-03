-- 由 sqlite2mysql.py 从 20260527000000_init.sql 自动转换 ─ 上线前请人工 review
-- 骨架阶段占位迁移：让 sqlx::migrate! 宏可正常编译
-- 后续按 docs/设计文档/03-数据库设计.md 全量补齐
CREATE TABLE IF NOT EXISTS oa_meta (
  id      BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  name    TEXT NOT NULL,
  value   TEXT,
  created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

INSERT INTO oa_meta(name, value) VALUES ('schema_version', '0.1.0');


-- MySQL 表字符集统一（建表后追加）
-- 在生产 import 时，若未默认 utf8mb4，请加：
--   ALTER DATABASE oa_main CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci;
