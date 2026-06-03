-- 流程草稿附存向导模型 JSON：向导(FlowWizardModel)保存草稿时一并存，
-- 便于"再次用向导编辑"；为空表示该草稿仅有 bpmn_xml（高级模式编辑过，向导入口禁用）。
ALTER TABLE flow_definition_draft ADD COLUMN wizard_model TEXT;   -- FlowWizardModel JSON，可空
