-- 由 sqlite2mysql.py 从 20260603003000_esign.sql 自动转换 ─ 上线前请人工 review
-- P2.3 电子签章（诺慧签联动，item8）：签章流水表 + 权限点。
-- provider=mock 时本地模拟签章；切 nuohuiqian 走真实外呼（适配器骨架已留配置位）。
CREATE TABLE IF NOT EXISTS integ_esign_log (
  id           BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  provider     VARCHAR(191) NOT NULL DEFAULT 'mock',
  biz_type     VARCHAR(191),                 -- 关联业务（如 seal-apply）
  biz_id       VARCHAR(191),                 -- 关联业务 id / 流程 instanceId
  file_name    VARCHAR(191),
  seal_name    VARCHAR(191),
  status       VARCHAR(191) NOT NULL DEFAULT 'pending',  -- pending / signed / failed
  sign_no      VARCHAR(191),                 -- 签章流水号（provider 返回）
  operator_id  INTEGER,
  created_at   VARCHAR(191) NOT NULL DEFAULT (CURRENT_TIMESTAMP)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;
CREATE INDEX idx_esign_biz ON integ_esign_log(biz_type, biz_id);

INSERT IGNORE INTO org_permission(id, parent_id, perm_code, perm_name, perm_type, sort_no) VALUES
  (4044, NULL, 'integ.esign.sign', '电子签章', 3, 44);
INSERT IGNORE INTO org_role_permission(role_code, perm_code)
SELECT role_code, 'integ.esign.sign' FROM org_role
  WHERE role_code IN ('super_admin', 'org_admin', 'system_admin', 'admin_clerk');


-- MySQL 表字符集统一（建表后追加）
-- 在生产 import 时，若未默认 utf8mb4，请加：
--   ALTER DATABASE oa_main CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci;
