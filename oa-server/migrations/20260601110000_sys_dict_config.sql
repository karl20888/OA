-- 系统模块：数据字典 sys_dict / sys_dict_item + 系统参数 sys_config
-- SQLite 真源（手写）；MySQL 版由 scripts/sqlite2mysql.py 正则转换生成。
-- 操作日志 sys_log_op 已在 20260527000200_system_module.sql 建好，审计中间件持续写入。

-- ───────────────────────── 数据字典：类型 ─────────────────────────
CREATE TABLE IF NOT EXISTS sys_dict (
  id          INTEGER PRIMARY KEY AUTOINCREMENT,
  dict_code   VARCHAR(191) NOT NULL UNIQUE,    -- 字典编码（程序引用，如 sys_user_sex）
  dict_name   VARCHAR(191) NOT NULL,           -- 字典名称（展示，如 用户性别）
  status      INTEGER NOT NULL DEFAULT 1,      -- 0停用 1启用
  remark      TEXT,
  created_at  TEXT NOT NULL DEFAULT (datetime('now', 'localtime')),
  updated_at  TEXT NOT NULL DEFAULT (datetime('now', 'localtime')),
  deleted_at  VARCHAR(191)
);

CREATE INDEX IF NOT EXISTS idx_dict_status  ON sys_dict(status);
CREATE INDEX IF NOT EXISTS idx_dict_deleted ON sys_dict(deleted_at);

-- ───────────────────────── 数据字典：明细项 ─────────────────────────
CREATE TABLE IF NOT EXISTS sys_dict_item (
  id          INTEGER PRIMARY KEY AUTOINCREMENT,
  dict_code   VARCHAR(191) NOT NULL,           -- 关联 sys_dict.dict_code
  item_label  VARCHAR(191) NOT NULL,           -- 展示标签（如 男）
  item_value  VARCHAR(191) NOT NULL,           -- 实际值（如 1）
  sort_no     INTEGER NOT NULL DEFAULT 0,      -- 排序号（升序）
  status      INTEGER NOT NULL DEFAULT 1,      -- 0停用 1启用
  remark      TEXT,
  created_at  TEXT NOT NULL DEFAULT (datetime('now', 'localtime')),
  updated_at  TEXT NOT NULL DEFAULT (datetime('now', 'localtime'))
);

CREATE INDEX IF NOT EXISTS idx_dict_item_code ON sys_dict_item(dict_code, sort_no);

-- ───────────────────────── 系统参数 ─────────────────────────
CREATE TABLE IF NOT EXISTS sys_config (
  id           INTEGER PRIMARY KEY AUTOINCREMENT,
  config_key   VARCHAR(191) NOT NULL UNIQUE,   -- 参数键（如 sys.app.name）
  config_value TEXT,                           -- 参数值
  config_name  VARCHAR(191) NOT NULL,          -- 参数名称（展示）
  remark       TEXT,
  created_at   TEXT NOT NULL DEFAULT (datetime('now', 'localtime')),
  updated_at   TEXT NOT NULL DEFAULT (datetime('now', 'localtime')),
  deleted_at   VARCHAR(191)
);

CREATE INDEX IF NOT EXISTS idx_config_deleted ON sys_config(deleted_at);

-- ───────────────────────── 内置字典 seed ─────────────────────────
-- 仅首跑生效（迁移只执行一次）；用 INSERT OR IGNORE 兜底幂等。
INSERT OR IGNORE INTO sys_dict (id, dict_code, dict_name, status, remark) VALUES
  (1, 'sys_user_sex', '用户性别', 1, '系统内置'),
  (2, 'leave_type',   '请假类型', 1, '系统内置'),
  (3, 'seal_type',    '印章类型', 1, '系统内置'),
  (4, 'yes_no',       '是否标识', 1, '系统内置');

INSERT OR IGNORE INTO sys_dict_item (dict_code, item_label, item_value, sort_no, status, remark) VALUES
  ('sys_user_sex', '未知', '0', 0, 1, NULL),
  ('sys_user_sex', '男',   '1', 1, 1, NULL),
  ('sys_user_sex', '女',   '2', 2, 1, NULL),
  ('leave_type',   '事假', 'personal', 1, 1, NULL),
  ('leave_type',   '病假', 'sick',     2, 1, NULL),
  ('leave_type',   '年假', 'annual',   3, 1, NULL),
  ('leave_type',   '调休', 'comp_off', 4, 1, NULL),
  ('seal_type',    '公章',   'official', 1, 1, NULL),
  ('seal_type',    '合同章', 'contract', 2, 1, NULL),
  ('seal_type',    '财务章', 'finance',  3, 1, NULL),
  ('yes_no',       '是', '1', 1, 1, NULL),
  ('yes_no',       '否', '0', 2, 1, NULL);

-- ───────────────────────── 系统参数 seed ─────────────────────────
INSERT OR IGNORE INTO sys_config (id, config_key, config_value, config_name, remark) VALUES
  (1, 'sys.app.name',       '天行 OA', '系统名称',     '门户/登录页标题'),
  (2, 'sys.login.captcha',  '0',       '登录验证码开关', '0关闭 1开启'),
  (3, 'sys.password.minLen','8',       '密码最小长度',   '新建/改密校验');
