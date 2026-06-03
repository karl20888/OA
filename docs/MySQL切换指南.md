# 🗄️ 天行 OA · SQLite → MySQL 切换指南（W11）

> 骨架阶段用 SQLite（零依赖，单文件备份）；上线前必须切 MySQL 8.0。本文档列完整迁移路径。
>
> **现状**：已落地为 **cargo feature 双轨**（`--features mysql` 编译切换，**无需改源码**）；**真机 MySQL 8.0 端到端 smoke 已 245/245 通过**。生产部署只剩实例就位 + 连接串注入。

## 0. 前置

- MySQL 8.0+（推荐 8.0.34 LTS）
- 字符集：utf8mb4 + utf8mb4_unicode_ci
- 时区：Asia/Shanghai
- 已生成 MySQL 版 migration：`oa-server/migrations-mysql/`（由 `scripts/sqlite2mysql.py` 自动转换）

## 1. 准备数据库

```sql
CREATE DATABASE oa_main
  CHARACTER SET utf8mb4
  COLLATE utf8mb4_unicode_ci;

CREATE USER 'oa'@'%' IDENTIFIED BY 'oa-prod-pwd-please-change';
GRANT ALL PRIVILEGES ON oa_main.* TO 'oa'@'%';
FLUSH PRIVILEGES;
```

## 2. 改 Rust 主体（feature 双轨，**无需改源码**）

> 已落地为 **cargo feature 双轨**：`oa-infra/src/db.rs` 用 `#[cfg(feature = "mysql")]` / `#[cfg(not(feature = "mysql"))]` 分了两套 `backend`（各自的 `DbPool`/`init_pool`/`migrate` 与迁移目录）。切 MySQL 只需换编译 feature + 配连接串，**不再手改 db.rs 或 Cargo.toml**。

### 2.1 编译切换

```bash
cd oa-server
# 默认（SQLite）：cargo build --bin oa-server
# 切 MySQL：
cargo build --no-default-features --features mysql --bin oa-server
```

- `oa-infra/Cargo.toml` 默认 `default = ["sqlite"]`；`--features mysql` 时 db.rs 走 MySQL 分支（`MySqlPool` + `migrate!("../../migrations-mysql")`）。
- 判据是 `feature = "mysql"`（有 mysql 就走 mysql），故 `--no-default-features` 是为了不让 sibling crate 的默认 sqlite 干扰（实测加不加都走 mysql 分支，但保持 `--no-default-features --features mysql` 最干净）。

### 2.2 配置（经环境变量注入，推荐）

```bash
export OA__DATABASE__URL="mysql://oa:oa-prod-pwd@mysql.tianxing-oa.svc:3306/oa_main"
# 注意：OA 之后是两个下划线，分层分隔符也是两个下划线
```

或改 `oa-server/config/default.toml`：
```toml
[database]
url             = "mysql://oa:oa-prod-pwd@mysql.tianxing-oa.svc:3306/oa_main"
max_connections = 50
min_connections = 5
```

### 2.3 处理类型差异（如有编译错）

- `sqlx::query_as::<_, (i64,)>` → MySQL 返回 `(u64,)` 时改 `(i64,)` 强转（多数情况无需改）
- `RETURNING id`：MySQL 8.0+ 支持；本项目用 `insert_returning_id!` 宏按方言分支处理
- 老 `sqlx::query_scalar<_, i64>` 通常 OK

## 3. 改 Java 流程服务

### 3.1 pom.xml

```xml
<!-- 替换 H2 → MySQL Connector/J -->
<dependency>
  <groupId>com.mysql</groupId>
  <artifactId>mysql-connector-j</artifactId>
  <version>8.3.0</version>
</dependency>
```

### 3.2 application.yml

```yaml
spring:
  datasource:
    url:       jdbc:mysql://mysql.tianxing-oa.svc:3306/oa_flow?useSSL=false&characterEncoding=utf8mb4&serverTimezone=Asia/Shanghai
    username:  oa
    password:  ${MYSQL_PASSWORD}
    driver-class-name: com.mysql.cj.jdbc.Driver
    hikari:
      maximum-pool-size: 50
      minimum-idle:      5
      connection-timeout: 3000

flowable:
  database-schema-update: validate   # 上线后改 validate；首次部署用 true 让 Flowable 建 ACT_*
  history-level: full
```

### 3.3 Flowable schema 初始化

