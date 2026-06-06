-- P3-C 公告互动：公告 + 评论 + 点赞 + 已读
CREATE TABLE IF NOT EXISTS sys_announcement (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  title TEXT NOT NULL,
  content TEXT,
  category TEXT,
  author_id INTEGER,
  author_name TEXT,
  dept_id INTEGER,
  pinned INTEGER NOT NULL DEFAULT 0,
  publish_at TEXT,
  visible_scope TEXT NOT NULL DEFAULT 'all',
  status INTEGER NOT NULL DEFAULT 1,
  view_count INTEGER NOT NULL DEFAULT 0,
  like_count INTEGER NOT NULL DEFAULT 0,
  comment_count INTEGER NOT NULL DEFAULT 0,
  created_at TEXT NOT NULL DEFAULT (datetime('now','localtime'))
);

CREATE TABLE IF NOT EXISTS sys_announce_comment (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  ann_id INTEGER NOT NULL,
  user_id INTEGER,
  user_name TEXT,
  content TEXT NOT NULL,
  created_at TEXT NOT NULL DEFAULT (datetime('now','localtime'))
);

CREATE TABLE IF NOT EXISTS sys_announce_like (
  ann_id INTEGER NOT NULL,
  user_id INTEGER NOT NULL,
  created_at TEXT NOT NULL DEFAULT (datetime('now','localtime')),
  PRIMARY KEY(ann_id,user_id)
);

CREATE TABLE IF NOT EXISTS sys_announce_read (
  ann_id INTEGER NOT NULL,
  user_id INTEGER NOT NULL,
  read_at TEXT NOT NULL DEFAULT (datetime('now','localtime')),
  PRIMARY KEY(ann_id,user_id)
);

CREATE INDEX IF NOT EXISTS idx_ann_comment ON sys_announce_comment(ann_id);

-- seed 样例公告
INSERT OR IGNORE INTO sys_announcement(id, title, content, category, author_id, author_name, pinned, publish_at, visible_scope, status) VALUES
  (1, '欢迎使用天行 OA 知识库与公告', '知识库已上线，欢迎大家上传分享制度、模板与培训资料。', '系统公告', 1, '系统管理员', 1, datetime('now','localtime'), 'all', 1),
  (2, '关于规范办公时间的通知', '公司办公时间为 09:00-18:00，请大家合理安排工作。', '行政通知', 1, '系统管理员', 0, datetime('now','localtime'), 'all', 1);
