-- 用户偏好：sys_user_preference（每用户一行，prefs 存 JSON 文本）
-- SQLite 真源（手写）；MySQL 版由 scripts/sqlite2mysql.py 正则转换生成。
-- 字段松散、整存整取（theme / language / sidebarCollapsed / pageSize / notifyEnabled ...），
-- 故用单 JSON 列，无需为每个偏好建列。无 seed：首次 GET 无行时由后端返回默认值。

CREATE TABLE IF NOT EXISTS sys_user_preference (
  user_id    INTEGER PRIMARY KEY,                        -- 唯一，等于 sys_user.id
  prefs      TEXT NOT NULL DEFAULT '{}',                 -- JSON 对象
  updated_at TEXT NOT NULL DEFAULT (datetime('now', 'localtime'))
);
