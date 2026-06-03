-- 由 sqlite2mysql.py 从 20260527001200_flow_form_seed.sql 自动转换 ─ 上线前请人工 review
-- W6 收尾：Top-10 + overtime 共 11 条预置流程的表单 Schema seed。
-- 此前 flow_form_schema 仅有 leave_v1（设计器手工建）/smoke_form，其余流程 formKey 行数为 0，
-- 导致 Apply.vue 除 leave 外全部退化为手填原始 JSON。这里把 BPMN 里声明的 formKey
-- （{processKey}_v1，见 processes/*.bpmn20.xml 的 flowable:formKey）补齐为可渲染的预置表单。
--
-- 幂等：INSERT OR IGNORE + 不写显式 id + ver_no=1，命中 UNIQUE(form_key, ver_no) 即跳过，
-- 不会与已存在的 leave_v1 冲突，也不影响 smoke 对 leave_v1 的"创建新版本"流程。
-- schema_json 形状与 components/DynamicForm.vue 对齐：{fields:[{key,label,type,required,...}]}。

INSERT IGNORE INTO flow_form_schema(form_key, ver_no, schema_json, is_active, remark) VALUES
('leave_v1', 1, '{"fields":[{"key":"leaveType","label":"请假类型","type":"select","required":true,"options":[{"label":"事假","value":"personal"},{"label":"病假","value":"sick"},{"label":"年假","value":"annual"},{"label":"调休","value":"comp"}]},{"key":"days","label":"请假天数","type":"number","required":true,"min":0.5,"step":0.5},{"key":"reason","label":"请假事由","type":"textarea","required":true}]}', 1, '预置请假表单'),
('expense_v1', 1, '{"fields":[{"key":"title","label":"报销摘要","type":"text","required":true},{"key":"category","label":"费用类别","type":"select","required":true,"options":[{"label":"差旅","value":"travel"},{"label":"办公","value":"office"},{"label":"招待","value":"meal"},{"label":"其他","value":"other"}]},{"key":"amount","label":"报销金额(元)","type":"number","required":true,"min":0},{"key":"reason","label":"事由说明","type":"textarea"}]}', 1, '预置报销表单'),
('overtime_v1', 1, '{"fields":[{"key":"otDate","label":"加班日期","type":"date","required":true},{"key":"hours","label":"加班时长(小时)","type":"number","required":true,"min":0.5,"step":0.5},{"key":"reason","label":"加班事由","type":"textarea","required":true}]}', 1, '预置加班表单'),
('trip_v1', 1, '{"fields":[{"key":"destination","label":"出差目的地","type":"text","required":true},{"key":"startDate","label":"出发日期","type":"date","required":true},{"key":"endDate","label":"返回日期","type":"date","required":true},{"key":"abroad","label":"是否境外","type":"switch"},{"key":"reason","label":"出差事由","type":"textarea","required":true}]}', 1, '预置出差表单'),
('seal_v1', 1, '{"fields":[{"key":"sealType","label":"印章类型","type":"select","required":true,"options":[{"label":"公章","value":"company"},{"label":"合同章","value":"contract"},{"label":"财务章","value":"finance"},{"label":"法人章","value":"legal"}]},{"key":"fileName","label":"用印文件","type":"text","required":true},{"key":"copies","label":"用印份数","type":"number","required":true,"min":1},{"key":"reason","label":"用印事由","type":"textarea","required":true}]}', 1, '预置用印表单'),
('vehicle_v1', 1, '{"fields":[{"key":"useDate","label":"用车日期","type":"date","required":true},{"key":"destination","label":"目的地","type":"text","required":true},{"key":"passengers","label":"乘车人数","type":"number","min":1},{"key":"reason","label":"用车事由","type":"textarea","required":true}]}', 1, '预置用车表单'),
('entry_v1', 1, '{"fields":[{"key":"candidateName","label":"入职人姓名","type":"text","required":true},{"key":"dept","label":"入职部门","type":"text","required":true},{"key":"position","label":"拟任岗位","type":"text","required":true},{"key":"entryDate","label":"入职日期","type":"date","required":true}]}', 1, '预置入职表单'),
('resignation_v1', 1, '{"fields":[{"key":"lastDate","label":"离职日期","type":"date","required":true},{"key":"reason","label":"离职原因","type":"textarea","required":true},{"key":"handover","label":"工作交接说明","type":"textarea"}]}', 1, '预置离职表单'),
('contract_v1', 1, '{"fields":[{"key":"contractName","label":"合同名称","type":"text","required":true},{"key":"party","label":"对方主体","type":"text","required":true},{"key":"amount","label":"合同金额(元)","type":"number","required":true,"min":0},{"key":"startDate","label":"生效日期","type":"date"},{"key":"endDate","label":"到期日期","type":"date"}]}', 1, '预置合同审批表单'),
('outdoc_v1', 1, '{"fields":[{"key":"title","label":"发文标题","type":"text","required":true},{"key":"docType","label":"文种","type":"select","required":true,"options":[{"label":"通知","value":"notice"},{"label":"请示","value":"request"},{"label":"报告","value":"report"},{"label":"函","value":"letter"}]},{"key":"content","label":"正文内容","type":"textarea","required":true}]}', 1, '预置对外发文表单'),
('supply_v1', 1, '{"fields":[{"key":"itemName","label":"用品名称","type":"text","required":true},{"key":"qty","label":"申领数量","type":"number","required":true,"min":1},{"key":"reason","label":"申领事由","type":"textarea"}]}', 1, '预置用品申领表单');


-- MySQL 表字符集统一（建表后追加）
-- 在生产 import 时，若未默认 utf8mb4，请加：
--   ALTER DATABASE oa_main CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci;
