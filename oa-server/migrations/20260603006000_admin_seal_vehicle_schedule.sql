-- P3 行政深化：印章台账(item15) + 车辆管理(item16) + 日程任务(item18)。

-- ───── 印章台账 ─────
CREATE TABLE IF NOT EXISTS admin_seal (
  id          INTEGER PRIMARY KEY AUTOINCREMENT,
  name        VARCHAR(191) NOT NULL,
  seal_type   VARCHAR(191),                          -- 公章/合同章/财务章/法人章
  keeper_name VARCHAR(191),                          -- 保管人
  status      VARCHAR(191) NOT NULL DEFAULT 'normal',-- normal/borrowed
  location    VARCHAR(191),
  remark      TEXT,
  created_at  TEXT NOT NULL DEFAULT (datetime('now','localtime'))
);
CREATE TABLE IF NOT EXISTS admin_seal_borrow (
  id               INTEGER PRIMARY KEY AUTOINCREMENT,
  seal_id          INTEGER NOT NULL,
  borrower_name    VARCHAR(191),
  purpose          TEXT,
  borrow_at        TEXT NOT NULL DEFAULT (datetime('now','localtime')),
  expect_return_at TEXT,
  returned_at      TEXT,
  status           VARCHAR(191) NOT NULL DEFAULT 'borrowing', -- borrowing/returned
  instance_id      VARCHAR(191),                              -- 关联 seal-apply 流程
  file_attachment_id INTEGER,                                 -- 用印文件(sys_attachment)
  created_at       TEXT NOT NULL DEFAULT (datetime('now','localtime'))
);
CREATE INDEX IF NOT EXISTS idx_seal_borrow ON admin_seal_borrow(seal_id);

-- ───── 车辆管理 ─────
CREATE TABLE IF NOT EXISTS admin_vehicle (
  id              INTEGER PRIMARY KEY AUTOINCREMENT,
  plate_no        VARCHAR(191) NOT NULL UNIQUE,
  brand           VARCHAR(191),
  model           VARCHAR(191),
  vehicle_type    VARCHAR(191),
  status          VARCHAR(191) NOT NULL DEFAULT 'idle',  -- idle/in_use/repair/scrapped
  driver_name     VARCHAR(191),
  next_maintain_at TEXT,                                  -- 下次保养
  next_inspect_at  TEXT,                                  -- 下次年检
  remark          TEXT,
  created_at      TEXT NOT NULL DEFAULT (datetime('now','localtime'))
);
CREATE TABLE IF NOT EXISTS admin_vehicle_trip (
  id             INTEGER PRIMARY KEY AUTOINCREMENT,
  vehicle_id     INTEGER NOT NULL,
  applicant_name VARCHAR(191),
  use_date       VARCHAR(191),
  destination    VARCHAR(191),
  start_mileage  INTEGER,
  end_mileage    INTEGER,
  fuel_liters    REAL,                                    -- 油耗（行车记录附带）
  instance_id    VARCHAR(191),                            -- 关联 vehicle-apply 流程
  created_at     TEXT NOT NULL DEFAULT (datetime('now','localtime'))
);
CREATE INDEX IF NOT EXISTS idx_vtrip ON admin_vehicle_trip(vehicle_id);

-- ───── 日程任务 ─────
CREATE TABLE IF NOT EXISTS admin_schedule (
  id         INTEGER PRIMARY KEY AUTOINCREMENT,
  owner_id   INTEGER,
  owner_name VARCHAR(191),
  title      VARCHAR(191) NOT NULL,
  start_time VARCHAR(191),
  end_time   VARCHAR(191),
  location   VARCHAR(191),
  content    TEXT,
  status     VARCHAR(191) NOT NULL DEFAULT 'planned',
  created_at TEXT NOT NULL DEFAULT (datetime('now','localtime'))
);
CREATE INDEX IF NOT EXISTS idx_schedule_owner ON admin_schedule(owner_id);
CREATE TABLE IF NOT EXISTS admin_task (
  id            INTEGER PRIMARY KEY AUTOINCREMENT,
  title         VARCHAR(191) NOT NULL,
  assigner_name VARCHAR(191),
  assignee_id   INTEGER,
  assignee_name VARCHAR(191),
  dept_id       INTEGER,
  priority      VARCHAR(191) NOT NULL DEFAULT 'normal',
  progress      INTEGER NOT NULL DEFAULT 0,             -- 0-100
  status        VARCHAR(191) NOT NULL DEFAULT 'todo',   -- todo/doing/review/done
  due_date      VARCHAR(191),
  instance_id   VARCHAR(191),                            -- 关联审批单
  attachment_id INTEGER,                                 -- 关联文档
  accept_remark TEXT,
  created_at    TEXT NOT NULL DEFAULT (datetime('now','localtime')),
  updated_at    TEXT NOT NULL DEFAULT (datetime('now','localtime'))
);
CREATE INDEX IF NOT EXISTS idx_task_assignee ON admin_task(assignee_id, status);

INSERT OR IGNORE INTO org_permission(id, parent_id, perm_code, perm_name, perm_type, sort_no) VALUES
  (4034, NULL, 'office.seal.write',    '印章台账增改/借还', 3, 34),
  (4035, NULL, 'office.vehicle.write', '车辆档案/行车记录', 3, 35),
  (4036, NULL, 'office.task.write',    '日程/任务增改',     3, 36);
INSERT OR IGNORE INTO org_role_permission(role_code, perm_code)
SELECT r.role_code, p.perm_code FROM org_role r, org_permission p
  WHERE p.perm_code IN ('office.seal.write', 'office.vehicle.write', 'office.task.write')
    AND r.role_code IN ('super_admin', 'org_admin', 'admin_clerk');
