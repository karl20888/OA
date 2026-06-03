-- 由 sqlite2mysql.py 从 20260527001400_biz_specialized.sql 自动转换 ─ 上线前请人工 review
-- W6 收尾：其余 8 条 Top-10 流程的"专用业务回写表"。
-- 此前 leave/expense/overtime 有专用表，其余 8 条仅落通用 biz_generic_record（无 typed 语义）。
-- 这里为 8 条各建 typed 表，由 outbox_consumer 双写（专用表 + 仍写 generic 兜底，保证
-- 现有 /biz/records、MyRecords 页与 smoke 9.18 supply-apply→generic 断言不被破坏）。
-- 幂等：instance_id UNIQUE + INSERT OR IGNORE（重复消费不产生重复行）。

CREATE TABLE IF NOT EXISTS biz_trip_record (
  id BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  instance_id VARCHAR(191) NOT NULL UNIQUE,
  business_key VARCHAR(191),
  applicant_id INTEGER,
  applicant_username TEXT,
  destination TEXT,
  start_date TEXT,
  end_date VARCHAR(191),
  abroad INTEGER,
  reason TEXT,
  outcome TEXT,
  approved_at TEXT NOT NULL DEFAULT (CURRENT_TIMESTAMP)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;
CREATE INDEX idx_trip_applicant ON biz_trip_record(applicant_id);

CREATE TABLE IF NOT EXISTS biz_seal_record (
  id BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  instance_id VARCHAR(191) NOT NULL UNIQUE,
  business_key VARCHAR(191),
  applicant_id INTEGER,
  applicant_username TEXT,
  seal_type TEXT,
  file_name TEXT,
  copies INTEGER,
  reason TEXT,
  outcome TEXT,
  approved_at TEXT NOT NULL DEFAULT (CURRENT_TIMESTAMP)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;
CREATE INDEX idx_seal_applicant ON biz_seal_record(applicant_id);

CREATE TABLE IF NOT EXISTS biz_vehicle_record (
  id BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  instance_id VARCHAR(191) NOT NULL UNIQUE,
  business_key VARCHAR(191),
  applicant_id INTEGER,
  applicant_username TEXT,
  use_date TEXT,
  destination TEXT,
  passengers INTEGER,
  reason TEXT,
  outcome TEXT,
  approved_at TEXT NOT NULL DEFAULT (CURRENT_TIMESTAMP)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;
CREATE INDEX idx_vehicle_applicant ON biz_vehicle_record(applicant_id);

CREATE TABLE IF NOT EXISTS biz_entry_record (
  id BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  instance_id VARCHAR(191) NOT NULL UNIQUE,
  business_key VARCHAR(191),
  applicant_id INTEGER,
  applicant_username TEXT,
  candidate_name TEXT,
  dept TEXT,
  position TEXT,
  entry_date TEXT,
  outcome TEXT,
  approved_at TEXT NOT NULL DEFAULT (CURRENT_TIMESTAMP)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;
CREATE INDEX idx_entry_applicant ON biz_entry_record(applicant_id);

CREATE TABLE IF NOT EXISTS biz_resignation_record (
  id BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  instance_id VARCHAR(191) NOT NULL UNIQUE,
  business_key VARCHAR(191),
  applicant_id INTEGER,
  applicant_username TEXT,
  last_date TEXT,
  reason TEXT,
  handover TEXT,
  outcome TEXT,
  approved_at TEXT NOT NULL DEFAULT (CURRENT_TIMESTAMP)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;
CREATE INDEX idx_resignation_applicant ON biz_resignation_record(applicant_id);

CREATE TABLE IF NOT EXISTS biz_contract_record (
  id BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  instance_id VARCHAR(191) NOT NULL UNIQUE,
  business_key VARCHAR(191),
  applicant_id INTEGER,
  applicant_username TEXT,
  contract_name TEXT,
  party TEXT,
  amount REAL,
  start_date TEXT,
  end_date VARCHAR(191),
  outcome TEXT,
  approved_at TEXT NOT NULL DEFAULT (CURRENT_TIMESTAMP)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;
CREATE INDEX idx_contract_applicant ON biz_contract_record(applicant_id);

CREATE TABLE IF NOT EXISTS biz_outdoc_record (
  id BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  instance_id VARCHAR(191) NOT NULL UNIQUE,
  business_key VARCHAR(191),
  applicant_id INTEGER,
  applicant_username TEXT,
  title TEXT,
  doc_type VARCHAR(191),
  content TEXT,
  outcome TEXT,
  approved_at TEXT NOT NULL DEFAULT (CURRENT_TIMESTAMP)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;
CREATE INDEX idx_outdoc_applicant ON biz_outdoc_record(applicant_id);

CREATE TABLE IF NOT EXISTS biz_supply_record (
  id BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  instance_id VARCHAR(191) NOT NULL UNIQUE,
  business_key VARCHAR(191),
  applicant_id INTEGER,
  applicant_username TEXT,
  item_name TEXT,
  qty INTEGER,
  reason TEXT,
  outcome TEXT,
  approved_at TEXT NOT NULL DEFAULT (CURRENT_TIMESTAMP)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;
CREATE INDEX idx_supply_applicant ON biz_supply_record(applicant_id);


-- MySQL 表字符集统一（建表后追加）
-- 在生产 import 时，若未默认 utf8mb4，请加：
--   ALTER DATABASE oa_main CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci;
