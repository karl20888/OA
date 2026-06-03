-- 流程抄送 flow_cc（Rust 本地业务，不进 Flowable）：
-- 发起流程时把实例抄送给指定用户，被抄送人可在「我的抄送」查看 / 标记已读。
-- 关联键为 instance_id（Flowable 实例 id），title 取 processName(无则 processKey)。
CREATE TABLE IF NOT EXISTS flow_cc (
  id           INTEGER PRIMARY KEY AUTOINCREMENT,
  instance_id  VARCHAR(191),                 -- Flowable 流程实例 id
  process_key  VARCHAR(191),                 -- 流程定义 key
  title        VARCHAR(191),                 -- 展示标题（processName 优先，回退 processKey）
  cc_user_id   INTEGER NOT NULL,             -- 被抄送人 = 列表归属者
  from_user_id INTEGER,                      -- 发起人
  read_at      TEXT,                         -- 已读时间，NULL=未读
  created_at   TEXT NOT NULL DEFAULT (datetime('now','localtime'))
);
CREATE INDEX IF NOT EXISTS idx_flow_cc_user ON flow_cc(cc_user_id, read_at);
CREATE INDEX IF NOT EXISTS idx_flow_cc_inst ON flow_cc(instance_id);
