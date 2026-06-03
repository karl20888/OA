-- 由 sqlite2mysql.py 从 20260603009000_flow_draft_wizard.sql 自动转换 ─ 上线前请人工 review
-- 流程草稿附存向导模型 JSON：向导(FlowWizardModel)保存草稿时一并存，
-- 便于"再次用向导编辑"；为空表示该草稿仅有 bpmn_xml（高级模式编辑过，向导入口禁用）。
ALTER TABLE flow_definition_draft ADD COLUMN wizard_model TEXT;   -- FlowWizardModel JSON，可空


-- MySQL 表字符集统一（建表后追加）
-- 在生产 import 时，若未默认 utf8mb4，请加：
--   ALTER DATABASE oa_main CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci;
