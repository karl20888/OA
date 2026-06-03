-- 由 sqlite2mysql.py 从 20260527001800_admin_module.sql 自动转换 ─ 上线前请人工 review
-- W7 行政办公模块 oa-admin（需求 §3.6 / 设计文档 15）。
-- MVP 范围：会议室 + 会议预约(冲突检测) + 办公用品(库存/申领/低库存预警) + 统计。
-- 后续扩展：印章台账/用印、车辆/派车/行车记录、考勤打卡/月报/申诉、日程。

-- 会议室
CREATE TABLE IF NOT EXISTS admin_meeting_room (
  id         BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  name       TEXT    NOT NULL,
  location   TEXT,
  capacity   INTEGER NOT NULL DEFAULT 0,
  status     VARCHAR(191)    NOT NULL DEFAULT 'enabled',  -- enabled / disabled
  created_at VARCHAR(191)    NOT NULL DEFAULT (CURRENT_TIMESTAMP)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

-- 会议预约
CREATE TABLE IF NOT EXISTS admin_meeting (
  id          BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  room_id     INTEGER NOT NULL,
  room_name   TEXT,
  title       TEXT    NOT NULL,
  start_time  VARCHAR(191)    NOT NULL,                    -- 'YYYY-MM-DD HH:MM'
  end_time    TEXT    NOT NULL,
  organizer_id   INTEGER,
  organizer_name TEXT,
  status      VARCHAR(191)    NOT NULL DEFAULT 'booked',   -- booked / cancelled / done
  remark      TEXT,
  created_at  VARCHAR(191)    NOT NULL DEFAULT (CURRENT_TIMESTAMP),
  created_by  INTEGER
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;
CREATE INDEX idx_admin_meeting_room ON admin_meeting(room_id, start_time);

-- 办公用品
CREATE TABLE IF NOT EXISTS admin_supply (
  id            BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  sku           VARCHAR(191)    NOT NULL UNIQUE,
  name          TEXT    NOT NULL,
  category      TEXT,
  unit          VARCHAR(191)    DEFAULT '个',
  stock         INTEGER NOT NULL DEFAULT 0,
  low_threshold INTEGER NOT NULL DEFAULT 10,       -- 低库存预警阈值
  created_at    VARCHAR(191)    NOT NULL DEFAULT (CURRENT_TIMESTAMP)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

-- 用品申领
CREATE TABLE IF NOT EXISTS admin_supply_claim (
  id          BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  supply_id   INTEGER NOT NULL,
  supply_name TEXT,
  qty         INTEGER NOT NULL DEFAULT 1,
  claimant_id   INTEGER,
  claimant_name TEXT,
  claim_date  TEXT    NOT NULL DEFAULT (CURRENT_TIMESTAMP),
  remark      TEXT
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;
CREATE INDEX idx_admin_claim_supply ON admin_supply_claim(supply_id);

-- 样例 seed
INSERT IGNORE INTO admin_meeting_room(id, name, location, capacity, status) VALUES
  (1, '大会议室', '总部 3 楼', 30, 'enabled'),
  (2, '洽谈室 A', '总部 2 楼', 6, 'enabled'),
  (3, '视频会议室', '总部 5 楼', 12, 'enabled');

INSERT IGNORE INTO admin_supply(id, sku, name, category, unit, stock, low_threshold) VALUES
  (1, 'SKU-A4', 'A4 复印纸', '纸张', '包', 50, 20),
  (2, 'SKU-PEN', '中性笔', '文具', '支', 8, 20),
  (3, 'SKU-INK', '打印机墨盒', '耗材', '个', 5, 5);


-- MySQL 表字符集统一（建表后追加）
-- 在生产 import 时，若未默认 utf8mb4，请加：
--   ALTER DATABASE oa_main CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci;
