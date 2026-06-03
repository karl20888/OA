-- 由 sqlite2mysql.py 从 20260531130000_token_version.sql 自动转换 ─ 上线前请人工 review
-- ① 安全加固 ①-2：token 吊销（token_version 方案）
-- sys_user 增加 token_version 列：登出 / 改密 / 禁用 / 离职时 +1，
-- 旧 JWT 内嵌的 tv 与库内 token_version 不一致即失效（AuthUser extractor 校验）。
-- MySQL 同样支持该 ALTER（INTEGER → MySQL 合法整型，无索引/无 AUTOINCREMENT，转换脚本不改动它）。
ALTER TABLE sys_user ADD COLUMN token_version INTEGER NOT NULL DEFAULT 0;


-- MySQL 表字符集统一（建表后追加）
-- 在生产 import 时，若未默认 utf8mb4，请加：
--   ALTER DATABASE oa_main CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci;
