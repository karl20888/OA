-- P1.4 基础参数配置（item1）：品牌/办公参数默认值 + 节假日表。
-- 品牌项以 sys_config 键值承载（沿用现有参数 CRUD），新增专项默认键 + 公开 branding 读取端点。
INSERT OR IGNORE INTO sys_config(config_key, config_value, config_name, remark) VALUES
  ('sys.brand.logo',      '',                          '企业Logo',   '顶栏/登录页 logo（图片URL或附件id）'),
  ('sys.brand.loginBg',   '',                          '登录页背景', '登录页背景图（URL或附件id）'),
  ('sys.brand.copyright', '© 2026 天行集团 · 云泽OA',  '版权信息',   '页脚版权'),
  ('sys.office.time',     '09:00-18:00',               '办公时间',   '标准上下班时间'),
  ('sys.office.timezone', 'Asia/Shanghai',             '时区',       'IANA 时区'),
  ('sys.i18n.locales',    'zh-CN,en',                  '可用语言包', '逗号分隔的语言代码');

-- 节假日表（办公日历）：holiday 放假 / workday 调休上班。
CREATE TABLE IF NOT EXISTS sys_holiday (
  id           INTEGER PRIMARY KEY AUTOINCREMENT,
  holiday_date VARCHAR(191) NOT NULL UNIQUE,
  name         VARCHAR(191) NOT NULL,
  kind         VARCHAR(191) NOT NULL DEFAULT 'holiday',
  created_at   TEXT         NOT NULL DEFAULT (datetime('now','localtime'))
);
CREATE INDEX IF NOT EXISTS idx_holiday_date ON sys_holiday(holiday_date);
INSERT OR IGNORE INTO sys_holiday(holiday_date, name, kind) VALUES
  ('2026-01-01', '元旦',   'holiday'),
  ('2026-05-01', '劳动节', 'holiday'),
  ('2026-06-19', '端午节', 'holiday');
