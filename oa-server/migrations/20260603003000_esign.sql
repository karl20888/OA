-- P2.3 电子签章（诺慧签联动，item8）：签章流水表 + 权限点。
-- provider=mock 时本地模拟签章；切 nuohuiqian 走真实外呼（适配器骨架已留配置位）。
CREATE TABLE IF NOT EXISTS integ_esign_log (
  id           INTEGER PRIMARY KEY AUTOINCREMENT,
  provider     VARCHAR(191) NOT NULL DEFAULT 'mock',
  biz_type     VARCHAR(191),                 -- 关联业务（如 seal-apply）
  biz_id       VARCHAR(191),                 -- 关联业务 id / 流程 instanceId
  file_name    VARCHAR(191),
  seal_name    VARCHAR(191),
  status       VARCHAR(191) NOT NULL DEFAULT 'pending',  -- pending / signed / failed
  sign_no      VARCHAR(191),                 -- 签章流水号（provider 返回）
  operator_id  INTEGER,
  created_at   TEXT NOT NULL DEFAULT (datetime('now','localtime'))
);
CREATE INDEX IF NOT EXISTS idx_esign_biz ON integ_esign_log(biz_type, biz_id);

INSERT OR IGNORE INTO org_permission(id, parent_id, perm_code, perm_name, perm_type, sort_no) VALUES
  (4044, NULL, 'integ.esign.sign', '电子签章', 3, 44);
INSERT OR IGNORE INTO org_role_permission(role_code, perm_code)
SELECT role_code, 'integ.esign.sign' FROM org_role
  WHERE role_code IN ('super_admin', 'org_admin', 'system_admin', 'admin_clerk');
