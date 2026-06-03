---
name: create-migration
description: >-
  为 oa-server 同步生成一对等价的数据库迁移（SQLite + MySQL）并校验一致性。何时用：用户要"加一张表/加字段/加索引/加种子数据"、要"写迁移 / create migration / add migration / new migration / DDL / schema change"、或明确说"两边都要改 / SQLite 和 MySQL 都更新 / 同步双库迁移"时使用。本技能专治"改了 migrations/ 却忘了 migrations-mysql/"的双库脱节问题，确保两套迁移一一对应。仅限手动调用（有写文件副作用）。
disable-model-invocation: true
allowed-tools: Read, Write, Bash
---

# create-migration —— oa-server 双库迁移同步生成器

本项目用 **双目录、双方言** 维护数据库迁移：一份给开发期的 SQLite，一份给上线用的 MySQL，二者必须**文件名一一对应、语义等价**。本技能负责为一次 schema 变更同时产出两份迁移并自动校验，杜绝"改一边忘一边"。

本次迁移意图（由调用方提供）：

> $ARGUMENTS

如果上面为空，先向用户问清楚：这次要做什么（建表 / 加列 / 加索引 / 种子数据），涉及哪些表、字段、类型、约束。**意图不明不要动手写文件。**

---

## 0. 关键事实（动手前必须记牢）

- **SQLite 迁移目录**：`oa-server/migrations/`
- **MySQL 迁移目录**：`oa-server/migrations-mysql/`（注意此目录里有一个 `README.md`，**它不是迁移文件**，sqlx 只扫 `*.sql`，但人工打包时别误当迁移执行）
- **转换脚本**：`scripts/sqlite2mysql.py`（在**仓库根** `scripts/` 下，不是 `oa-server/scripts/`）
- **迁移执行点**：`oa-server/crates/oa-infra/src/db.rs` 第 24 行，`sqlx::migrate!("../../migrations").run(pool).await?;` —— 用的是**编译期内嵌宏**，不是命令行 `sqlx migrate`；当前只指向 SQLite 目录。
- **sqlx 依赖**：`oa-server/Cargo.toml` 第 47 行，只启用了 `sqlite` feature，**没有 `mysql` feature**。所以 MySQL 那份迁移目前仅供"上线前转换 + 人工 review"，运行期并不会被 sqlx 按 MySQL 方言执行。切真正跑 MySQL 需另改宏路径、池类型、feature 三处——这不在本技能职责内，别顺手改。
- **没有 down 迁移**，不可回滚；迁移只能前向。幂等性靠 `CREATE TABLE/INDEX IF NOT EXISTS` 和 `INSERT OR IGNORE` 兜底。

---

## 1. 命名规则（务必照抄现有风格）

格式：`<14位编号>_<蛇形描述>.sql`，例如 `20260527001100_perf_indexes.sql`。

- 前 8 位是日期段，现存全部文件都用 `20260527`；后 6 位是**手工编号**，按模块递增步进（`000000 → 000200 → 000300 → … → 001100`，首跳 +200、其后每次 +100），**不是真实时分秒**。
- 新迁移取**当前最大编号 + 100**作为后 6 位，日期段沿用 `20260527`（与现有保持一致，除非用户另有约定）。
- 描述用蛇形小写英文，简短表意，如 `add_user_avatar`、`biz_contract`。
- 扩展名统一 `.sql`。
- **两个目录文件名必须完全相同**（连后缀都一样）。

先用命令确认当前最大编号，再据此命名：

```bash
ls -1 /home/karl/Working/TianXing/OA/oa-server/migrations/ | sort | tail -1
```

假设现有最大是 `20260527001100_perf_indexes.sql`，则新文件应为 `20260527001200_<你的描述>.sql`。

---

## 2. 编写 SQLite 迁移（先写这一份）

在 `oa-server/migrations/` 下用第 1 步确定的文件名新建文件，**只写 up（无 down）**，并严格遵循下表的项目方言习惯。动手前可先 `Read` 一份相近的现有迁移（如 `20260527000200_system_module.sql`、`20260527000300_org_module.sql`）照着风格写——格式、缩进、注释都对齐。

