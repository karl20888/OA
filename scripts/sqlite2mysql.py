#!/usr/bin/env python3
"""
SQLite → MySQL migration 批量转换器（W11 上线前）

用法：
  ./scripts/sqlite2mysql.py oa-server/migrations oa-server/migrations-mysql

转换规则（覆盖项目实际用到的 SQLite 方言）：
  - INTEGER PRIMARY KEY AUTOINCREMENT → BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY
  - datetime('now','localtime')       → CURRENT_TIMESTAMP
  - strftime('%Y-%m', x)              → DATE_FORMAT(x, '%Y-%m')
  - json_extract(...)                 → JSON_EXTRACT(...)
  - INSERT OR IGNORE INTO             → INSERT IGNORE INTO
  - INSERT OR REPLACE INTO            → REPLACE INTO
  - CREATE [UNIQUE] INDEX IF NOT EXISTS → 去掉 IF NOT EXISTS（MySQL 索引不支持，建表的 IF NOT EXISTS 保留）
  - 金额/精度列 REAL 保持 REAL（Bug E 修复：撤回 ②-C 的 REAL→DECIMAL）
        MySQL 的 REAL 即 DOUBLE（8 字节浮点），sqlx-mysql 能直接 decode 成 f64；
        而 DECIMAL 不能直接 decode 成 f64，会导致钱/工时读接口 500。两库都用 REAL → f64
        结构体在 SQLite/MySQL 均成立，且不引 rust_decimal。
        若后续需要 exact-decimal 精度，应改列类型为 DECIMAL 并在 Rust 侧引 rust_decimal，
        作为独立后续项处理（见报告）。
  - 被索引 / inline-UNIQUE 的 TEXT 列  → VARCHAR(191)
        MySQL 不允许无长度的 TEXT/BLOB 做 key（"used in key specification without a key length"）。
        本脚本全局扫描所有迁移里出现在索引列表 / 联合主键 / inline UNIQUE 的列名，
        把它们的 `col TEXT` 列定义改为 `col VARCHAR(191)`（191 = utf8mb4 下安全的索引前缀长度）。
        注意是全局收集：因为 perf_indexes 等迁移的 CREATE INDEX 与建表分处不同文件。
  - TEXT/BLOB/JSON 列的字面 DEFAULT  → 表达式默认值 DEFAULT (...)（错误 1101 修复）
        MySQL 不允许 BLOB/TEXT/GEOMETRY/JSON 列有字面默认值（SQLite 允许）。
        8.0.13+ 支持「表达式默认值」：把仍为 TEXT 系列的 `DEFAULT '{}'` 包成 `DEFAULT ('{}')`。
        已是括号形式（如 DEFAULT (CURRENT_TIMESTAMP)）不受影响；须在 key-TEXT→VARCHAR 之后执行，
        被转 VARCHAR 的列（VARCHAR 字面 DEFAULT 合法）不会被加括号。
  - 每个 CREATE TABLE 末尾补 `ENGINE=InnoDB DEFAULT CHARSET=utf8mb4`（②-C 增强）

注意：
  - 仅做文本/正则替换；复杂 SQL（CTE、窗口）原样保留，MySQL 8.0+ 兼容
  - 运行时 SQL 里的 SQLite 方言（如 datetime('now','localtime','+30 minutes')）不在迁移文件内，
    切 MySQL 时已在 Rust 代码层用 oa_infra::dialect 片段处理（见 crates/oa-infra/src/dialect.rs）
  - 转换后仍建议人工 review；DEFAULT (CURRENT_TIMESTAMP) 需 MySQL 8.0.13+，DESC 索引需 8.0+，
    无 down 迁移不可回滚，带显式 id 的 seed 仅可执行一次
"""
import re
import sys
from pathlib import Path

