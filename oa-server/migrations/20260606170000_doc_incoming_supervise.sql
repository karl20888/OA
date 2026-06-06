-- P3-E3 公文督办：收文办理进度字段。
-- supervisor_name(督办人) + due_date(督办截止) 列已在;此处补 progress(办理进度 0-100)。
-- 配套新增端点:督办指派(更新督办人/截止)、进度更新、逾期催办(发 sys_notification 提醒承办人)。
ALTER TABLE doc_incoming ADD COLUMN progress INTEGER DEFAULT 0;