幂等性：建表用 `CREATE TABLE IF NOT EXISTS`，建索引用 `CREATE INDEX IF NOT EXISTS`，种子数据优先 `INSERT OR IGNORE`（现有迁移中 `000500_flow_module` 即用此写法）。`INSERT OR REPLACE` 脚本也支持转换（见第 3 节），但现有迁移并未用到，若需"存在即覆盖"语义可用、否则首选 `INSERT OR IGNORE`。

> 注意：`000400_permission` 这类**带显式 `id` 值的 seed `INSERT INTO`（非 IGNORE）**重复执行会主键冲突，它依赖"迁移只跑一次"的语义；你写新种子数据时尽量用 `INSERT OR IGNORE` 避免这个坑。

---

## 3. 两种方言的等价写法（核心差异表）

下表是 `scripts/sqlite2mysql.py` 实际会做的转换 + 文件实测结论。**你写 SQLite 那份时按左列写**，脚本会据此自动生成 MySQL 那份。心里要清楚右列长什么样，才能在第 5 步看懂校验差异、并判断是否需要人工补救。

| 维度 | SQLite 写法（你写这个） | MySQL 自动转换结果 | 备注 |
|---|---|---|---|
| **自增主键** | `id INTEGER PRIMARY KEY AUTOINCREMENT` | `id BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY` | 脚本正则替换 |
| **时间戳默认值** | `TEXT NOT NULL DEFAULT (datetime('now','localtime'))` | `TEXT NOT NULL DEFAULT (CURRENT_TIMESTAMP)` | 只替换 `datetime('now','localtime')`，外层括号保留 |
| **时间列类型** | 绝大多数用 `TEXT`（存 ISO8601 字符串）；仅 `000000_init` 用 `DATETIME` | 列类型**原样不变** | MySQL 里 `TEXT DEFAULT (表达式)` 需 8.0.13+，是潜在坑（见第 4 节） |
| **JSON 列** | 没有真 JSON 类型，一律 `TEXT`（如 `schema_json TEXT`、`payload TEXT -- JSON`） | 原样 `TEXT` | JSON 仅作字符串存储；若用到 `json_extract` 会被转成 `JSON_EXTRACT`（现有迁移没用到） |
| **布尔** | 无 BOOLEAN，一律 `INTEGER NOT NULL DEFAULT 0/1`（如 `is_admin`、`is_active`、`visible`） | 原样 `INTEGER` | 两库都用整数 0/1，无差异 |
| **文本** | `TEXT`（不带长度） | 原样 `TEXT` | 建议人工改 `VARCHAR(N)` 提性能，脚本不自动做 |
| **浮点/金额** | `REAL`（如 `amount REAL`、`days REAL`、`hours REAL`） | 原样 `REAL` | 精度敏感建议人工改 `DECIMAL`，脚本不动 |
| **冲突插入** | `INSERT OR IGNORE INTO`（现有迁移在用）/ `INSERT OR REPLACE INTO`（脚本支持，现有迁移未用到） | `INSERT IGNORE INTO` / `REPLACE INTO` | 脚本正则替换 |
| **降序索引** | `... ON t(col DESC)` | 原样保留 | 仅 MySQL 8.0+ 支持，5.7 会失败 |
| **月份格式化** | `strftime('%Y-%m', x)` | `DATE_FORMAT(x, '%Y-%m')` | 现有迁移未用到，脚本有规则 |
| **字符集** | 无 | 文件尾自动追加 utf8mb4 提示**注释**（不注入 CREATE TABLE） | 建表本身不带 `ENGINE=InnoDB`/`CHARSET`，需人工处理 |

**口诀**：自增、时间默认值、冲突插入这三类脚本会自动改对；类型（TEXT 长度、REAL→DECIMAL、TEXT 时间列）、字符集、DESC 索引版本兼容这些脚本不管，要靠人工 review。

---

## 4. 自动转换的已知坑（生成 MySQL 后逐条对照）

`sqlite2mysql.py` 是**纯正则文本替换、不解析 SQL**，以下情况它管不了，必须人工核对你这次写的迁移是否踩中：