RULES = [
    # 主键自增
    (r'INTEGER\s+PRIMARY\s+KEY\s+AUTOINCREMENT',
     'BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY'),
    # 时间默认值
    (r"datetime\(\s*'now'\s*,\s*'localtime'\s*\)",
     'CURRENT_TIMESTAMP'),
    # 时间格式化
    (r"strftime\(\s*'([^']+)'\s*,\s*([^)]+?)\)",
     r"DATE_FORMAT(\2, '\1')"),
    # JSON 提取（MySQL 内置同名，风格统一大写）
    (r'json_extract\b', 'JSON_EXTRACT'),
    # INSERT OR IGNORE / REPLACE
    (r'INSERT\s+OR\s+IGNORE\s+INTO', 'INSERT IGNORE INTO'),
    (r'INSERT\s+OR\s+REPLACE\s+INTO', 'REPLACE INTO'),
    # CREATE INDEX 去掉 IF NOT EXISTS（保留 CREATE TABLE 的）
    (r'CREATE\s+(UNIQUE\s+)?INDEX\s+IF\s+NOT\s+EXISTS', r'CREATE \1INDEX'),
]

TRAILER = """

-- MySQL 表字符集统一（建表后追加）
-- 在生产 import 时，若未默认 utf8mb4，请加：
--   ALTER DATABASE oa_main CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci;
"""

# Bug E 修复：撤回 ②-C 的 REAL → DECIMAL 映射。REAL 列在 MySQL 保持 REAL(=DOUBLE)，
# 让 sqlx-mysql 能直接 decode 成 f64（DECIMAL 不可直接 decode f64 → 钱/工时读接口 500）。
# 映射表清空 + fallback=REAL，等于「不改 REAL」；保留结构以便将来若要 exact-decimal 时复用。
REAL_DECIMAL_MAP: dict = {}
REAL_DECIMAL_FALLBACK = "REAL"

ENGINE_SUFFIX = " ENGINE=InnoDB DEFAULT CHARSET=utf8mb4"

# 解析 CREATE [UNIQUE] INDEX ... ON tbl(col1, col2 DESC, ...) 的列清单
_INDEX_RE = re.compile(
    r'CREATE\s+(?:UNIQUE\s+)?INDEX[^(]*\(([^)]+)\)', re.IGNORECASE)
# 行内 UNIQUE 的 TEXT 列： "  col   TEXT   NOT NULL UNIQUE,"
_INLINE_UNIQUE_TEXT_RE = re.compile(
    r'(?im)^\s*(\w+)\s+TEXT\b[^,\n]*\bUNIQUE\b')
# 表级 PRIMARY KEY(col, ...) / UNIQUE(col, ...)
_TABLE_KEY_RE = re.compile(
    r'(?:PRIMARY\s+KEY|UNIQUE)\s*\(([^)]+)\)', re.IGNORECASE)


def _split_cols(collist: str):
    """把 'a, b DESC, c ASC' 拆成 ['a','b','c']。"""
    cols = []
    for part in collist.split(','):
        name = part.strip().split()[0] if part.strip() else ''
        name = name.strip('`"[]')
        if name:
            cols.append(name)
    return cols


def collect_key_columns(texts) -> set:
    """全局扫描所有迁移文本，收集所有出现在索引/联合键/inline-UNIQUE 的列名。"""
    cols = set()
    for t in texts:
        for m in _INDEX_RE.finditer(t):
            cols.update(_split_cols(m.group(1)))
        for m in _INLINE_UNIQUE_TEXT_RE.finditer(t):
            cols.add(m.group(1))
        for m in _TABLE_KEY_RE.finditer(t):
            cols.update(_split_cols(m.group(1)))
    return cols


