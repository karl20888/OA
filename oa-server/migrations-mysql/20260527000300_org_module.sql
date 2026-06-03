-- 由 sqlite2mysql.py 从 20260527000300_org_module.sql 自动转换 ─ 上线前请人工 review
-- 组织权限模块（W3a）: org_company / org_dept / org_position / org_role
-- 与 W1-W2 的 sys_user_role 形成完整 RBAC 骨架。
-- 注：sys_user_role.role_code 与 org_role.role_code 通过 code 关联（逻辑外键）

CREATE TABLE IF NOT EXISTS org_company (
  id            BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  parent_id     INTEGER,
  comp_code     VARCHAR(191)    NOT NULL UNIQUE,
  comp_name     TEXT    NOT NULL,
  short_name    TEXT,
  comp_type     INTEGER NOT NULL DEFAULT 0,   -- 0集团 1子公司 2分公司 3研究院 4筹备
  legal_person  TEXT,
  address       TEXT,
  contact       TEXT,
  contact_tel   TEXT,
  sort_no       INTEGER NOT NULL DEFAULT 0,
  status        INTEGER NOT NULL DEFAULT 1,
  remark        TEXT,
  created_at    VARCHAR(191)    NOT NULL DEFAULT (CURRENT_TIMESTAMP),
  created_by    INTEGER NOT NULL DEFAULT 0,
  updated_at    TEXT    NOT NULL DEFAULT (CURRENT_TIMESTAMP),
  updated_by    INTEGER NOT NULL DEFAULT 0,
  deleted_at    VARCHAR(191)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;
CREATE INDEX idx_company_parent  ON org_company(parent_id);
CREATE INDEX idx_company_deleted ON org_company(deleted_at);

CREATE TABLE IF NOT EXISTS org_dept (
  id          BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  company_id  INTEGER NOT NULL,
  parent_id   INTEGER,
  dept_code   VARCHAR(191)    NOT NULL UNIQUE,
  dept_name   TEXT    NOT NULL,
  dept_level  INTEGER NOT NULL DEFAULT 1,
  leader_id   INTEGER,
  leader_name TEXT,
  path        VARCHAR(191),                              -- 物化路径 /1/3/15
  sort_no     INTEGER NOT NULL DEFAULT 0,
  status      INTEGER NOT NULL DEFAULT 1,
  remark      TEXT,
  created_at  VARCHAR(191)    NOT NULL DEFAULT (CURRENT_TIMESTAMP),
  created_by  INTEGER NOT NULL DEFAULT 0,
  updated_at  TEXT    NOT NULL DEFAULT (CURRENT_TIMESTAMP),
  updated_by  INTEGER NOT NULL DEFAULT 0,
  deleted_at  VARCHAR(191)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;
CREATE INDEX idx_dept_company ON org_dept(company_id);
CREATE INDEX idx_dept_parent  ON org_dept(parent_id);
CREATE INDEX idx_dept_path    ON org_dept(path);
CREATE INDEX idx_dept_deleted ON org_dept(deleted_at);

CREATE TABLE IF NOT EXISTS org_position (
  id          BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  pos_code    VARCHAR(191)    NOT NULL UNIQUE,
  pos_name    TEXT    NOT NULL,
  category    TEXT,
  duty        TEXT,
  level_no    INTEGER,
  sort_no     INTEGER NOT NULL DEFAULT 0,
  status      INTEGER NOT NULL DEFAULT 1,
  created_at  VARCHAR(191)    NOT NULL DEFAULT (CURRENT_TIMESTAMP),
  created_by  INTEGER NOT NULL DEFAULT 0,
  updated_at  TEXT    NOT NULL DEFAULT (CURRENT_TIMESTAMP),
  updated_by  INTEGER NOT NULL DEFAULT 0,
  deleted_at  VARCHAR(191)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;
CREATE INDEX idx_pos_deleted ON org_position(deleted_at);

CREATE TABLE IF NOT EXISTS org_role (
  id          BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  role_code   VARCHAR(191)    NOT NULL UNIQUE,
  role_name   TEXT    NOT NULL,
  data_scope  INTEGER NOT NULL DEFAULT 1,        -- 1本人 2本部门 3含下级 4本公司 5全部 9自定义
  is_builtin  INTEGER NOT NULL DEFAULT 0,
  status      INTEGER NOT NULL DEFAULT 1,
  sort_no     INTEGER NOT NULL DEFAULT 0,
  remark      TEXT,
  created_at  VARCHAR(191)    NOT NULL DEFAULT (CURRENT_TIMESTAMP),
  created_by  INTEGER NOT NULL DEFAULT 0,
  updated_at  TEXT    NOT NULL DEFAULT (CURRENT_TIMESTAMP),
  updated_by  INTEGER NOT NULL DEFAULT 0,
  deleted_at  VARCHAR(191)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;
CREATE INDEX idx_role_deleted ON org_role(deleted_at);

-- ── Seed 公司 ──
INSERT INTO org_company(id, parent_id, comp_code, comp_name, short_name, comp_type, legal_person, address, contact, contact_tel, sort_no, status) VALUES
  (1, NULL, 'TX',       '天行集团总部',     'HQ', 0, '王董事长', '北京·朝阳区国贸 CBD',    '王秘书', '010-8888-0001', 1, 1),
  (2, 1,    'TX-BJ',    '天行（北京）科技', 'BJ', 1, '张总',     '北京·海淀中关村大街',     '李助理', '010-8888-0002', 2, 1),
  (3, 1,    'TX-SH',    '天行（上海）网络', 'SH', 1, '陈总',     '上海·浦东张江',           '刘助理', '021-6666-0003', 3, 1),
  (4, 1,    'TX-SZ',    '天行（深圳）软件', 'SZ', 1, '林总',     '深圳·南山科技园',         '赵助理', '0755-6666-0004',4, 1),
  (5, 1,    'TX-CD-RD', '天行（成都）研究院','CD', 3, '周院长',   '成都·天府新区',           '吴助理', '028-6666-0005', 5, 1);

-- ── Seed 部门 ──
-- 总部
INSERT INTO org_dept(id, company_id, parent_id, dept_code, dept_name, dept_level, path, sort_no, status) VALUES
  (101, 1, NULL,  'CEO',     '总裁办',        1, '/101', 1, 1),
  (102, 1, NULL,  'HR',      '人力资源中心',  1, '/102', 2, 1),
  (103, 1, NULL,  'FIN',     '财务中心',      1, '/103', 3, 1),
  (104, 1, NULL,  'ADM',     '行政部',        1, '/104', 4, 1),
  (105, 1, NULL,  'RD',      '研发中心',      1, '/105', 5, 1),
  (1051, 1, 105,  'RD-BE',   '后端组',        2, '/105/1051', 1, 1),
  (1052, 1, 105,  'RD-FE',   '前端组',        2, '/105/1052', 2, 1),
  (1053, 1, 105,  'RD-AI',   'AI 组',         2, '/105/1053', 3, 1),
  (1054, 1, 105,  'RD-OPS',  '基础设施组',    2, '/105/1054', 4, 1),
  (106, 1, NULL,  'BIZ',     '业务部',        1, '/106', 6, 1),
  (107, 1, NULL,  'LEGAL',   '法务部',        1, '/107', 7, 1),
  (108, 1, NULL,  'AUDIT',   '审计部',        1, '/108', 8, 1);
-- 北京子公司
INSERT INTO org_dept(id, company_id, parent_id, dept_code, dept_name, dept_level, path, sort_no, status) VALUES
  (201, 2, NULL,  'BJ-BIZ',  '业务部',        1, '/201', 1, 1),
  (202, 2, NULL,  'BJ-ADM',  '行政部',        1, '/202', 2, 1);
-- 上海
INSERT INTO org_dept(id, company_id, parent_id, dept_code, dept_name, dept_level, path, sort_no, status) VALUES
  (301, 3, NULL,  'SH-BIZ',  '业务部',        1, '/301', 1, 1),
  (302, 3, NULL,  'SH-MKT',  '市场部',        1, '/302', 2, 1);

-- ── Seed 岗位 ──
INSERT INTO org_position(id, pos_code, pos_name, category, level_no, sort_no, status) VALUES
  (1, 'CEO',         '总裁',           'management',  1,  1,  1),
  (2, 'CFO',         '首席财务官',     'management',  1,  2,  1),
  (3, 'CTO',         '首席技术官',     'management',  1,  3,  1),
  (4, 'HR_HEAD',     '人力资源总监',   'hr',          2,  4,  1),
  (5, 'FIN_HEAD',    '财务总监',       'finance',     2,  5,  1),
  (6, 'ADM_HEAD',    '行政总监',       'admin',       2,  6,  1),
  (7, 'IT_HEAD',     'IT 经理',         'tech',        2,  7,  1),
  (8, 'DEPT_LEADER', '部门负责人',     'management',  2,  8,  1),
  (9, 'TEAM_LEADER', '小组负责人',     'management',  3,  9,  1),
  (10,'SENIOR_ENG',  '高级工程师',     'tech',        4,  10, 1),
  (11,'ENG',         '工程师',         'tech',        5,  11, 1),
  (12,'SALES_HEAD',  '销售总监',       'sales',       2,  12, 1),
  (13,'SALES_MGR',   '销售经理',       'sales',       3,  13, 1),
  (14,'HR_BP',       'HRBP',           'hr',          4,  14, 1),
  (15,'FIN_ACCOUNT', '会计',           'finance',     5,  15, 1),
  (16,'EMP',         '普通员工',       'general',     9,  99, 1);

-- ── Seed 角色（与 W1-W2 sys_user_role 的 role_code 完全一致）──
INSERT INTO org_role(id, role_code, role_name, data_scope, is_builtin, status, sort_no, remark) VALUES
  (1,  'super_admin',  '超级管理员',     5, 1, 1, 1,  '全权限，全数据'),
  (2,  'org_admin',    '组织管理员',     5, 1, 1, 2,  '组织、岗位、角色管理'),
  (3,  'flow_admin',   '流程管理员',     5, 1, 1, 3,  '流程定义与版本管理'),
  (4,  'system_admin', '系统管理员',     5, 1, 1, 4,  '系统参数、字典、日志'),
  (5,  'manager',      '部门负责人',     3, 1, 1, 5,  '本部门及下级数据'),
  (6,  'employee',     '普通员工',       1, 1, 1, 6,  '本人数据'),
  (7,  'hr',           '人事',           4, 1, 1, 7,  '全公司人事数据'),
  (8,  'finance',      '财务',           4, 1, 1, 8,  '全公司财务数据'),
  (9,  'admin_clerk',  '行政',           4, 1, 1, 9,  '全公司行政数据'),
  (10, 'legal',        '法务',           4, 1, 1, 10, '全公司合同 / 法律'),
  (11, 'auditor',      '审计',           5, 1, 1, 11, '全数据只读');


-- MySQL 表字符集统一（建表后追加）
-- 在生产 import 时，若未默认 utf8mb4，请加：
--   ALTER DATABASE oa_main CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci;
