//! 运行期 SQL 方言适配:SQLite(默认) / MySQL 双轨。
//!
//! 这里集中提供按 cfg 切换的 **SQL 片段常量/函数**,业务侧用 `format!` 把它们拼进
//! SQL 文本里。这样做的两个关键好处:
//! 1. **不动 bind 列表/顺序**——只改 SQL 文本,杜绝位置绑定错位 bug;
//! 2. **SQLite 分支生成的文本与历史逐字一致**——sqlite 行为可证不变,smoke 不破。
//!
//! cfg 谓词与 `db.rs` 保持一致:只要开启 `mysql` 即走 MySQL(mysql 优先);
//! 未开启 `mysql` 才走 SQLite。这样可避免 sibling crate 的 `default=["sqlite"]`
//! 经 cargo 特性合一污染 mysql 构建(见 `db.rs` 内注释)。
//!
//! 取自增主键 id 的 `insert_returning_id!` 宏放在 crate 根(`#[macro_export]`),见 `lib.rs`。

// ───────────────────────── MySQL 分支 ─────────────────────────
#[cfg(feature = "mysql")]
mod inner {
    /// 当前本地时间(等价 SQLite `datetime('now','localtime')`)。
    pub const NOW: &str = "NOW()";
    /// 当前日期(等价 SQLite `date('now','localtime')`)。
    pub const TODAY: &str = "CURDATE()";

    /// `NOW() ± N 分钟`,等价 SQLite `datetime('now','localtime','±N minutes')`。
    pub fn now_minutes(delta_min: i64) -> String {
        if delta_min >= 0 {
            format!("DATE_ADD(NOW(), INTERVAL {delta_min} MINUTE)")
        } else {
            format!("DATE_SUB(NOW(), INTERVAL {} MINUTE)", -delta_min)
        }
    }

    /// `NOW() ± N 天`,等价 SQLite `datetime('now','localtime','±N days')`。
    pub fn now_days(delta_day: i64) -> String {
        if delta_day >= 0 {
            format!("DATE_ADD(NOW(), INTERVAL {delta_day} DAY)")
        } else {
            format!("DATE_SUB(NOW(), INTERVAL {} DAY)", -delta_day)
        }
    }

    /// `CURDATE() ± N 天`,等价 SQLite `date('now','localtime','±N days')`。
    pub fn today_days(delta_day: i64) -> String {
        if delta_day >= 0 {
            format!("DATE_ADD(CURDATE(), INTERVAL {delta_day} DAY)")
        } else {
            format!("DATE_SUB(CURDATE(), INTERVAL {} DAY)", -delta_day)
        }
    }

    /// 取月份 `YYYY-MM`,等价 SQLite `strftime('%Y-%m', col)`。
    pub fn year_month(col: &str) -> String {
        format!("DATE_FORMAT({col}, '%Y-%m')")
    }

    /// 取 JSON 标量(返回未加引号的文本),等价 SQLite `json_extract(col, path)`。
    pub fn json_text(col: &str, path: &str) -> String {
        format!("JSON_UNQUOTE(JSON_EXTRACT({col}, '{path}'))")
    }

    /// 字符串拼接,等价 SQLite `a || b`。
    pub fn concat(a: &str, b: &str) -> String {
        format!("CONCAT({a}, {b})")
    }

    /// 从 `from`(1-based 起始位置表达式)截取到末尾的子串,
    /// 等价 SQLite `substr(col, <from>)`。MySQL 用 `SUBSTRING`。
    pub fn substr_from(col: &str, from: &str) -> String {
        format!("SUBSTRING({col}, {from})")
    }

    /// 忽略冲突的插入前缀,等价 SQLite `INSERT OR IGNORE INTO`。
    pub const INSERT_OR_IGNORE_INTO: &str = "INSERT IGNORE INTO";
}

// ──────────────────── SQLite 分支(默认/兜底)────────────────────
#[cfg(not(feature = "mysql"))]
mod inner {
    pub const NOW: &str = "datetime('now','localtime')";
    pub const TODAY: &str = "date('now','localtime')";

    pub fn now_minutes(delta_min: i64) -> String {
        let sign = if delta_min >= 0 { '+' } else { '-' };
        format!(
            "datetime('now','localtime','{sign}{} minutes')",
            delta_min.abs()
        )
    }

    pub fn now_days(delta_day: i64) -> String {
        let sign = if delta_day >= 0 { '+' } else { '-' };
        format!(
            "datetime('now','localtime','{sign}{} days')",
            delta_day.abs()
        )
    }

    pub fn today_days(delta_day: i64) -> String {
        let sign = if delta_day >= 0 { '+' } else { '-' };
        format!("date('now','localtime','{sign}{} days')", delta_day.abs())
    }

    pub fn year_month(col: &str) -> String {
        format!("strftime('%Y-%m', {col})")
    }