def convert(text: str, key_cols: set, unmapped_real: set) -> str:
    out = text
    for pat, rep in RULES:
        out = re.sub(pat, rep, out, flags=re.IGNORECASE)

    # Bug E：REAL 列映射（默认空表→保持 REAL）。仅匹配“列声明”形态 `<col> REAL`。
    # 命中映射表才改类型；未命中且 fallback 非 REAL 才记 unmapped 提示（保持 REAL 时不噪声）。
    def repl_real(m):
        col = m.group(1)
        target = REAL_DECIMAL_MAP.get(col.lower())
        if target is None:
            target = REAL_DECIMAL_FALLBACK
            if target.upper() != "REAL":
                unmapped_real.add(col.lower())
        return f"{m.group(1)} {target}"

    out = re.sub(r'\b([a-zA-Z_][a-zA-Z0-9_]*)\s+REAL\b', repl_real, out)

    # 被作为 key 的 TEXT 列 → VARCHAR(191)，仅匹配行首的列定义，避免误伤注释/表名
    for col in sorted(key_cols):
        out = re.sub(rf'(?m)^(\s*){re.escape(col)}(\s+)TEXT\b',
                     rf'\g<1>{col}\g<2>VARCHAR(191)', out)

    # 错误 1101 修复：MySQL 不允许 TEXT/BLOB/JSON 列有字面 DEFAULT；8.0.13+ 需表达式默认值。
    # 把仍为 TEXT 系列的非括号字面 DEFAULT 包成 DEFAULT (...)。须在 key-TEXT→VARCHAR 之后，
    # 这样被转 VARCHAR 的列（VARCHAR 字面 DEFAULT 合法）不会被加括号；已是 DEFAULT (...) 的不动。
    out = re.sub(
        r'((?:TINYTEXT|MEDIUMTEXT|LONGTEXT|TEXT|BLOB|JSON)\b[^,\n]*?)'
        r'\bDEFAULT\s+(\'[^\']*\'|"[^"]*"|\d+(?:\.\d+)?)',
        lambda m: f"{m.group(1)}DEFAULT ({m.group(2)})", out, flags=re.IGNORECASE)

    # ②-C：每个 CREATE TABLE 末尾补 ENGINE/CHARSET（仅含 CREATE TABLE 的语句块、尚未带 ENGINE 时）
    def add_engine(m):
        stmt = m.group(0)
        if re.search(r'CREATE\s+TABLE', stmt, re.IGNORECASE) and 'ENGINE=' not in stmt:
            return re.sub(r'\)\s*;\s*$', f'){ENGINE_SUFFIX};', stmt)
        return stmt

    out = re.sub(r'CREATE\s+TABLE[\s\S]*?\)\s*;', add_engine, out, flags=re.IGNORECASE)
    return out


def main():
    if len(sys.argv) != 3:
        print(__doc__, file=sys.stderr)
        sys.exit(2)
    src = Path(sys.argv[1])
    dst = Path(sys.argv[2])
    dst.mkdir(parents=True, exist_ok=True)

    files = sorted(src.glob("*.sql"))
    if not files:
        print(f"{src} 下未找到 .sql 文件", file=sys.stderr)
        sys.exit(1)

    originals = {f: f.read_text(encoding='utf-8') for f in files}
    key_cols = collect_key_columns(originals.values())
    unmapped_real = set()

    for f in files:
        converted = convert(originals[f], key_cols, unmapped_real)
        header = f"-- 由 sqlite2mysql.py 从 {f.name} 自动转换 ─ 上线前请人工 review\n"
        (dst / f.name).write_text(header + converted + TRAILER, encoding='utf-8')
        print(f"✓ {f.name}")

    print(f"\n✅ 共转换 {len(files)} 个文件 → {dst}/")
    print(f"   被转为 VARCHAR(191) 的 key 列（{len(key_cols)} 个）：{', '.join(sorted(key_cols))}")
    if unmapped_real:
        print(f"   ⚠️  以下 REAL 列未在 REAL_DECIMAL_MAP 命中，已回退 {REAL_DECIMAL_FALLBACK}："
              f"{sorted(unmapped_real)} —— 如需不同精度请补充映射表后重跑。")
    print("   💡 DEFAULT (CURRENT_TIMESTAMP) 需 MySQL 8.0.13+；DESC 索引需 8.0+；"
          "无 down 迁移不可回滚；带显式 id 的 seed 仅可执行一次。")


if __name__ == '__main__':
    main()
