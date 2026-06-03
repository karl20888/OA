-- 由 sqlite2mysql.py 从 20260602100000_sys_notification.sql 自动转换 ─ 上线前请人工 review
-- 用户通知中心：sys_notification（站内信 / 系统通知）
-- SQLite 真源（手写）；MySQL 版由 scripts/sqlite2mysql.py 正则转换生成。
-- 接收人维度的个人通知，与 integ_notify_log（多通道发送日志）无关。

CREATE TABLE IF NOT EXISTS sys_notification (
  id          BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  user_id     INTEGER NOT NULL,                          -- 接收人 sys_user.id
  type        VARCHAR(191) NOT NULL DEFAULT 'system',    -- system / flow / announce / todo
  title       VARCHAR(191) NOT NULL,
  content     TEXT,                                      -- 正文，可空
  link        TEXT,                                      -- 关联前端路由（点击跳转），可空
  is_read     INTEGER NOT NULL DEFAULT 0,                -- 0未读 1已读
  read_at     VARCHAR(191),                                      -- 已读时间，可空
  created_at  VARCHAR(191) NOT NULL DEFAULT (CURRENT_TIMESTAMP)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

-- 列表主查询：按接收人 + 未读优先 + 时间倒序
CREATE INDEX idx_notif_user_read ON sys_notification(user_id, is_read, id);
CREATE INDEX idx_notif_user_time ON sys_notification(user_id, created_at);

-- ───────────────────────── seed：给 admin(id=1) 几条通知 ─────────────────────────
-- 不写显式 id（无外键引用，让 AUTOINCREMENT 接管），规避「显式 id + 重复执行主键冲突」。
-- 迁移只跑一次；INSERT OR IGNORE 仅作「同 SQL 再跑不报错」的语法兜底。
INSERT IGNORE INTO sys_notification (user_id, type, title, content, link, is_read) VALUES
  (1, 'system',   '欢迎使用天行 OA', '这是您的通知中心。流程审批、待办提醒与系统公告都会汇聚到这里。', '/portal', 0),
  (1, 'announce', '系统上线公告',     'v0.5 已上线：组织 / RBAC / 流程审批 / 五大业务模块全部可用。', '/announcements', 0),
  (1, 'flow',     '示例：请假已通过', '您发起的「请假 3 天」流程已审批通过。', '/flow/my-records', 1);


-- MySQL 表字符集统一（建表后追加）
-- 在生产 import 时，若未默认 utf8mb4，请加：
--   ALTER DATABASE oa_main CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci;
