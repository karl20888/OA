-- 由 sqlite2mysql.py 从 20260604130000_org_transfer_log.sql 自动转换 ─ 上线前请人工 review
-- 人员调动留痕（需求3.2 / item7）：每次跨部门调动记一条，不走审批、直接生效。
CREATE TABLE IF NOT EXISTS org_transfer_log (
  id             BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  user_id        INTEGER NOT NULL,
  user_name      TEXT,
  from_dept_id   INTEGER,
  from_dept_name TEXT,
  to_dept_id     INTEGER,
  to_dept_name   TEXT,
  operator_id    INTEGER,
  operator_name  TEXT,
  reason         TEXT,
  created_at     VARCHAR(191) NOT NULL DEFAULT (CURRENT_TIMESTAMP)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;
CREATE INDEX idx_transfer_user ON org_transfer_log(user_id);
CREATE INDEX idx_transfer_time ON org_transfer_log(created_at);


-- MySQL 表字符集统一（建表后追加）
-- 在生产 import 时，若未默认 utf8mb4，请加：
--   ALTER DATABASE oa_main CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci;
