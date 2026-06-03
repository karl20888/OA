-- 由 sqlite2mysql.py 从 20260527000500_flow_module.sql 自动转换 ─ 上线前请人工 review
-- W4 后段 / W5 前置：流程相关补充表
-- 注：流程主体数据（实例 / 任务 / 历史）归 Java Flowable 的 ACT_* schema 管，这里只放 Rust 侧业务补充

-- ── 1. 表单 Schema ──（W5 表单设计器落地后写入）
CREATE TABLE IF NOT EXISTS flow_form_schema (
  id          BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  form_key    VARCHAR(191)    NOT NULL,
  ver_no      INTEGER NOT NULL DEFAULT 1,
  schema_json TEXT    NOT NULL,        -- FormCreate JSON schema
  is_active   INTEGER NOT NULL DEFAULT 1,
  remark      TEXT,
  created_at  VARCHAR(191)    NOT NULL DEFAULT (CURRENT_TIMESTAMP),
  updated_at  TEXT    NOT NULL DEFAULT (CURRENT_TIMESTAMP),
  deleted_at  VARCHAR(191)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;
CREATE UNIQUE INDEX uk_ffs_key_ver ON flow_form_schema(form_key, ver_no);
CREATE INDEX idx_ffs_active ON flow_form_schema(form_key, is_active);

-- ── 2. 流程定义草稿 ──（设计器先存草稿，发布时调 Java /deployments）
CREATE TABLE IF NOT EXISTS flow_definition_draft (
  id              BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  process_key     VARCHAR(191)    NOT NULL,
  name            TEXT    NOT NULL,
  category        VARCHAR(191)    NOT NULL DEFAULT 'biz',
  bpmn_xml        TEXT    NOT NULL,
  form_schema_json TEXT,                            -- 草稿期同步存表单 schema
  status          INTEGER NOT NULL DEFAULT 0,       -- 0草稿 1已发布
  version_hint    INTEGER NOT NULL DEFAULT 0,       -- 发布成功后回填 Flowable 版本号
  remark          TEXT,
  created_by      INTEGER,
  created_at      VARCHAR(191)    NOT NULL DEFAULT (CURRENT_TIMESTAMP),
  updated_at      TEXT    NOT NULL DEFAULT (CURRENT_TIMESTAMP),
  deleted_at      VARCHAR(191)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;
CREATE INDEX idx_fdd_key ON flow_definition_draft(process_key, status);

-- ── 3. 委托规则 ──（A 委托给 B；按 process_key + 时间段）
CREATE TABLE IF NOT EXISTS flow_delegate (
  id            BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  from_user_id  INTEGER NOT NULL,
  to_user_id    INTEGER NOT NULL,
  process_key   VARCHAR(191),                                 -- NULL = 所有流程
  start_at      VARCHAR(191)    NOT NULL,                     -- ISO8601
  end_at        VARCHAR(191)    NOT NULL,
  reason        TEXT,
  status        INTEGER NOT NULL DEFAULT 1,           -- 0禁用 1启用
  created_at    VARCHAR(191)    NOT NULL DEFAULT (CURRENT_TIMESTAMP),
  updated_at    TEXT    NOT NULL DEFAULT (CURRENT_TIMESTAMP),
  deleted_at    VARCHAR(191)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;
CREATE INDEX idx_fd_from   ON flow_delegate(from_user_id, status);
CREATE INDEX idx_fd_window ON flow_delegate(start_at, end_at);

-- ── 4. Outbox（Java 端事件落 Rust 主库，方便业务模块订阅 / 重试）──
-- Java 端 FlowEventPublisher 通过 POST /api/v1/internal/flow-events 推到 Rust，Rust 写本表
CREATE TABLE IF NOT EXISTS flow_outbox (
  id          BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  routing_key VARCHAR(191)    NOT NULL,                        -- flow.started / flow.task.completed / ...
  payload     TEXT    NOT NULL,                        -- JSON
  status      INTEGER NOT NULL DEFAULT 0,              -- 0待消费 1已消费 2失败
  retries     INTEGER NOT NULL DEFAULT 0,
  last_error  TEXT,
  created_at  VARCHAR(191)    NOT NULL DEFAULT (CURRENT_TIMESTAMP),
  consumed_at VARCHAR(191)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;
CREATE INDEX idx_outbox_status ON flow_outbox(status, created_at);
CREATE INDEX idx_outbox_route  ON flow_outbox(routing_key);

-- ── 5. 委托管理菜单权限点 ──
INSERT IGNORE INTO org_permission(parent_id, perm_code, perm_name, perm_type, path, icon, sort_no) VALUES
  (2, 'flow.delegates', '委托管理', 1, '/flow/delegates', 'Connection', 7);

INSERT IGNORE INTO org_role_permission(role_code, perm_code) VALUES
  ('super_admin', 'flow.delegates'),
  ('hr',          'flow.delegates'),
  ('employee',    'flow.delegates'),
  ('manager',     'flow.delegates');


-- MySQL 表字符集统一（建表后追加）
-- 在生产 import 时，若未默认 utf8mb4，请加：
--   ALTER DATABASE oa_main CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci;
