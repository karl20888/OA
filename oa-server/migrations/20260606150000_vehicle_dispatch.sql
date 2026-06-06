-- P3-D 派车流程：从已批准用车申请(biz_vehicle_record outcome='approve')指派车辆+司机
-- → 生成行车记录(admin_vehicle_trip，instance_id 关联申请)，车辆置 in_use。
-- admin_vehicle_trip 建表已含 instance_id 列，此处仅补 driver_name(派车时落库的司机，供溯源)。
ALTER TABLE admin_vehicle_trip ADD COLUMN driver_name VARCHAR(191);
