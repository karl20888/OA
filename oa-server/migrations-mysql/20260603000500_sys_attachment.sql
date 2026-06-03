-- 由 sqlite2mysql.py 从 20260603000500_sys_attachment.sql 自动转换 ─ 上线前请人工 review
-- P0.1 文件存储抽象（item28）：全局附件元数据表。
-- 文件字节由 FileStore 适配器（本地磁盘默认 / OSS·COS·S3·MinIO 配置位）落存储；
-- 此表只存元数据 + storage_key，业务侧（公文扫描件/培训资料/用印文件/报表导出）只关联 attachment id。
CREATE TABLE IF NOT EXISTS sys_attachment (
  id           BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  biz_type     VARCHAR(191)    NOT NULL,                 -- 业务域：doc / hr_training / seal / asset / report ...
  biz_id       VARCHAR(191),                              -- 关联业务行 id（字符串，兼容流程 instanceId）
  file_name    VARCHAR(191)    NOT NULL,                  -- 原始文件名（仅展示/下载用，不参与磁盘路径）
  mime         VARCHAR(191),                              -- content-type
  size         INTEGER         NOT NULL DEFAULT 0,        -- 字节数
  storage_key  VARCHAR(191)    NOT NULL,                  -- 适配器内部 key（本地相对路径 / 对象 key）
  storage_kind VARCHAR(191)    NOT NULL DEFAULT 'local',  -- 写入时的适配器类型，便于多后端共存/迁移
  uploaded_by  INTEGER         NOT NULL DEFAULT 0,
  created_at   VARCHAR(191)            NOT NULL DEFAULT (CURRENT_TIMESTAMP)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;
CREATE INDEX idx_attach_biz      ON sys_attachment(biz_type, biz_id);
CREATE INDEX idx_attach_uploader ON sys_attachment(uploaded_by);

-- 通用文件权限点（perm_type=3 接口）。super_admin 由 ensure_perm 直接放行，此处仍 seed 兜底。
INSERT IGNORE INTO org_permission(id, parent_id, perm_code, perm_name, perm_type, sort_no) VALUES
  (4701, NULL, 'file.upload', '上传附件', 3, 71),
  (4702, NULL, 'file.read',   '下载附件', 3, 72);

-- 文件能力对所有角色开放（附件上传/下载是跨模块通用动作，按现有角色全量授予）。
INSERT IGNORE INTO org_role_permission(role_code, perm_code)
SELECT role_code, 'file.upload' FROM org_role;
INSERT IGNORE INTO org_role_permission(role_code, perm_code)
SELECT role_code, 'file.read' FROM org_role;


-- MySQL 表字符集统一（建表后追加）
-- 在生产 import 时，若未默认 utf8mb4，请加：
--   ALTER DATABASE oa_main CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci;
