-- 由 sqlite2mysql.py 从 20260604141000_announcement.sql 自动转换 ─ 上线前请人工 review
-- P3-C 公告互动：公告 + 评论 + 点赞 + 已读
CREATE TABLE IF NOT EXISTS sys_announcement (
  id BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  title TEXT NOT NULL,
  content TEXT,
  category TEXT,
  author_id INTEGER,
  author_name TEXT,
  dept_id INTEGER,
  pinned INTEGER NOT NULL DEFAULT 0,
  publish_at TEXT,
  visible_scope TEXT NOT NULL DEFAULT ('all'),
  status INTEGER NOT NULL DEFAULT 1,
  view_count INTEGER NOT NULL DEFAULT 0,
  like_count INTEGER NOT NULL DEFAULT 0,
  comment_count INTEGER NOT NULL DEFAULT 0,
  created_at VARCHAR(191) NOT NULL DEFAULT (CURRENT_TIMESTAMP)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

CREATE TABLE IF NOT EXISTS sys_announce_comment (
  id BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  ann_id INTEGER NOT NULL,
  user_id INTEGER,
  user_name TEXT,
  content TEXT NOT NULL,
  created_at VARCHAR(191) NOT NULL DEFAULT (CURRENT_TIMESTAMP)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

CREATE TABLE IF NOT EXISTS sys_announce_like (
  ann_id INTEGER NOT NULL,
  user_id INTEGER NOT NULL,
  created_at VARCHAR(191) NOT NULL DEFAULT (CURRENT_TIMESTAMP),
  PRIMARY KEY(ann_id,user_id)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

CREATE TABLE IF NOT EXISTS sys_announce_read (
  ann_id INTEGER NOT NULL,
  user_id INTEGER NOT NULL,
  read_at VARCHAR(191) NOT NULL DEFAULT (CURRENT_TIMESTAMP),
  PRIMARY KEY(ann_id,user_id)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

CREATE INDEX idx_ann_comment ON sys_announce_comment(ann_id);

-- seed 样例公告
INSERT IGNORE INTO sys_announcement(id, title, content, category, author_id, author_name, pinned, publish_at, visible_scope, status) VALUES
  (1, '欢迎使用天行 OA 知识库与公告', '知识库已上线，欢迎大家上传分享制度、模板与培训资料。', '系统公告', 1, '系统管理员', 1, CURRENT_TIMESTAMP, 'all', 1),
  (2, '关于规范办公时间的通知', '公司办公时间为 09:00-18:00，请大家合理安排工作。', '行政通知', 1, '系统管理员', 0, CURRENT_TIMESTAMP, 'all', 1);


-- MySQL 表字符集统一（建表后追加）
-- 在生产 import 时，若未默认 utf8mb4，请加：
--   ALTER DATABASE oa_main CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci;