1. **复杂表达式透传**：CTE、窗口函数、嵌套 `datetime`/`strftime` 会原样保留，可能不符合 MySQL 语法。
2. **`TEXT` 列的时间默认值**：MySQL 中 BLOB/TEXT 默认值须是表达式默认（8.0.13+），且全表时间列是 `TEXT` 而非 `DATETIME`，与 MySQL 习惯不符，上线前需核对版本兼容性。
3. **建表缺字符集**：脚本只在文件尾加注释，CREATE TABLE 不带 `ENGINE=InnoDB DEFAULT CHARSET=utf8mb4`，需人工补，或 `ALTER DATABASE oa_main CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci`。
4. **`TEXT` 无长度做索引**：MySQL 下对 `TEXT` 列做唯一/普通索引（如 `username TEXT NOT NULL UNIQUE`）可能报错或性能差，建议改 `VARCHAR(N)`。
5. **`DESC` 索引仅 8.0+**：如目标 MySQL 是 5.7，降序索引会失败。
6. **金额/天数 `REAL`**：精度敏感字段（`amount`/`days`/`hours`）宜人工改 `DECIMAL`。

如果你这次的迁移踩中以上任意一条，**在 MySQL 那份文件里人工补救对应写法**（在脚本生成结果上手改即可），并在第 6 步报告里列出。

---

## 5. 生成 MySQL 迁移 + 跑校验

**先确认 SQLite 那份已写好并存盘**，然后用项目脚本批量转换覆盖整个 MySQL 目录：

```bash
cd /home/karl/Working/TianXing/OA && ./scripts/sqlite2mysql.py oa-server/migrations oa-server/migrations-mysql
```

> 脚本会逐文件重写整个 `migrations-mysql/`（只读 `migrations/*.sql` 作为源，不会动 README.md），每个文件加头注释 `-- 由 sqlite2mysql.py 从 <name> 自动转换 ─ 上线前请人工 review`，并在尾部追加 utf8mb4 提示块。**每次改 SQLite 迁移后都要重跑覆盖。**

转换后执行**一致性校验**（核心：两目录的 `.sql` 文件名必须一一对应；MySQL 目录允许且仅允许多出一个 README.md）：

```bash
# 校验 1：两目录 .sql 文件名是否一一对应（应无任何输出）
diff <(ls -1 /home/karl/Working/TianXing/OA/oa-server/migrations/*.sql | xargs -n1 basename | sort) \
     <(ls -1 /home/karl/Working/TianXing/OA/oa-server/migrations-mysql/*.sql | xargs -n1 basename | sort) \
  && echo "OK: 两目录 .sql 文件名完全一致" || echo "FAIL: 文件名不一致，见上方 diff"

# 校验 2：新迁移在 MySQL 那份里是否还残留 SQLite-only 语法（应无输出）
grep -nE "AUTOINCREMENT|datetime\('now'|INSERT OR (IGNORE|REPLACE)" \
  /home/karl/Working/TianXing/OA/oa-server/migrations-mysql/<新文件名>.sql \
  && echo "WARN: MySQL 迁移仍含未转换的 SQLite 语法，请检查" \
  || echo "OK: 无残留 SQLite-only 语法"

# 校验 3：SQLite 迁移宏路径能编译通过（编译期校验迁移，慢，可选）
cd /home/karl/Working/TianXing/OA/oa-server && cargo check -p oa-infra
```

把 `<新文件名>` 替换成第 1 步定的实际名字。校验 1 是硬指标，必须 OK；校验 2 若 WARN 说明脚本规则没覆盖你的写法，回到第 4 节人工补救；校验 3 用于确认 SQLite 迁移本身能被 `sqlx::migrate!` 宏接受。

---

## 6. 报告（结束前必做）

向用户汇报，至少包含：

1. **新生成的两个文件**（绝对路径）：`oa-server/migrations/<名字>.sql` 与 `oa-server/migrations-mysql/<名字>.sql`，以及取的编号、依据的当前最大编号。
2. **校验结果**：校验 1/2/3 各自 OK 还是 FAIL/WARN，FAIL 贴出 diff。
3. **不一致与人工补救项**：第 4 节哪些坑命中了、在 MySQL 文件里手动改了什么（如补 `VARCHAR`、`DECIMAL`、`ENGINE/CHARSET`、时间列方言）；若什么都没命中也要明说"无需人工补救"。
4. **遗留提醒**（如适用）：本迁移不可回滚（无 down）；MySQL 那份当前不被运行期 sqlx 执行（缺 mysql feature），仅供上线前转换/review。

**绝不允许只改 SQLite 那一份就收工**——那正是本技能要消灭的问题。
