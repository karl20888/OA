-- 由 sqlite2mysql.py 从 20260606160000_asset_useful_life.sql 自动转换 ─ 上线前请人工 review
-- P3-E1 资产报废到期预警：补「使用年限(年)」字段。
-- 报废到期 = 采购时间(purchase_date) + useful_life_years 年，临近(30 天内/已过)且未报废则预警。
-- 既有 purchase_date 列 + /asset/alerts 端点已在，此处仅补该字段并新增 scrapDue 预警维度。
ALTER TABLE asset_ledger ADD COLUMN useful_life_years INTEGER;


-- MySQL 表字符集统一（建表后追加）
-- 在生产 import 时，若未默认 utf8mb4，请加：
--   ALTER DATABASE oa_main CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci;
