pub mod config;
pub mod db;
pub mod dialect;
pub mod notifier;
pub mod weather;

pub use config::{AppConfig, ChannelCreds, EsignConfig, NotifyConfig, StorageConfig};
pub use db::{init_pool, migrate, DbPool, DbTx};
pub use notifier::Notifier;
pub use weather::{WeatherClient, WeatherData};

/// 插入一行并取回新生成的自增主键 `id`,屏蔽 SQLite/MySQL 的方言差异。
///
/// - **SQLite**:在 base SQL 末尾追加 ` RETURNING id`,`fetch_one` 后取 `id` 列。
/// - **MySQL**(`RETURNING` 不支持):直接 `execute`,再用 `last_insert_id()` 取回。
///
/// 用法(base SQL **不要**带 `RETURNING`):
/// ```ignore
/// let id: i64 = oa_infra::insert_returning_id!(
///     pool,
///     "INSERT INTO t(a, b) VALUES (?, ?)",
///     a_val,
///     b_val,
/// )?;
/// ```
/// base SQL 既可是字符串字面量,也可是 `&format!(...)` 的结果(便于配合
/// `dialect::NOW` 等片段)。展开为 `async` 表达式(含 `.await`),返回
/// `Result<i64, sqlx::Error>`,调用方 `?` 即可。
#[macro_export]
macro_rules! insert_returning_id {
    ($pool:expr, $sql:expr $(, $bind:expr)* $(,)?) => {{
        async {
            #[cfg(feature = "mysql")]
            {
                let res = ::sqlx::query($sql)
                    $(.bind($bind))*
                    .execute($pool)
                    .await?;
                ::std::result::Result::<i64, ::sqlx::Error>::Ok(res.last_insert_id() as i64)
            }
            #[cfg(not(feature = "mysql"))]
            {
                let __sql = ::std::format!("{} RETURNING id", $sql);
                let __row = ::sqlx::query(&__sql)
                    $(.bind($bind))*
                    .fetch_one($pool)
                    .await?;
                let __id: i64 = ::sqlx::Row::get(&__row, "id");
                ::std::result::Result::<i64, ::sqlx::Error>::Ok(__id)
            }
        }
        .await
    }};
}

#[cfg(test)]
mod tests {
    #[test]
    fn config_struct_compiles() {
        // 占位测试，保证 crate 至少有一条测试用例。
        // 后续接入真实库连接的集成测试。
    }
}
