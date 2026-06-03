-- 由 sqlite2mysql.py 从 20260531120000_biz_perms.sql 自动转换 ─ 上线前请人工 review
-- ① 安全加固 ①-1：五业务模块（asset/hr/doc/office/integ）写操作 perm 码 + 角色授权
-- 说明：org/system 的写权限码已在 20260527000400_permission.sql 定义，本迁移仅补业务模块。
-- ensure_perm 对 super_admin 角色直接放行；此处仍显式授予 super_admin，作 seed 兜底。

-- ── 业务模块接口权限点（perm_type=3 接口）──
INSERT IGNORE INTO org_permission(id, parent_id, perm_code, perm_name, perm_type, sort_no) VALUES
  -- asset 资产
  (4001, NULL, 'asset.category.write', '资产分类增改', 3, 1),
  (4002, NULL, 'asset.create',         '新增资产',     3, 2),
  (4003, NULL, 'asset.update',         '修改资产',     3, 3),
  (4004, NULL, 'asset.delete',         '删除资产',     3, 4),
  (4005, NULL, 'asset.transfer',       '资产流转',     3, 5),
  -- hr 人事
  (4011, NULL, 'hr.employee.create',   '新增员工',     3, 11),
  (4012, NULL, 'hr.employee.update',   '修改员工',     3, 12),
  (4013, NULL, 'hr.employee.delete',   '删除员工',     3, 13),
  (4014, NULL, 'hr.contract.write',    '合同增改删',   3, 14),
  (4015, NULL, 'hr.training.write',    '培训增改删',   3, 15),
  (4016, NULL, 'hr.reward.write',      '奖惩增改删',   3, 16),
  -- doc 公文
  (4021, NULL, 'doc.outgoing.write',   '发文增改删',   3, 21),
  (4022, NULL, 'doc.outgoing.issue',   '发文签发',     3, 22),
  (4023, NULL, 'doc.incoming.write',   '收文增改删',   3, 23),
  (4024, NULL, 'doc.incoming.complete','收文办结',     3, 24),
  -- office 行政
  (4031, NULL, 'office.room.write',    '会议室增改删', 3, 31),
  (4032, NULL, 'office.meeting.write', '会议预约增改删',3, 32),
  (4033, NULL, 'office.supply.write',  '用品增改删/申领',3, 33),
  -- integ 集成
  (4041, NULL, 'integ.app.write',      '开放应用增改删',3, 41),
  (4042, NULL, 'integ.notify.send',    '发送通知',     3, 42),
  (4043, NULL, 'integ.webhook.write',  'Webhook 订阅增改删', 3, 43);

-- ── super_admin 兜底：全量业务写权限 ──
INSERT IGNORE INTO org_role_permission(role_code, perm_code)
SELECT 'super_admin', perm_code FROM org_permission
  WHERE perm_code LIKE 'asset.%' OR perm_code LIKE 'hr.%'
     OR perm_code LIKE 'doc.%'   OR perm_code LIKE 'office.%'
     OR perm_code LIKE 'integ.%';

-- ── org_admin：业务模块整体可写（组织/行政管理员）──
INSERT IGNORE INTO org_role_permission(role_code, perm_code)
SELECT 'org_admin', perm_code FROM org_permission
  WHERE perm_code LIKE 'asset.%' OR perm_code LIKE 'hr.%'
     OR perm_code LIKE 'doc.%'   OR perm_code LIKE 'office.%'
     OR perm_code LIKE 'integ.%';

-- ── hr 角色：人事模块可写 ──
INSERT IGNORE INTO org_role_permission(role_code, perm_code)
SELECT 'hr', perm_code FROM org_permission WHERE perm_code LIKE 'hr.%';

-- ── admin_clerk 行政文员：资产 + 行政 + 公文可写 ──
INSERT IGNORE INTO org_role_permission(role_code, perm_code)
SELECT 'admin_clerk', perm_code FROM org_permission
  WHERE perm_code LIKE 'asset.%' OR perm_code LIKE 'office.%' OR perm_code LIKE 'doc.%';

-- ── system_admin：集成对接可写 ──
INSERT IGNORE INTO org_role_permission(role_code, perm_code)
SELECT 'system_admin', perm_code FROM org_permission WHERE perm_code LIKE 'integ.%';


-- MySQL 表字符集统一（建表后追加）
-- 在生产 import 时，若未默认 utf8mb4，请加：
--   ALTER DATABASE oa_main CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci;
