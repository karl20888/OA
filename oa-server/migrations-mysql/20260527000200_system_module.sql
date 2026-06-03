-- 由 sqlite2mysql.py 从 20260527000200_system_module.sql 自动转换 ─ 上线前请人工 review
-- 系统基础模块（W1-W2）: sys_user / sys_user_role / sys_log_op
-- 骨架阶段使用 SQLite；切 MySQL 时按 docs/设计文档/03-数据库设计.md 全量替换

CREATE TABLE IF NOT EXISTS sys_user (
  id                  BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  username            VARCHAR(191)    NOT NULL UNIQUE,
  password_hash       TEXT    NOT NULL,
  nickname            TEXT    NOT NULL,
  real_name           TEXT,
  gender              INTEGER,                 -- 0/1/2
  avatar_url          TEXT,
  mobile              VARCHAR(191),
  email               TEXT,
  emp_no              TEXT,
  company_id          INTEGER,
  dept_id             INTEGER,
  dept_name           TEXT,
  position_id         INTEGER,
  position_name       TEXT,
  status              INTEGER NOT NULL DEFAULT 1,   -- 0禁用 1启用 2离职
  is_admin            INTEGER NOT NULL DEFAULT 0,
  hire_date           TEXT,
  resign_date         TEXT,
  expire_date         TEXT,
  last_login_at       TEXT,
  last_login_ip       TEXT,
  pwd_changed_at      TEXT,
  pwd_failed_cnt      INTEGER NOT NULL DEFAULT 0,
  remark              TEXT,
  created_at          VARCHAR(191)    NOT NULL DEFAULT (CURRENT_TIMESTAMP),
  created_by          INTEGER NOT NULL DEFAULT 0,
  updated_at          TEXT    NOT NULL DEFAULT (CURRENT_TIMESTAMP),
  updated_by          INTEGER NOT NULL DEFAULT 0,
  deleted_at          VARCHAR(191)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

CREATE INDEX idx_user_dept    ON sys_user(dept_id);
CREATE INDEX idx_user_status  ON sys_user(status);
CREATE INDEX idx_user_deleted ON sys_user(deleted_at);
CREATE INDEX idx_user_mobile  ON sys_user(mobile);

CREATE TABLE IF NOT EXISTS sys_user_role (
  user_id    INTEGER NOT NULL,
  role_code  VARCHAR(191)    NOT NULL,
  created_at VARCHAR(191)    NOT NULL DEFAULT (CURRENT_TIMESTAMP),
  PRIMARY KEY (user_id, role_code)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

CREATE INDEX idx_user_role_user ON sys_user_role(user_id);
CREATE INDEX idx_user_role_code ON sys_user_role(role_code);

CREATE TABLE IF NOT EXISTS sys_log_op (
  id          BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  trace_id    TEXT,
  user_id     INTEGER,
  username    VARCHAR(191),
  module      VARCHAR(191)    NOT NULL,
  action      TEXT    NOT NULL,
  biz_type    VARCHAR(191),
  biz_id      VARCHAR(191),
  method      TEXT,
  url         TEXT,
  ip          TEXT,
  ua          TEXT,
  param       TEXT,
  result      INTEGER NOT NULL,     -- 0失败 1成功
  status_code INTEGER,
  err_msg     TEXT,
  cost_ms     INTEGER,
  op_at       VARCHAR(191)    NOT NULL DEFAULT (CURRENT_TIMESTAMP)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

CREATE INDEX idx_op_user   ON sys_log_op(user_id, op_at);
CREATE INDEX idx_op_module ON sys_log_op(module, op_at);
CREATE INDEX idx_op_biz    ON sys_log_op(biz_type, biz_id);
CREATE INDEX idx_op_at     ON sys_log_op(op_at);


-- MySQL 表字符集统一（建表后追加）
-- 在生产 import 时，若未默认 utf8mb4，请加：
--   ALTER DATABASE oa_main CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci;
