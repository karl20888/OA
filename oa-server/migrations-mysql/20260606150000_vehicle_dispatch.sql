-- 由 sqlite2mysql.py 从 20260606150000_vehicle_dispatch.sql 自动转换 ─ 上线前请人工 review
-- P3-D 派车流程：从已批准用车申请(biz_vehicle_record outcome='approve')指派车辆+司机
-- → 生成行车记录(admin_vehicle_trip，instance_id 关联申请)，车辆置 in_use。
-- admin_vehicle_trip 建表已含 instance_id 列，此处仅补 driver_name(派车时落库的司机，供溯源)。
ALTER TABLE admin_vehicle_trip ADD COLUMN driver_name VARCHAR(191);


-- MySQL 表字符集统一（建表后追加）
-- 在生产 import 时，若未默认 utf8mb4，请加：
--   ALTER DATABASE oa_main CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci;