首次上线前在 MySQL `oa_flow` 库：
1. 启动服务时设 `database-schema-update: true`，让 Flowable 自动建 ACT_* 26 张表
2. 跑通 smoke 后改回 `validate`（防止运行期 schema 漂移）

## 4. SQL 语法对照（`scripts/sqlite2mysql.py` 自动转换器现状）

> 转换器是**纯正则文本替换**（不解析 SQL），生成后须人工 review。当前已实现的规则：

| SQLite | MySQL 8.0+ | 自动转换 |
|---|---|---|
| `INTEGER PRIMARY KEY AUTOINCREMENT` | `BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY` | ✅ |
| 作索引/主键的 `TEXT` 键列 | `VARCHAR(191)` | ✅ 全局收集 key 列后替换 |
| 非键 `TEXT` | `TEXT`（保留） | ⚠️ 大字段保留，按需手调 |
| `datetime('now','localtime')` | `CURRENT_TIMESTAMP` | ✅ |
| `strftime('%Y-%m', x)` | `DATE_FORMAT(x, '%Y-%m')` | ✅ |
| `json_extract(payload, '$.field')` | `JSON_EXTRACT(payload, '$.field')` | ✅ |
| `INSERT OR IGNORE INTO` | `INSERT IGNORE INTO` | ✅ |
| `INSERT OR REPLACE INTO` | `REPLACE INTO` | ✅ |
| `CREATE INDEX ... IF NOT EXISTS` | 去掉 `IF NOT EXISTS`（MySQL 不支持） | ✅ |
| `REAL`（金额/工时） | 保留 `REAL`（MySQL 即 `DOUBLE`，sqlx 可 decode 成 f64） | ✅ 刻意保留（改 DECIMAL 会致 f64 decode 500，见脚本 Bug E 注释）|
| 每个 `CREATE TABLE` 尾 | 自动补 `ENGINE=InnoDB DEFAULT CHARSET=utf8mb4` | ✅ 已自动追加 |
| `||` 拼接 | `CONCAT(...)` | ⚠️ 手动改（项目中仅 admin_stats 用到一处） |

## 5. 切换演练步骤（建议在 staging 跑）

```bash
# 1. 起 MySQL 容器
docker run -d --name oa-mysql -p 3306:3306 \
  -e MYSQL_ROOT_PASSWORD=rootpwd \
  -e MYSQL_DATABASE=oa_main \
  -e MYSQL_USER=oa \
  -e MYSQL_PASSWORD=oapwd \
  mysql:8.0

# 2. 编译 MySQL feature（无需改源码）
cd oa-server
cargo build --no-default-features --features mysql --release

# 3. 配连接串（环境变量，注意 OA 之后两个下划线）
export OA__DATABASE__URL="mysql://oa:oapwd@127.0.0.1:3306/oa_main"
./target/release/oa-server

# 4. 验证 readyz
curl http://127.0.0.1:8080/api/v1/readyz
# 应返回 db.status=ok + latencyMs

# 5. 跑 smoke
./scripts/oa-dev.sh smoke
# 期望 245 项全过（真机 MySQL 8.0 已端到端验证 245/245；Java 端仍是 H2，独立切）
```

## 6. 数据迁移（如有存量 SQLite 数据）

```bash
# SQLite 导出
sqlite3 oa-server/data/oa-dev.sqlite '.dump' > oa-dump.sql

# 手工清洗：删除 PRAGMA / BEGIN/COMMIT TRANSACTION / 表 CREATE 行（已在 mysql migration）
grep -v "^PRAGMA\|^BEGIN\|^COMMIT\|^CREATE" oa-dump.sql > oa-data.sql

# 导入 MySQL
mysql -h 127.0.0.1 -uoa -poapwd oa_main < oa-data.sql
```

## 7. 回滚预案

- 保留 SQLite 文件备份 30 天
- Rust feature flag 切回：默认 `cargo build`（即 `sqlite`）重新构建即可（无需改源码）
- 数据回写：如生产产生新数据，导出 MySQL 后通过 INSERT 倒灌 SQLite（不推荐）

## 8. 上线 checklist

- [ ] MySQL 8.0 部署 + 备份脚本（mysqldump 每天 + 异地）
- [ ] 慢查询日志开（long_query_time=0.5）
- [x] sqlx 编译通过 + smoke 245/0（真机 MySQL 8.0 已验证 245/245）
- [ ] Flowable ACT_* 26 张表全建好
- [ ] 索引性能符合预期（参考 migration 001100）
- [ ] readyz db.latencyMs < 100ms
- [ ] 回滚预案 dry-run 通过
