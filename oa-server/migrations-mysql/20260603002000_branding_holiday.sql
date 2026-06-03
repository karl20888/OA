-- 由 sqlite2mysql.py 从 20260603002000_branding_holiday.sql 自动转换 ─ 上线前请人工 review
-- P1.4 基础参数配置（item1）：品牌/办公参数默认值 + 节假日表。
-- 品牌项以 sys_config 键值承载（沿用现有参数 CRUD），新增专项默认键 + 公开 branding 读取端点。
INSERT IGNORE INTO sys_config(config_key, config_value, config_name, remark) VALUES
  ('sys.brand.logo',      '',                          '企业Logo',   '顶栏/登录页 logo（图片URL或附件id）'),
  ('sys.brand.loginBg',   '',                          '登录页背景', '登录页背景图（URL或附件id）'),
  ('sys.brand.copyright', '© 2026 天行集团 · 云泽OA',  '版权信息',   '页脚版权'),
  ('sys.office.time',     '09:00-18:00',               '办公时间',   '标准上下班时间'),
  ('sys.office.timezone', 'Asia/Shanghai',             '时区',       'IANA 时区'),
  ('sys.i18n.locales',    'zh-CN,en',                  '可用语言包', '逗号分隔的语言代码');

-- 节假日表（办公日历）：holiday 放假 / workday 调休上班。
CREATE TABLE IF NOT EXISTS sys_holiday (
  id           BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  holiday_date VARCHAR(191) NOT NULL UNIQUE,
  name         VARCHAR(191) NOT NULL,
  kind         VARCHAR(191) NOT NULL DEFAULT 'holiday',
  created_at   VARCHAR(191)         NOT NULL DEFAULT (CURRENT_TIMESTAMP)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;
CREATE INDEX idx_holiday_date ON sys_holiday(holiday_date);
INSERT IGNORE INTO sys_holiday(holiday_date, name, kind) VALUES
  ('2026-01-01', '元旦',   'holiday'),
  ('2026-05-01', '劳动节', 'holiday'),
  ('2026-06-19', '端午节', 'holiday');


-- MySQL 表字符集统一（建表后追加）
-- 在生产 import 时，若未默认 utf8mb4，请加：
--   ALTER DATABASE oa_main CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci;
