-- 由 sqlite2mysql.py 从 20260527001300_login_log_lock.sql 自动转换 ─ 上线前请人工 review
-- W2 收尾（2.5）：登录日志 + 失败锁定。
-- 此前 auth/login 失败分支既不记录也不计数（pwd_failed_cnt 字段存在但从未递增），无任何暴力破解防护。
-- 这里补：sys_user.locked_until 锁定到期时间 + sys_log_login 登录审计表。
-- 锁定策略（见 oa-auth/service.rs）：连续失败达 5 次 → 锁定 30 分钟。

-- 锁定到期时间（NULL = 未锁定；> now 表示锁定中）。SQLite 用 CURRENT_TIMESTAMP 同格式存储，可字典序比较。
ALTER TABLE sys_user ADD COLUMN locked_until TEXT;

-- 登录审计：成功/失败均留痕，便于异地预警/暴力破解排查（IP/UA 暂留空，后续接入 ConnectInfo 再补）
CREATE TABLE IF NOT EXISTS sys_log_login (
  id          BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  user_id     INTEGER,
  username    VARCHAR(191)    NOT NULL,
  result      INTEGER NOT NULL,          -- 1 成功 / 0 失败
  fail_reason TEXT,                       -- 失败原因：bad_password / locked / disabled / not_found
  ip          TEXT,
  ua          TEXT,
  login_at    VARCHAR(191)    NOT NULL DEFAULT (CURRENT_TIMESTAMP)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;
CREATE INDEX idx_log_login_user_time ON sys_log_login(username, login_at DESC);
CREATE INDEX idx_log_login_result ON sys_log_login(result, login_at DESC);


-- MySQL 表字符集统一（建表后追加）
-- 在生产 import 时，若未默认 utf8mb4，请加：
--   ALTER DATABASE oa_main CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci;
