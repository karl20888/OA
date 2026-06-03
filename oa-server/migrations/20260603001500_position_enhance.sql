-- P1.3 岗位管理增强（item4）：岗位层级 + 一岗多人/一人多岗关联 + 岗位权限绑定。
-- 类别/名称/职责字段 org_position 已具备；此处补层级 parent_id、用户-岗位多对多、岗位-权限绑定。
ALTER TABLE org_position ADD COLUMN parent_id INTEGER;

-- 用户-岗位多对多：一岗多人（同 position 多 user）+ 一人多岗（同 user 多 position）。
CREATE TABLE IF NOT EXISTS user_position (
  user_id     INTEGER NOT NULL,
  position_id INTEGER NOT NULL,
  PRIMARY KEY (user_id, position_id)
);
CREATE INDEX IF NOT EXISTS idx_up_user ON user_position(user_id);
CREATE INDEX IF NOT EXISTS idx_up_pos  ON user_position(position_id);

-- 岗位-权限绑定：人员属该岗位即并入这些权限点（异动即时生效，见 perms_of_user 的 UNION）。
CREATE TABLE IF NOT EXISTS position_permission (
  position_id INTEGER      NOT NULL,
  perm_code   VARCHAR(191) NOT NULL,
  PRIMARY KEY (position_id, perm_code)
);
CREATE INDEX IF NOT EXISTS idx_pp_pos ON position_permission(position_id);
