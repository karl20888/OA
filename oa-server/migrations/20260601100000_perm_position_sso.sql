-- 专用 perm 码：岗位写 / SSO 绑定写
-- 背景：此前 oa-org 岗位增删改「凑用」org.company.update，oa-integ SSO 绑定增删改「凑用」
-- integ.webhook.write。本迁移补两个语义专用的接口权限点（perm_type=3）并按角色授权，
-- 调用点同步改为专码（org.position.write / integ.sso.write），最小权限、语义清晰。
-- ensure_perm 对 super_admin 直接放行；此处仍显式授予 super_admin 作 seed 兜底。

-- ── 接口权限点（perm_type=3）──
INSERT OR IGNORE INTO org_permission(id, parent_id, perm_code, perm_name, perm_type, sort_no) VALUES
  (4051, NULL, 'org.position.write', '岗位增删改',     3, 51),
  (4052, NULL, 'integ.sso.write',    'SSO 绑定增删改', 3, 52);

-- ── super_admin 兜底：两个新权限点 ──
INSERT OR IGNORE INTO org_role_permission(role_code, perm_code) VALUES
  ('super_admin', 'org.position.write'),
  ('super_admin', 'integ.sso.write');

-- ── org_admin：组织管理员既管组织（含岗位），亦覆盖业务模块（含 integ.*）──
INSERT OR IGNORE INTO org_role_permission(role_code, perm_code) VALUES
  ('org_admin', 'org.position.write'),
  ('org_admin', 'integ.sso.write');

-- ── system_admin：集成对接可写（对齐 biz_perms 中 system_admin 拿 integ.* 的口径）──
INSERT OR IGNORE INTO org_role_permission(role_code, perm_code) VALUES
  ('system_admin', 'integ.sso.write');
