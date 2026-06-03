-- 由 sqlite2mysql.py 从 20260603004000_doc_enhance.sql 自动转换 ─ 上线前请人工 review
-- P3.1 公文增强（item12 收文办理 / item13 归档 / item14 督办）。
-- 收文加 拟办人/批阅人/督办人/分类/部门/归档时间字段 + 流转追溯日志表。
ALTER TABLE doc_incoming ADD COLUMN category VARCHAR(191);          -- 公文类型（归档分类）
ALTER TABLE doc_incoming ADD COLUMN dept_name VARCHAR(191);        -- 承办部门（归档分类）
ALTER TABLE doc_incoming ADD COLUMN assignee_name VARCHAR(191);    -- 拟办人
ALTER TABLE doc_incoming ADD COLUMN assign_opinion TEXT;          -- 拟办意见
ALTER TABLE doc_incoming ADD COLUMN reviewer_name VARCHAR(191);    -- 批阅人
ALTER TABLE doc_incoming ADD COLUMN review_opinion TEXT;          -- 批阅意见
ALTER TABLE doc_incoming ADD COLUMN supervisor_name VARCHAR(191);  -- 督办人
ALTER TABLE doc_incoming ADD COLUMN archived_at TEXT;             -- 归档时间

-- 流转追溯（收文/发文通用）：register/assign/review/circulate/complete/archive
CREATE TABLE IF NOT EXISTS doc_flow_log (
  id            BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  doc_id        INTEGER      NOT NULL,
  doc_type      VARCHAR(191) NOT NULL DEFAULT 'incoming',
  action        VARCHAR(191) NOT NULL,
  operator_id   INTEGER,
  operator_name VARCHAR(191),
  opinion       TEXT,
  acted_at      TEXT NOT NULL DEFAULT (CURRENT_TIMESTAMP)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;
CREATE INDEX idx_docflow ON doc_flow_log(doc_type, doc_id);

INSERT IGNORE INTO org_permission(id, parent_id, perm_code, perm_name, perm_type, sort_no) VALUES
  (4025, NULL, 'doc.incoming.handle', '收文办理(拟办/批阅)', 3, 25),
  (4026, NULL, 'doc.archive',         '公文归档',            3, 26);
INSERT IGNORE INTO org_role_permission(role_code, perm_code)
SELECT r.role_code, p.perm_code FROM org_role r, org_permission p
  WHERE p.perm_code IN ('doc.incoming.handle', 'doc.archive')
    AND r.role_code IN ('super_admin', 'org_admin', 'admin_clerk');


-- MySQL 表字符集统一（建表后追加）
-- 在生产 import 时，若未默认 utf8mb4，请加：
--   ALTER DATABASE oa_main CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci;
