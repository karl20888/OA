-- 由 sqlite2mysql.py 从 20260604100000_branding_seed.sql 自动转换 ─ 上线前请人工 review
-- 基础参数配置（需求 3.1 / P1-A）：补全 品牌 / 办公 / 区域 预置参数。
-- 仅 INSERT OR IGNORE 幂等补种；已存在的 key（如 sys.app.name）不覆盖用户改过的值。
-- key 与 oa-system service.rs 的 BRAND_DEFAULTS 对齐，使 /system/configs/init-brand
-- 一键初始化（走 UPDATE）能正常命中——否则 key 不存在时 UPDATE 影响 0 行、写不进去。
INSERT IGNORE INTO sys_config (config_key, config_value, config_name, remark) VALUES
  ('sys.brand.logo',      '',                          '企业 Logo',  '留空用内置图标；可填图片 URL'),
  ('sys.brand.copyright', '© 2026 天行集团 · 云泽OA',  '版权信息',   '登录页 / 页脚展示'),
  ('sys.brand.loginBg',   '',                          '登录页背景', '留空用默认极光背景；可填图片 URL'),
  ('sys.office.time',     '09:00-18:00',               '办公时间',   '上下班时段'),
  ('sys.office.timezone', 'Asia/Shanghai',             '时区',       'IANA 时区名'),
  ('sys.i18n.locales',    'zh-CN,en',                  '语言包',     '逗号分隔的可用语言');


-- MySQL 表字符集统一（建表后追加）
-- 在生产 import 时，若未默认 utf8mb4，请加：
--   ALTER DATABASE oa_main CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci;
