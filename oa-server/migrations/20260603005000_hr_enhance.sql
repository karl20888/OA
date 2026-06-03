-- P3 人事深化（item19 合同续签 / item20 培训报名签到考核 / item21 奖惩审批归档）。
-- 合同续签链：新合同 parent_contract_id 指向原合同，原合同置 archived。
ALTER TABLE hr_contract ADD COLUMN parent_contract_id INTEGER;
ALTER TABLE hr_contract ADD COLUMN renew_count INTEGER NOT NULL DEFAULT 0;

-- 奖惩审批/软删：status pending→effective；deleted_at 软删（归档）。
ALTER TABLE hr_reward ADD COLUMN status VARCHAR(191) NOT NULL DEFAULT 'effective';
ALTER TABLE hr_reward ADD COLUMN deleted_at TEXT;

-- 培训报名（唯一约束防重复报名）
CREATE TABLE IF NOT EXISTS hr_training_enroll (
  id          INTEGER PRIMARY KEY AUTOINCREMENT,
  training_id INTEGER      NOT NULL,
  employee_id INTEGER      NOT NULL,
  emp_name    VARCHAR(191),
  status      VARCHAR(191) NOT NULL DEFAULT 'enrolled',
  enrolled_at TEXT NOT NULL DEFAULT (datetime('now','localtime')),
  UNIQUE (training_id, employee_id)
);
CREATE INDEX IF NOT EXISTS idx_tenroll ON hr_training_enroll(training_id);

-- 培训签到
CREATE TABLE IF NOT EXISTS hr_training_signin (
  id          INTEGER PRIMARY KEY AUTOINCREMENT,
  training_id INTEGER      NOT NULL,
  employee_id INTEGER      NOT NULL,
  emp_name    VARCHAR(191),
  signin_at   TEXT NOT NULL DEFAULT (datetime('now','localtime'))
);
CREATE INDEX IF NOT EXISTS idx_tsignin ON hr_training_signin(training_id);

-- 培训考核
CREATE TABLE IF NOT EXISTS hr_training_exam (
  id          INTEGER PRIMARY KEY AUTOINCREMENT,
  training_id INTEGER      NOT NULL,
  employee_id INTEGER      NOT NULL,
  emp_name    VARCHAR(191),
  score       REAL,
  pass        INTEGER      NOT NULL DEFAULT 0,
  exam_at     TEXT NOT NULL DEFAULT (datetime('now','localtime'))
);
CREATE INDEX IF NOT EXISTS idx_texam ON hr_training_exam(training_id);
