-- 密码复杂度策略参数（需求 3.1 账号管理 / P1-B）。
-- 与 oa_common::PasswordPolicy 默认值对齐：最小长度 8（已在 20260601 seed 的 sys.password.minLen）、
-- 默认仅要求含数字。这里补 require* 四项；幂等 INSERT OR IGNORE，不覆盖管理员已改的值。
INSERT OR IGNORE INTO sys_config (config_key, config_value, config_name, remark) VALUES
  ('sys.password.requireUpper',   '0', '密码需含大写字母', '0关闭 1开启'),
  ('sys.password.requireLower',   '0', '密码需含小写字母', '0关闭 1开启'),
  ('sys.password.requireDigit',   '1', '密码需含数字',     '0关闭 1开启'),
  ('sys.password.requireSpecial', '0', '密码需含特殊字符', '0关闭 1开启');
