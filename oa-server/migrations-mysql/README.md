# MySQL 版 Migration

由 `scripts/sqlite2mysql.py` 从 `oa-server/migrations/` 自动转换。

## 用法

```bash
# 重新生成（每次 SQLite migration 改动后跑）
./scripts/sqlite2mysql.py oa-server/migrations oa-server/migrations-mysql

# Rust 端切换（编辑 oa-server/crates/oa-infra/src/db.rs）：
# - sqlx::migrate!("../../migrations").run(&pool).await?;
# + sqlx::migrate!("../../migrations-mysql").run(&pool).await?;
```

## 转换规则

见 `scripts/sqlite2mysql.py` 顶部注释，或 `docs/MySQL切换指南.md §4`。

## ⚠️ 人工 review 清单

转换器已自动处理的 MySQL 不兼容点：

- ✅ `CREATE [UNIQUE] INDEX IF NOT EXISTS` → 去掉 `IF NOT EXISTS`（MySQL 索引不支持；迁移只跑一次，去掉安全）
- ✅ 被索引 / inline-UNIQUE 的 TEXT 列 → `VARCHAR(191)`（MySQL 不允许无长度 TEXT 做 key；全局扫描列名转换）

转换器是文本替换，以下场景仍需手动验证：

- 复合表达式中的 datetime/strftime 嵌套（罕见）
- `||` 字符串拼接（如使用，改 CONCAT）
- `DEFAULT (CURRENT_TIMESTAMP)`（含 TEXT/VARCHAR 列）需 MySQL **8.0.13+**
- 索引 DESC 关键字（MySQL 8.0+ 支持，5.7 不支持）
- 金额/天数 `REAL`（= DOUBLE）精度敏感处宜手动改 `DECIMAL`
- 运行时 SQL 的 SQLite 方言（如 `datetime('now','localtime','+30 minutes')`）不在迁移文件内，
  需在 Rust 代码层另行适配（见 `docs/MySQL切换指南.md`）

## 文件列表

14 个文件（与 SQLite 版一一对应）：
- 000000 init
- 000200 system_module（sys_user / sys_user_role / sys_log_op）
- 000300 org_module（org_company / org_dept / org_position / org_role）
- 000400 permission（org_permission / org_role_permission）
- 000500 flow_module（flow_form_schema / flow_definition_draft / flow_delegate / flow_outbox）
- 000600 flow_event_log
- 000700-000900 biz_leave / biz_expense / biz_overtime
- 001000 biz_generic
- 001100 perf_indexes
- 001200 flow_form_seed（11 条预置流程表单 schema）
- 001300 login_log_lock（sys_log_login + sys_user.locked_until）
- 001400 biz_specialized（8 条流程 typed 专用回写表）
