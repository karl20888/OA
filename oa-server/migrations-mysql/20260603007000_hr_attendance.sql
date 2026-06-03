-- 由 sqlite2mysql.py 从 20260603007000_hr_attendance.sql 自动转换 ─ 上线前请人工 review
-- P3.4 考勤管理（item17）：打卡 + 异常申诉。
CREATE TABLE IF NOT EXISTS hr_attendance (
  id               BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  employee_id      INTEGER      NOT NULL,
  emp_name         VARCHAR(191),
  work_date        VARCHAR(191) NOT NULL,
  clock_in         VARCHAR(191),
  clock_out        VARCHAR(191),
  source           VARCHAR(191) NOT NULL DEFAULT 'web',   -- web/mobile
  status           VARCHAR(191) NOT NULL DEFAULT 'normal',-- normal/late/early/absent/leave/overtime
  exception_remark TEXT,
  created_at       VARCHAR(191) NOT NULL DEFAULT (CURRENT_TIMESTAMP),
  UNIQUE (employee_id, work_date)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;
CREATE INDEX idx_att_emp ON hr_attendance(employee_id, work_date);

CREATE TABLE IF NOT EXISTS hr_attendance_appeal (
  id            BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  attendance_id INTEGER,
  employee_id   INTEGER      NOT NULL,
  emp_name      VARCHAR(191),
  appeal_date   VARCHAR(191),
  reason        TEXT,
  status        VARCHAR(191) NOT NULL DEFAULT 'pending',  -- pending/approved/rejected
  instance_id   VARCHAR(191),                              -- 关联 attendance-appeal 流程
  created_at    VARCHAR(191) NOT NULL DEFAULT (CURRENT_TIMESTAMP)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;
CREATE INDEX idx_att_appeal ON hr_attendance_appeal(employee_id);

INSERT IGNORE INTO org_permission(id, parent_id, perm_code, perm_name, perm_type, sort_no) VALUES
  (4017, NULL, 'hr.attendance.write', '考勤管理(报表/申诉审批)', 3, 17);
INSERT IGNORE INTO org_role_permission(role_code, perm_code)
SELECT r.role_code, 'hr.attendance.write' FROM org_role r
  WHERE r.role_code IN ('super_admin', 'org_admin', 'hr');


-- MySQL 表字符集统一（建表后追加）
-- 在生产 import 时，若未默认 utf8mb4，请加：
--   ALTER DATABASE oa_main CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci;
