-- W6 收尾：其余 8 条 Top-10 流程的"专用业务回写表"。
-- 此前 leave/expense/overtime 有专用表，其余 8 条仅落通用 biz_generic_record（无 typed 语义）。
-- 这里为 8 条各建 typed 表，由 outbox_consumer 双写（专用表 + 仍写 generic 兜底，保证
-- 现有 /biz/records、MyRecords 页与 smoke 9.18 supply-apply→generic 断言不被破坏）。
-- 幂等：instance_id UNIQUE + INSERT OR IGNORE（重复消费不产生重复行）。

CREATE TABLE IF NOT EXISTS biz_trip_record (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  instance_id VARCHAR(191) NOT NULL UNIQUE,
  business_key TEXT,
  applicant_id INTEGER,
  applicant_username TEXT,
  destination TEXT,
  start_date TEXT,
  end_date TEXT,
  abroad INTEGER,
  reason TEXT,
  outcome TEXT,
  approved_at TEXT NOT NULL DEFAULT (datetime('now','localtime'))
);
CREATE INDEX IF NOT EXISTS idx_trip_applicant ON biz_trip_record(applicant_id);

CREATE TABLE IF NOT EXISTS biz_seal_record (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  instance_id VARCHAR(191) NOT NULL UNIQUE,
  business_key TEXT,
  applicant_id INTEGER,
  applicant_username TEXT,
  seal_type TEXT,
  file_name TEXT,
  copies INTEGER,
  reason TEXT,
  outcome TEXT,
  approved_at TEXT NOT NULL DEFAULT (datetime('now','localtime'))
);
CREATE INDEX IF NOT EXISTS idx_seal_applicant ON biz_seal_record(applicant_id);

CREATE TABLE IF NOT EXISTS biz_vehicle_record (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  instance_id VARCHAR(191) NOT NULL UNIQUE,
  business_key TEXT,
  applicant_id INTEGER,
  applicant_username TEXT,
  use_date TEXT,
  destination TEXT,
  passengers INTEGER,
  reason TEXT,
  outcome TEXT,
  approved_at TEXT NOT NULL DEFAULT (datetime('now','localtime'))
);
CREATE INDEX IF NOT EXISTS idx_vehicle_applicant ON biz_vehicle_record(applicant_id);

CREATE TABLE IF NOT EXISTS biz_entry_record (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  instance_id VARCHAR(191) NOT NULL UNIQUE,
  business_key TEXT,
  applicant_id INTEGER,
  applicant_username TEXT,
  candidate_name TEXT,
  dept TEXT,
  position TEXT,
  entry_date TEXT,
  outcome TEXT,
  approved_at TEXT NOT NULL DEFAULT (datetime('now','localtime'))
);
CREATE INDEX IF NOT EXISTS idx_entry_applicant ON biz_entry_record(applicant_id);

CREATE TABLE IF NOT EXISTS biz_resignation_record (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  instance_id VARCHAR(191) NOT NULL UNIQUE,
  business_key TEXT,
  applicant_id INTEGER,
  applicant_username TEXT,
  last_date TEXT,
  reason TEXT,
  handover TEXT,
  outcome TEXT,
  approved_at TEXT NOT NULL DEFAULT (datetime('now','localtime'))
);
CREATE INDEX IF NOT EXISTS idx_resignation_applicant ON biz_resignation_record(applicant_id);

CREATE TABLE IF NOT EXISTS biz_contract_record (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  instance_id VARCHAR(191) NOT NULL UNIQUE,
  business_key TEXT,
  applicant_id INTEGER,
  applicant_username TEXT,
  contract_name TEXT,
  party TEXT,
  amount REAL,
  start_date TEXT,
  end_date TEXT,
  outcome TEXT,
  approved_at TEXT NOT NULL DEFAULT (datetime('now','localtime'))
);
CREATE INDEX IF NOT EXISTS idx_contract_applicant ON biz_contract_record(applicant_id);

CREATE TABLE IF NOT EXISTS biz_outdoc_record (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  instance_id VARCHAR(191) NOT NULL UNIQUE,
  business_key TEXT,
  applicant_id INTEGER,
  applicant_username TEXT,
  title TEXT,
  doc_type TEXT,
  content TEXT,
  outcome TEXT,
  approved_at TEXT NOT NULL DEFAULT (datetime('now','localtime'))
);
CREATE INDEX IF NOT EXISTS idx_outdoc_applicant ON biz_outdoc_record(applicant_id);

CREATE TABLE IF NOT EXISTS biz_supply_record (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  instance_id VARCHAR(191) NOT NULL UNIQUE,
  business_key TEXT,
  applicant_id INTEGER,
  applicant_username TEXT,
  item_name TEXT,
  qty INTEGER,
  reason TEXT,
  outcome TEXT,
  approved_at TEXT NOT NULL DEFAULT (datetime('now','localtime'))
);
CREATE INDEX IF NOT EXISTS idx_supply_applicant ON biz_supply_record(applicant_id);
