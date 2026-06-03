-- 由 sqlite2mysql.py 从 20260603008000_flow_cc.sql 自动转换 ─ 上线前请人工 review
-- 流程抄送 flow_cc（Rust 本地业务，不进 Flowable）：
-- 发起流程时把实例抄送给指定用户，被抄送人可在「我的抄送」查看 / 标记已读。
-- 关联键为 instance_id（Flowable 实例 id），title 取 processName(无则 processKey)。
CREATE TABLE IF NOT EXISTS flow_cc (
  id           BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  instance_id  VARCHAR(191),                 -- Flowable 流程实例 id
  process_key  VARCHAR(191),                 -- 流程定义 key
  title        VARCHAR(191),                 -- 展示标题（processName 优先，回退 processKey）
  cc_user_id   INTEGER NOT NULL,             -- 被抄送人 = 列表归属者
  from_user_id INTEGER,                      -- 发起人
  read_at      VARCHAR(191),                         -- 已读时间，NULL=未读
  created_at   VARCHAR(191) NOT NULL DEFAULT (CURRENT_TIMESTAMP)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;
CREATE INDEX idx_flow_cc_user ON flow_cc(cc_user_id, read_at);
CREATE INDEX idx_flow_cc_inst ON flow_cc(instance_id);


-- MySQL 表字符集统一（建表后追加）
-- 在生产 import 时，若未默认 utf8mb4，请加：
--   ALTER DATABASE oa_main CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci;
