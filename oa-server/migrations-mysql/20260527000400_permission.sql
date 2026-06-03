-- 由 sqlite2mysql.py 从 20260527000400_permission.sql 自动转换 ─ 上线前请人工 review
-- 权限点（菜单 / 按钮 / 接口 / 数据 四维）+ 角色-权限映射（W3b）

CREATE TABLE IF NOT EXISTS org_permission (
  id          BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  parent_id   INTEGER,
  perm_code   VARCHAR(191)    NOT NULL UNIQUE,
  perm_name   TEXT    NOT NULL,
  perm_type   INTEGER NOT NULL,             -- 1菜单 2按钮 3接口 4数据
  path        VARCHAR(191),                          -- 菜单路由
  api         TEXT,                          -- 接口路径
  icon        TEXT,
  sort_no     INTEGER NOT NULL DEFAULT 0,
  visible     INTEGER NOT NULL DEFAULT 1,
  status      INTEGER NOT NULL DEFAULT 1,
  remark      TEXT,
  created_at  VARCHAR(191)    NOT NULL DEFAULT (CURRENT_TIMESTAMP),
  updated_at  TEXT    NOT NULL DEFAULT (CURRENT_TIMESTAMP),
  deleted_at  VARCHAR(191)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;
CREATE INDEX idx_perm_parent ON org_permission(parent_id);
CREATE INDEX idx_perm_type   ON org_permission(perm_type);

CREATE TABLE IF NOT EXISTS org_role_permission (
  role_code  VARCHAR(191) NOT NULL,
  perm_code  VARCHAR(191) NOT NULL,
  created_at VARCHAR(191) NOT NULL DEFAULT (CURRENT_TIMESTAMP),
  PRIMARY KEY (role_code, perm_code)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;
CREATE INDEX idx_rp_role ON org_role_permission(role_code);

-- ── Seed 顶层菜单 ──
INSERT INTO org_permission(id, parent_id, perm_code, perm_name, perm_type, path, icon, sort_no) VALUES
  (1,  NULL, 'portal',         '工作台',     1, '/portal',         'HomeFilled',     1),
  (2,  NULL, 'flow',            '流程审批',   1, '/flow',           'SetUp',          2),
  (3,  NULL, 'announcements',   '公告中心',   1, '/announcements',  'Bell',           3),
  (4,  NULL, 'org',             '组织管理',   1, '/org',            'OfficeBuilding', 4),
  (5,  NULL, 'system',          '系统管理',   1, '/system',         'Setting',        5);

-- ── 流程子菜单 ──
INSERT INTO org_permission(id, parent_id, perm_code, perm_name, perm_type, path, icon, sort_no) VALUES
  (21, 2, 'flow.workbench',     '我的待办',   1, '/flow/todo',        'List',         1),
  (22, 2, 'flow.started',       '我发起的',   1, '/flow/started',     'Promotion',    2),
  (23, 2, 'flow.cc',            '抄送给我',   1, '/flow/cc',          'CopyDocument', 3),
  (24, 2, 'flow.apply',         '流程目录',   1, '/flow/apply',       'Compass',      4),
  (25, 2, 'flow.definitions',   '流程定义',   1, '/flow/definitions', 'Files',        5),
  (26, 2, 'flow.health',        '流程服务',   1, '/flow/health',      'Connection',   6);

-- ── 组织子菜单 ──
INSERT INTO org_permission(id, parent_id, perm_code, perm_name, perm_type, path, icon, sort_no) VALUES
  (41, 4, 'org.companies', '公司管理', 1, '/org/companies', 'OfficeBuilding', 1),
  (42, 4, 'org.depts',     '部门管理', 1, '/org/depts',     'Share',          2),
  (43, 4, 'org.roles',     '角色管理', 1, '/org/roles',     'Avatar',         3),
  (44, 4, 'org.users',     '用户管理', 1, '/org/users',     'UserFilled',     4);

-- ── 系统子菜单 ──
INSERT INTO org_permission(id, parent_id, perm_code, perm_name, perm_type, path, icon, sort_no) VALUES
  (51, 5, 'system.dicts',    '字典管理', 1, '/system/dicts',    'Document',         1),
  (52, 5, 'system.configs',  '系统参数', 1, '/system/configs',  'Tools',            2),
  (53, 5, 'system.logs',     '日志中心', 1, '/system/logs',     'DocumentChecked',  3),
  (54, 5, 'system.perms',    '权限点',   1, '/system/perms',    'Lock',             4);

-- ── 按钮 / 接口权限点（关键写操作）──
INSERT INTO org_permission(id, parent_id, perm_code, perm_name, perm_type, api, sort_no) VALUES
  -- users
  (1001, 44, 'org.user.view',         '查看用户列表',  2, 'GET /users',                1),
  (1002, 44, 'org.user.create',       '新增用户',      2, 'POST /users',               2),
  (1003, 44, 'org.user.update',       '修改用户',      2, 'PUT /users/:id',            3),
  (1004, 44, 'org.user.delete',       '注销用户',      2, 'DELETE /users/:id',         4),
  (1005, 44, 'org.user.enable',       '启用/禁用用户', 2, 'POST /users/:id/enable',    5),
  (1006, 44, 'org.user.reset_pwd',    '重置密码',      2, 'POST /users/:id/reset-pwd', 6),
  (1007, 44, 'org.user.import',       '批量导入',      2, 'POST /users:import',        7),
  (1008, 44, 'org.user.export',       '导出',          2, 'GET /users:export',         8),
  (1009, 44, 'org.user.view_mobile',  '查看手机明文',  4, NULL,                        9),
  (1010, 44, 'org.user.view_id_card', '查看身份证明文',4, NULL,                       10),
  -- companies
  (1101, 41, 'org.company.view',   '查看公司',  2, 'GET /org/companies',         1),
  (1102, 41, 'org.company.create', '新增公司',  2, 'POST /org/companies',        2),
  (1103, 41, 'org.company.update', '修改公司',  2, 'PUT /org/companies/:id',     3),
  (1104, 41, 'org.company.delete', '删除公司',  2, 'DELETE /org/companies/:id',  4),
  -- depts
  (1201, 42, 'org.dept.view',   '查看部门',  2, 'GET /org/depts',         1),
  (1202, 42, 'org.dept.create', '新增部门',  2, 'POST /org/depts',        2),
  (1203, 42, 'org.dept.update', '修改部门',  2, 'PUT /org/depts/:id',     3),
  (1204, 42, 'org.dept.move',   '移动部门',  2, 'PUT /org/depts/:id/move',4),
  (1205, 42, 'org.dept.delete', '删除部门',  2, 'DELETE /org/depts/:id',  5),
  -- roles
  (1301, 43, 'org.role.view',   '查看角色',  2, 'GET /org/roles',         1),
  (1302, 43, 'org.role.create', '新增角色',  2, 'POST /org/roles',        2),
  (1303, 43, 'org.role.update', '修改角色',  2, 'PUT /org/roles/:id',     3),
  (1304, 43, 'org.role.delete', '删除角色',  2, 'DELETE /org/roles/:id',  4),
  (1305, 43, 'org.role.grant',  '分配权限',  2, 'PUT /org/roles/:id/perms', 5),
  -- flow
  (2001, 21, 'flow.task.view',      '查看待办',  2, 'GET /flow/tasks',         1),
  (2002, 21, 'flow.task.approve',   '审批通过',  2, 'POST /flow/tasks/:id:approve', 2),
  (2003, 21, 'flow.task.reject',    '审批拒绝',  2, 'POST /flow/tasks/:id:reject',  3),
  (2004, 21, 'flow.task.transfer',  '转办',      2, 'POST /flow/tasks/:id:transfer',4),
  (2005, 24, 'flow.instance.start', '发起流程',  2, 'POST /flow/instances',         5),
  (2006, 22, 'flow.instance.withdraw','撤回',    2, 'POST /flow/instances/:id:withdraw', 6),
  (2007, 25, 'flow.definition.deploy','部署定义',2, 'POST /flow/definitions:deploy',     7),
  -- system
  (3001, 53, 'system.log.view', '查看操作日志', 2, 'POST /logs/op:search', 1),
  (3002, 53, 'system.log.export','导出日志',    2, 'GET /logs:export',      2),
  (3003, 52, 'system.config.view','查看参数',   2, 'GET /configs',          1),
  (3004, 52, 'system.config.edit','修改参数',   2, 'PUT /configs/:key',     2),
  (3005, 51, 'system.dict.view', '查看字典',    2, 'GET /dicts',            1),
  (3006, 51, 'system.dict.edit', '修改字典',    2, 'PUT /dicts/:id',        2);

-- ── 角色-权限：super_admin 拿全部 ──
INSERT INTO org_role_permission(role_code, perm_code)
SELECT 'super_admin', perm_code FROM org_permission;

-- employee 仅工作台 + 我的发起 + 流程目录
INSERT INTO org_role_permission(role_code, perm_code) VALUES
  ('employee', 'portal'),
  ('employee', 'flow'),
  ('employee', 'flow.workbench'),
  ('employee', 'flow.started'),
  ('employee', 'flow.cc'),
  ('employee', 'flow.apply'),
  ('employee', 'announcements'),
  ('employee', 'flow.task.view'),
  ('employee', 'flow.instance.start'),
  ('employee', 'flow.instance.withdraw');

-- manager 在 employee 基础上 + 审批权限 + 部门查看
INSERT INTO org_role_permission(role_code, perm_code) VALUES
  ('manager', 'portal'),
  ('manager', 'flow'),
  ('manager', 'flow.workbench'),
  ('manager', 'flow.started'),
  ('manager', 'flow.cc'),
  ('manager', 'flow.apply'),
  ('manager', 'announcements'),
  ('manager', 'org'),
  ('manager', 'org.depts'),
  ('manager', 'org.users'),
  ('manager', 'org.dept.view'),
  ('manager', 'org.user.view'),
  ('manager', 'flow.task.view'),
  ('manager', 'flow.task.approve'),
  ('manager', 'flow.task.reject'),
  ('manager', 'flow.task.transfer'),
  ('manager', 'flow.instance.start'),
  ('manager', 'flow.instance.withdraw');

-- hr 角色 4：人事数据全公司可见
INSERT INTO org_role_permission(role_code, perm_code) VALUES
  ('hr', 'portal'),
  ('hr', 'org'),
  ('hr', 'org.users'),
  ('hr', 'org.user.view'),
  ('hr', 'org.user.create'),
  ('hr', 'org.user.update'),
  ('hr', 'org.user.delete'),
  ('hr', 'org.user.import'),
  ('hr', 'org.user.export'),
  ('hr', 'org.user.view_mobile'),
  ('hr', 'flow'),
  ('hr', 'flow.workbench'),
  ('hr', 'flow.task.view'),
  ('hr', 'flow.task.approve'),
  ('hr', 'announcements');

-- system_admin
INSERT INTO org_role_permission(role_code, perm_code) VALUES
  ('system_admin', 'portal'),
  ('system_admin', 'system'),
  ('system_admin', 'system.dicts'),
  ('system_admin', 'system.configs'),
  ('system_admin', 'system.logs'),
  ('system_admin', 'system.perms'),
  ('system_admin', 'system.log.view'),
  ('system_admin', 'system.log.export'),
  ('system_admin', 'system.config.view'),
  ('system_admin', 'system.config.edit'),
  ('system_admin', 'system.dict.view'),
  ('system_admin', 'system.dict.edit'),
  ('system_admin', 'announcements');

-- org_admin
INSERT INTO org_role_permission(role_code, perm_code) VALUES
  ('org_admin', 'portal'),
  ('org_admin', 'org'),
  ('org_admin', 'org.companies'),
  ('org_admin', 'org.depts'),
  ('org_admin', 'org.roles'),
  ('org_admin', 'org.users'),
  ('org_admin', 'org.company.view'),
  ('org_admin', 'org.company.create'),
  ('org_admin', 'org.company.update'),
  ('org_admin', 'org.company.delete'),
  ('org_admin', 'org.dept.view'),
  ('org_admin', 'org.dept.create'),
  ('org_admin', 'org.dept.update'),
  ('org_admin', 'org.dept.move'),
  ('org_admin', 'org.dept.delete'),
  ('org_admin', 'org.role.view'),
  ('org_admin', 'org.role.create'),
  ('org_admin', 'org.role.update'),
  ('org_admin', 'org.role.delete'),
  ('org_admin', 'org.role.grant'),
  ('org_admin', 'org.user.view'),
  ('org_admin', 'org.user.create'),
  ('org_admin', 'org.user.update'),
  ('org_admin', 'org.user.delete'),
  ('org_admin', 'org.user.reset_pwd'),
  ('org_admin', 'org.user.enable');

-- auditor 全部只读
INSERT INTO org_role_permission(role_code, perm_code)
SELECT 'auditor', perm_code FROM org_permission
  WHERE perm_code LIKE '%.view' OR perm_type = 1;


-- MySQL 表字符集统一（建表后追加）
-- 在生产 import 时，若未默认 utf8mb4，请加：
--   ALTER DATABASE oa_main CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci;
