-- 由 sqlite2mysql.py 从 20260531140000_integ_nonce.sql 自动转换 ─ 上线前请人工 review
-- ①-6 开放 API 安全加固：verify_sign 防重放 nonce 表（设计 2026-05-31 安全加固 spec）。
-- 每次 verify_sign 请求带唯一 nonce，校验前先 INSERT，主键冲突即判定为重放并拒绝。
-- 配合请求 timestamp ±5min 新鲜度窗口，杜绝抓包重放。
CREATE TABLE IF NOT EXISTS integ_used_nonce (
  nonce    VARCHAR(191) PRIMARY KEY,            -- 客户端生成的一次性随机串
  app_key  VARCHAR(191) NOT NULL,               -- 关联的开放应用，便于审计
  used_at  TEXT NOT NULL DEFAULT (CURRENT_TIMESTAMP)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;
CREATE INDEX idx_integ_nonce_app ON integ_used_nonce(app_key);


-- MySQL 表字符集统一（建表后追加）
-- 在生产 import 时，若未默认 utf8mb4，请加：
--   ALTER DATABASE oa_main CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci;
