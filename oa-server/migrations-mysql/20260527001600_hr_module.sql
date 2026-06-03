-- 由 sqlite2mysql.py 从 20260527001600_hr_module.sql 自动转换 ─ 上线前请人工 review
-- W8 人事协同模块 oa-hr（需求 §3.7 / 设计文档 16）。
-- MVP 范围：员工档案 CRUD/检索 + 合同管理(含到期提醒) + 培训计划 + 奖惩记录 + 统计。
-- 定位：轻量化人事，不做薪酬核算/社保;敏感字段(身份证)列表默认脱敏。
-- 后续扩展：批量导入导出、入离调转流程联动、培训报名签到考核、合同续签流程。

-- 员工档案（与 sys_user 1:1，user_id 关联）
CREATE TABLE IF NOT EXISTS hr_employee (
  id            BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  user_id       INTEGER,
  emp_no        VARCHAR(191)    NOT NULL UNIQUE,
  real_name     TEXT    NOT NULL,
  gender        INTEGER NOT NULL DEFAULT 0,     -- 0 未知 1 男 2 女
  id_card       TEXT,                            -- 身份证(列表脱敏)
  birth_date    TEXT,
  phone         TEXT,
  email         TEXT,
  education     TEXT,                            -- 学历
  school        TEXT,
  major         TEXT,
  dept_id       INTEGER,
  dept_name     TEXT,
  position      TEXT,
  hire_date     TEXT,
  regular_date  TEXT,                            -- 转正日期
  status        VARCHAR(191)    NOT NULL DEFAULT 'active', -- active 在职 / probation 试用 / left 离职
  emergency_contact TEXT,
  address       TEXT,
  ext_json      TEXT,
  remark        TEXT,
  created_at    VARCHAR(191)    NOT NULL DEFAULT (CURRENT_TIMESTAMP),
  created_by    INTEGER,
  updated_at    TEXT    NOT NULL DEFAULT (CURRENT_TIMESTAMP),
  updated_by    INTEGER,
  deleted_at    VARCHAR(191)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;
CREATE INDEX idx_hr_emp_dept   ON hr_employee(dept_id);
CREATE INDEX idx_hr_emp_status ON hr_employee(status);
CREATE INDEX idx_hr_emp_user   ON hr_employee(user_id);

-- 合同
CREATE TABLE IF NOT EXISTS hr_contract (
  id           BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  employee_id  INTEGER NOT NULL,
  emp_name     TEXT,
  contract_no  VARCHAR(191)    NOT NULL UNIQUE,
  type         VARCHAR(191)    NOT NULL DEFAULT 'labor', -- labor 劳动 / intern 实习 / partner 合作 / nda 保密
  start_date   TEXT,
  end_date     VARCHAR(191),
  status       VARCHAR(191)    NOT NULL DEFAULT 'active', -- active 生效 / expired 到期 / terminated 解除 / archived 归档
  remark       TEXT,
  created_at   VARCHAR(191)    NOT NULL DEFAULT (CURRENT_TIMESTAMP),
  created_by   INTEGER
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;
CREATE INDEX idx_hr_contract_emp ON hr_contract(employee_id);
CREATE INDEX idx_hr_contract_end ON hr_contract(end_date);

-- 培训计划
CREATE TABLE IF NOT EXISTS hr_training (
  id           BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  name         TEXT    NOT NULL,
  category     TEXT,
  train_date   TEXT,
  trainer      TEXT,
  status       VARCHAR(191)    NOT NULL DEFAULT 'planned', -- planned 计划 / ongoing 进行 / done 完成 / cancelled 取消
  remark       TEXT,
  created_at   VARCHAR(191)    NOT NULL DEFAULT (CURRENT_TIMESTAMP),
  created_by   INTEGER
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

-- 奖惩记录
CREATE TABLE IF NOT EXISTS hr_reward (
  id           BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  employee_id  INTEGER NOT NULL,
  emp_name     TEXT,
  type         VARCHAR(191)    NOT NULL DEFAULT 'reward', -- reward 奖励 / punish 惩罚
  title        TEXT    NOT NULL,
  reason       TEXT,
  amount REAL,
  reward_date  TEXT,
  remark       TEXT,
  created_at   VARCHAR(191)    NOT NULL DEFAULT (CURRENT_TIMESTAMP),
  created_by   INTEGER
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;
CREATE INDEX idx_hr_reward_emp ON hr_reward(employee_id);

-- 样例 seed（便于页面/统计/smoke）
INSERT IGNORE INTO hr_employee(id, user_id, emp_no, real_name, gender, id_card, phone, education, dept_name, position, hire_date, status, created_by, updated_by) VALUES
  (1, 2, 'EMP-0001', '张三', 1, '110101199001011234', '13911112222', '本科', '研发-后端', '高级工程师', '2022-03-01', 'active', 1, 1),
  (2, 3, 'EMP-0002', '李四', 1, '110101199203051234', '13922223333', '硕士', '销售-华南区', '区域经理', '2021-06-15', 'active', 1, 1),
  (3, 4, 'EMP-0003', '王五', 1, '110101198805121234', '13933334444', '本科', '法务部', '法务总监', '2020-09-01', 'active', 1, 1);

INSERT IGNORE INTO hr_contract(id, employee_id, emp_name, contract_no, type, start_date, end_date, status, created_by) VALUES
  (1, 1, '张三', 'HT-2022-0001', 'labor', '2022-03-01', '2025-03-01', 'active', 1),
  (2, 2, '李四', 'HT-2021-0002', 'labor', '2021-06-15', '2024-06-15', 'active', 1);

INSERT IGNORE INTO hr_training(id, name, category, train_date, trainer, status, created_by) VALUES
  (1, '新员工入职培训', '通用', '2026-06-10', 'HR 部', 'planned', 1),
  (2, '信息安全意识培训', '合规', '2026-06-20', '安全团队', 'planned', 1);


-- MySQL 表字符集统一（建表后追加）
-- 在生产 import 时，若未默认 utf8mb4，请加：
--   ALTER DATABASE oa_main CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci;
