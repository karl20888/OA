-- ①-6 开放 API 安全加固：verify_sign 防重放 nonce 表（设计 2026-05-31 安全加固 spec）。
-- 每次 verify_sign 请求带唯一 nonce，校验前先 INSERT，主键冲突即判定为重放并拒绝。
-- 配合请求 timestamp ±5min 新鲜度窗口，杜绝抓包重放。
CREATE TABLE IF NOT EXISTS integ_used_nonce (
  nonce    VARCHAR(191) PRIMARY KEY,            -- 客户端生成的一次性随机串
  app_key  VARCHAR(191) NOT NULL,               -- 关联的开放应用，便于审计
  used_at  TEXT NOT NULL DEFAULT (datetime('now','localtime'))
);
CREATE INDEX IF NOT EXISTS idx_integ_nonce_app ON integ_used_nonce(app_key);
