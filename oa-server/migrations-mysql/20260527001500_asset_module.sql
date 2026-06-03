-- 由 sqlite2mysql.py 从 20260527001500_asset_module.sql 自动转换 ─ 上线前请人工 review
-- W8 资产管理模块 oa-asset（需求 §3.8 / 设计文档 17）。
-- MVP 范围：资产分类树 + 资产台账 CRUD/检索 + 资产流转(领用/归还/调拨/维修/报废,记录+状态机) + 统计 + 预警查询。
-- 后续扩展(文档已设计,未在本迁移)：流程审批化流转、扫码盘点、二维码 PDF、折旧计算。

-- 资产分类树
CREATE TABLE IF NOT EXISTS asset_category (
  id          BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  parent_id   INTEGER NOT NULL DEFAULT 0,
  name        TEXT    NOT NULL,
  code        TEXT    NOT NULL,
  is_lowvalue INTEGER NOT NULL DEFAULT 0,     -- 0 固定资产 / 1 低值易耗
  sort_no     INTEGER NOT NULL DEFAULT 0,
  created_at  VARCHAR(191)    NOT NULL DEFAULT (CURRENT_TIMESTAMP),
  deleted_at  VARCHAR(191)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;
CREATE INDEX idx_asset_cat_parent ON asset_category(parent_id);

-- 资产台账主表
CREATE TABLE IF NOT EXISTS asset_ledger (
  id            BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  asset_no      VARCHAR(191)    NOT NULL UNIQUE,        -- 资产编号(全库唯一)
  name          TEXT    NOT NULL,
  category_id   INTEGER,
  category_name TEXT,
  spec          TEXT,                            -- 规格
  brand         TEXT,
  model         TEXT,
  sn            TEXT,                            -- 序列号
  vendor        TEXT,                            -- 厂商/供应商
  purchase_date TEXT,
  price REAL,                            -- 采购单价(元)
  company_id    INTEGER,
  dept_id       INTEGER,
  dept_name     TEXT,
  user_id       INTEGER,                         -- 当前使用人
  user_name     TEXT,
  location      TEXT,                            -- 存放位置
  status        VARCHAR(191)    NOT NULL DEFAULT 'idle', -- idle 闲置/入库 · in_use 在用 · repair 维修 · borrowed 借出 · scrapped 报废 · lost 丢失
  warranty_until    TEXT,                        -- 保修截止
  next_maintain_at  TEXT,                        -- 下次保养
  remark        TEXT,
  ext_json      TEXT,                            -- 软件/不动产等特殊字段兜底
  created_at    VARCHAR(191)    NOT NULL DEFAULT (CURRENT_TIMESTAMP),
  created_by    INTEGER,
  updated_at    TEXT    NOT NULL DEFAULT (CURRENT_TIMESTAMP),
  updated_by    INTEGER,
  deleted_at    VARCHAR(191)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;
CREATE INDEX idx_asset_status   ON asset_ledger(status);
CREATE INDEX idx_asset_dept     ON asset_ledger(dept_id);
CREATE INDEX idx_asset_category ON asset_ledger(category_id);
CREATE INDEX idx_asset_user     ON asset_ledger(user_id);

-- 资产流转记录(每次操作 1 行,资产详情时间线)
CREATE TABLE IF NOT EXISTS asset_transfer (
  id           BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  asset_id     INTEGER NOT NULL,
  action       TEXT    NOT NULL,                 -- claim/return/transfer/borrow/repair/scrap/inventory-adj
  from_dept_id INTEGER,
  to_dept_id   INTEGER,
  from_user_id INTEGER,
  to_user_id   INTEGER,
  remark       TEXT,
  operator_id  INTEGER,
  acted_at     TEXT    NOT NULL DEFAULT (CURRENT_TIMESTAMP)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;
CREATE INDEX idx_asset_tf_asset ON asset_transfer(asset_id);

-- 分类 seed
INSERT IGNORE INTO asset_category(id, parent_id, name, code, is_lowvalue, sort_no) VALUES
  (1, 0, '办公设备', 'OFFICE', 0, 1),
  (2, 0, 'IT 设备',  'IT',     0, 2),
  (3, 0, '家具',     'FURN',   0, 3),
  (4, 0, '车辆',     'CAR',    0, 4),
  (5, 0, '低值易耗', 'LOW',    1, 5),
  (6, 2, '笔记本',   'IT-LAP', 0, 1),
  (7, 2, '台式机',   'IT-PC',  0, 2);

-- 样例资产 seed(便于页面/统计/smoke 有初始数据)
INSERT IGNORE INTO asset_ledger(id, asset_no, name, category_id, category_name, brand, model, price, company_id, dept_id, dept_name, location, status, created_by, updated_by) VALUES
  (1, 'IT-LAP-0001', 'ThinkPad X1', 6, '笔记本', 'Lenovo', 'X1 Carbon', 9999.0, 1, NULL, '总部', '总部 IT 库房', 'idle', 1, 1),
  (2, 'IT-PC-0001',  '研发台式机', 7, '台式机', 'Dell', 'OptiPlex', 6500.0, 1, NULL, '研发部', '研发工位', 'in_use', 1, 1),
  (3, 'OFFICE-0001', '投影仪',     1, '办公设备', 'Epson', 'CB-X06', 3200.0, 1, NULL, '行政部', '会议室 A', 'idle', 1, 1);


-- MySQL 表字符集统一（建表后追加）
-- 在生产 import 时，若未默认 utf8mb4，请加：
--   ALTER DATABASE oa_main CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci;
