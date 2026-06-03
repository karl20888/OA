-- W10 集成对接模块 oa-integ（需求 §3.10 / 设计文档 19）。
-- MVP 范围：开放 API 应用(AppKey/Secret + 签名校验 + 调用计量) + Webhook 订阅
--           + 多通道通知(mock 发送 + 流水) + SSO 账号绑定(免登解析)。
-- 说明：真实企微/钉钉 OAuth、短信/邮件网关需外部凭证，此处通道发送为 mock 落流水；
--       签名校验为真实 sha256 计算。后续接入真实网关即替换 send/oauth 实现。

-- 开放 API 应用
CREATE TABLE IF NOT EXISTS integ_app (
  id          INTEGER PRIMARY KEY AUTOINCREMENT,
  app_key     VARCHAR(191)    NOT NULL UNIQUE,
  app_secret  TEXT    NOT NULL,
  name        TEXT    NOT NULL,
  status      VARCHAR(191)    NOT NULL DEFAULT 'enabled',  -- enabled / disabled
  call_count  INTEGER NOT NULL DEFAULT 0,          -- 调用计量
  remark      TEXT,
  created_at  TEXT    NOT NULL DEFAULT (datetime('now','localtime'))
);

-- Webhook 订阅
CREATE TABLE IF NOT EXISTS integ_webhook (
  id          INTEGER PRIMARY KEY AUTOINCREMENT,
  name        TEXT    NOT NULL,
  url         TEXT    NOT NULL,
  event       TEXT    NOT NULL,                    -- 订阅事件 如 flow.approved
  enabled     INTEGER NOT NULL DEFAULT 1,
  created_at  TEXT    NOT NULL DEFAULT (datetime('now','localtime'))
);

-- 多通道通知流水
CREATE TABLE IF NOT EXISTS integ_notify_log (
  id          INTEGER PRIMARY KEY AUTOINCREMENT,
  channel     VARCHAR(191)    NOT NULL,                    -- sms / email / wecom / dingtalk
  target      TEXT    NOT NULL,                    -- 手机/邮箱/openid
  title       TEXT,
  content     TEXT,
  status      VARCHAR(191)    NOT NULL DEFAULT 'sent',     -- sent(mock) / failed
  created_at  TEXT    NOT NULL DEFAULT (datetime('now','localtime'))
);
CREATE INDEX IF NOT EXISTS idx_integ_notify_ch ON integ_notify_log(channel);

-- SSO 账号绑定
CREATE TABLE IF NOT EXISTS integ_sso_binding (
  id           INTEGER PRIMARY KEY AUTOINCREMENT,
  provider     VARCHAR(191)    NOT NULL,                   -- dingtalk / wecom / feishu
  external_id  VARCHAR(191)    NOT NULL,                   -- 第三方平台 userid
  user_id      INTEGER NOT NULL,                   -- OA 用户
  user_name    TEXT,
  created_at   TEXT    NOT NULL DEFAULT (datetime('now','localtime'))
);
CREATE INDEX IF NOT EXISTS idx_integ_sso ON integ_sso_binding(provider, external_id);

-- 样例 seed
INSERT OR IGNORE INTO integ_app(id, app_key, app_secret, name, status, remark) VALUES
  (1, 'ak_demo_0001', 'sk_demo_secret_please_rotate', '示例对接应用', 'enabled', '演示用');

INSERT OR IGNORE INTO integ_webhook(id, name, url, event, enabled) VALUES
  (1, '流程通过通知', 'https://example.com/hook/flow', 'flow.approved', 1);

INSERT OR IGNORE INTO integ_sso_binding(id, provider, external_id, user_id, user_name) VALUES
  (1, 'dingtalk', 'dingtalk_uid_zhangsan', 2, 'zhangsan');
