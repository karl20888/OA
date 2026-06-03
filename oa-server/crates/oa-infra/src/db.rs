//! 数据库连接池与迁移:SQLite / MySQL 双轨(由 cargo feature 切换)。
//!
//! - 默认(`default = ["sqlite"]`)走 SQLite,dev/smoke 跑在此分支。
//! - `--no-default-features --features mysql` 走 MySQL,连接池类型与迁移目录随之切换。
//! - 当两者同时开启(如 `cargo test --workspace --all-features`)时,cfg 仅判 `feature = "mysql"`
//!   (见下方说明),故实际选中 **MySQL 分支**。现有单元测试均不在运行期连库,
//!   因此 `cargo test --all-features` 仍全过(实测 EXIT 0);dev/生产从不以 --all-features 构建服务。
//!   注意:若将来新增"运行期连 SQLite 内存库"的测试,在 --all-features 下会落 MySQL 分支,
//!   届时需以显式 `--features` 区分,或改用 deps `default-features = false` 让 not(sqlite) 判据成立。
//!
//! 业务代码统一通过 `DbPool` 类型别名隔离后端差异;少量库内方言 SQL 另在各 crate
//! 用同一组 cfg 谓词分支处理(见 `crate::dialect` 与 `insert_returning_id!`)。

// ---- MySQL 分支(只要 mysql 开启即生效;mysql 优先)----
// 注意:工作区内多个成员 crate 声明 `default = ["sqlite"]`,以 `--features mysql`
// 编译二进制时,sibling crate 的默认 sqlite 仍会经 cargo 特性合一被打开,
// 故不能用 `not(feature = "sqlite")` 作判据(会误落 SQLite 分支)。
// 改为「有 mysql 就走 mysql」:dev/SQLite 构建从不开启 mysql,行为不变。
#[cfg(feature = "mysql")]
mod backend {
    use crate::config::DatabaseConfig;
    use sqlx::mysql::{MySqlPool, MySqlPoolOptions};

    pub type DbPool = MySqlPool;
    /// 事务句柄别名:屏蔽后端差异(业务层用 `oa_infra::DbTx<'e>`,见 `lib.rs` 注释)。
    pub type DbTx<'e> = sqlx::Transaction<'e, sqlx::MySql>;

    pub async fn init_pool(cfg: &DatabaseConfig) -> anyhow::Result<DbPool> {
        tracing::info!(url = %cfg.url, "初始化 MySQL 连接池");
        let pool = MySqlPoolOptions::new()
            .max_connections(cfg.max_connections)
            .min_connections(cfg.min_connections)
            .acquire_timeout(std::time::Duration::from_secs(10))
            // 空闲/最长存活：让连接定期轮换，规避 MySQL 服务端 wait_timeout 静默断连
            .idle_timeout(std::time::Duration::from_secs(600))
            .max_lifetime(std::time::Duration::from_secs(1800))
            .connect(&cfg.url)
            .await?;
        Ok(pool)
    }

    pub async fn migrate(pool: &DbPool) -> anyhow::Result<()> {
        tracing::info!("执行 sqlx 数据库迁移(MySQL)");
        // 路径相对于 crate 所在目录 (crates/oa-infra);MySQL 迁移由 sqlite2mysql.py 生成。
        sqlx::migrate!("../../migrations-mysql").run(pool).await?;
        Ok(())
    }
}

// ---- SQLite 分支(默认;仅当未开启 mysql 时生效)----
#[cfg(not(feature = "mysql"))]
mod backend {
    use crate::config::DatabaseConfig;
    use sqlx::sqlite::{SqlitePool, SqlitePoolOptions};

    pub type DbPool = SqlitePool;
    /// 事务句柄别名:屏蔽后端差异(业务层用 `oa_infra::DbTx<'e>`,见 `lib.rs` 注释)。
    pub type DbTx<'e> = sqlx::Transaction<'e, sqlx::Sqlite>;

    pub async fn init_pool(cfg: &DatabaseConfig) -> anyhow::Result<DbPool> {
        tracing::info!(url = %cfg.url, "初始化 SQLite 连接池");
        let pool = SqlitePoolOptions::new()
            .max_connections(cfg.max_connections)
            .min_connections(cfg.min_connections)
            .acquire_timeout(std::time::Duration::from_secs(10))
            .idle_timeout(std::time::Duration::from_secs(600))
            .max_lifetime(std::time::Duration::from_secs(1800))
            .connect(&cfg.url)
            .await?;
        Ok(pool)
    }

    pub async fn migrate(pool: &DbPool) -> anyhow::Result<()> {
        tracing::info!("执行 sqlx 数据库迁移(SQLite)");
        // 路径相对于 crate 所在目录 (crates/oa-infra)
        sqlx::migrate!("../../migrations").run(pool).await?;
        Ok(())
    }
}

pub use backend::{init_pool, migrate, DbPool, DbTx};
