-- P1.1 权限审计（item6）：权限变更留痕表 + 查询权限点。
-- 记录角色授权变更（role_grant）、角色属性变更（role_update）、用户角色分配（user_role_assign）；
-- before_val/after_val 为 JSON 数组文本；is_alert=1 标记异常（如普通账号被授予 super_admin）。
CREATE TABLE IF NOT EXISTS perm_change_log (
  id            INTEGER PRIMARY KEY AUTOINCREMENT,
  operator_id   INTEGER         NOT NULL,
  operator_name VARCHAR(191),
  change_type   VARCHAR(191)    NOT NULL,            -- role_grant / role_update / user_role_assign
  target_type   VARCHAR(191)    NOT NULL,            -- role / user
  target_id     VARCHAR(191)    NOT NULL,            -- role_code 或 user_id
  before_val    TEXT,                                 -- 变更前（JSON 数组：权限码/角色码）
  after_val     TEXT,                                 -- 变更后（JSON 数组）
  is_alert      INTEGER         NOT NULL DEFAULT 0,   -- 1=异常预警命中
  created_at    TEXT            NOT NULL DEFAULT (datetime('now','localtime'))
);
CREATE INDEX IF NOT EXISTS idx_pcl_target ON perm_change_log(target_type, target_id);
CREATE INDEX IF NOT EXISTS idx_pcl_alert  ON perm_change_log(is_alert, id);
CREATE INDEX IF NOT EXISTS idx_pcl_op     ON perm_change_log(operator_id, id);

-- 权限审计查询权限点（perm_type=3 接口）。super_admin 由 ensure_perm 直通。
INSERT OR IGNORE INTO org_permission(id, parent_id, perm_code, perm_name, perm_type, sort_no) VALUES
  (4801, NULL, 'org.audit.read', '权限审计查询', 3, 81);
INSERT OR IGNORE INTO org_role_permission(role_code, perm_code)
SELECT role_code, 'org.audit.read' FROM org_role WHERE role_code IN ('super_admin', 'org_admin', 'system_admin');