    pub fn json_text(col: &str, path: &str) -> String {
        format!("json_extract({col}, '{path}')")
    }

    pub fn concat(a: &str, b: &str) -> String {
        format!("{a} || {b}")
    }

    pub fn substr_from(col: &str, from: &str) -> String {
        format!("substr({col}, {from})")
    }

    pub const INSERT_OR_IGNORE_INTO: &str = "INSERT OR IGNORE INTO";
}

// 这些片段是面向下游 crate 的公共 API;oa-infra 自身不消费它们,
// 在 `-D warnings` 下 glob 再导出会被误报 unused,故显式放行。
#[allow(unused_imports)]
pub use inner::*;

#[cfg(test)]
mod tests {
    use super::*;

    // ── SQLite 分支下的常量值（默认 features，不开 mysql）────────────
    #[cfg(not(feature = "mysql"))]
    #[test]
    fn sqlite_now_constant() {
        assert_eq!(NOW, "datetime('now','localtime')");
    }

    #[cfg(not(feature = "mysql"))]
    #[test]
    fn sqlite_today_constant() {
        assert_eq!(TODAY, "date('now','localtime')");
    }

    // ── now_days：正/零/负 delta 生成正确 SQL 片段 ───────────────────
    #[cfg(not(feature = "mysql"))]
    #[test]
    fn sqlite_now_days_positive() {
        assert_eq!(now_days(90), "datetime('now','localtime','+90 days')");
    }

    #[cfg(not(feature = "mysql"))]
    #[test]
    fn sqlite_now_days_negative() {
        assert_eq!(now_days(-90), "datetime('now','localtime','-90 days')");
    }

    #[cfg(not(feature = "mysql"))]
    #[test]
    fn sqlite_now_days_zero() {
        assert_eq!(now_days(0), "datetime('now','localtime','+0 days')");
    }

    // ── today_days ────────────────────────────────────────────────────
    #[cfg(not(feature = "mysql"))]
    #[test]
    fn sqlite_today_days_positive() {
        assert_eq!(today_days(7), "date('now','localtime','+7 days')");
    }

    #[cfg(not(feature = "mysql"))]
    #[test]
    fn sqlite_today_days_negative() {
        assert_eq!(today_days(-30), "date('now','localtime','-30 days')");
    }

    // ── now_minutes ───────────────────────────────────────────────────
    #[cfg(not(feature = "mysql"))]
    #[test]
    fn sqlite_now_minutes_positive() {
        assert_eq!(now_minutes(15), "datetime('now','localtime','+15 minutes')");
    }

    #[cfg(not(feature = "mysql"))]
    #[test]
    fn sqlite_now_minutes_negative() {
        assert_eq!(now_minutes(-5), "datetime('now','localtime','-5 minutes')");
    }

    // ── year_month ────────────────────────────────────────────────────
    #[cfg(not(feature = "mysql"))]
    #[test]
    fn sqlite_year_month() {
        assert_eq!(year_month("created_at"), "strftime('%Y-%m', created_at)");
    }

    // ── concat ────────────────────────────────────────────────────────
    #[cfg(not(feature = "mysql"))]
    #[test]
    fn sqlite_concat() {
        assert_eq!(concat("a", "b"), "a || b");
    }

    // ── INSERT_OR_IGNORE_INTO ─────────────────────────────────────────
    #[cfg(not(feature = "mysql"))]
    #[test]
    fn sqlite_insert_or_ignore() {
        assert_eq!(INSERT_OR_IGNORE_INTO, "INSERT OR IGNORE INTO");
    }

    // ── MySQL 分支下（仅 --features mysql 时编译）────────────────────
    #[cfg(feature = "mysql")]
    #[test]
    fn mysql_now_constant() {
        assert_eq!(NOW, "NOW()");
    }

    #[cfg(feature = "mysql")]
    #[test]
    fn mysql_today_constant() {
        assert_eq!(TODAY, "CURDATE()");
    }

    #[cfg(feature = "mysql")]
    #[test]
    fn mysql_now_days_positive() {
        assert_eq!(now_days(90), "DATE_ADD(NOW(), INTERVAL 90 DAY)");
    }

    #[cfg(feature = "mysql")]
    #[test]
    fn mysql_now_days_negative() {
        assert_eq!(now_days(-90), "DATE_SUB(NOW(), INTERVAL 90 DAY)");
    }

    #[cfg(feature = "mysql")]
    #[test]
    fn mysql_today_days_positive() {
        assert_eq!(today_days(7), "DATE_ADD(CURDATE(), INTERVAL 7 DAY)");
    }

    #[cfg(feature = "mysql")]
    #[test]
    fn mysql_insert_or_ignore() {
        assert_eq!(INSERT_OR_IGNORE_INTO, "INSERT IGNORE INTO");
    }
}
