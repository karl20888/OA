use oa_infra::{db, AppConfig};
use tracing_subscriber::{fmt, prelude::*, EnvFilter};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let _ = dotenvy::dotenv();

    let env_filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("info,oa=debug,tower_http=info,sqlx=warn"));
    // 日志格式：OA_LOG_FORMAT=json 输出结构化 JSON（生产采集用），否则带颜色的文本（dev）
    let json_log = std::env::var("OA_LOG_FORMAT")
        .map(|v| v.eq_ignore_ascii_case("json"))
        .unwrap_or(false);
    if json_log {
        tracing_subscriber::registry()
            .with(env_filter)
            .with(fmt::layer().with_target(true).json())
            .init();
    } else {
        tracing_subscriber::registry()
            .with(env_filter)
            .with(fmt::layer().with_target(true).with_ansi(true))
            .init();
    }

    let cfg = AppConfig::load()?;
    let profile = std::env::var("APP_PROFILE").unwrap_or_else(|_| "dev".into());
    guard_secrets(&cfg, &profile)?;
    tracing::info!(?cfg.server, "正在启动 oa-server");

    // 确保 SQLite 数据目录存在
    if cfg.database.url.starts_with("sqlite://") {
        std::fs::create_dir_all("data").ok();
    }

    // 1. DB 连接池
    let pool = db::init_pool(&cfg.database).await?;
    // 2. 迁移
    db::migrate(&pool).await?;
    // 3. seed（库为空时）
    oa_system::seed::seed_if_empty(&pool).await?;

    let app = oa_web::build_app(&cfg, pool);
    let addr: std::net::SocketAddr = format!("{}:{}", cfg.server.host, cfg.server.port).parse()?;
    let listener = tokio::net::TcpListener::bind(addr).await?;

    tracing::info!("✅ oa-server 已启动: http://{}/api/v1/healthz", addr);
    println!("\n========================================");
    println!("  天行 OA 主服务（Rust） 已启动");
    println!("  Listening on http://{addr}");
    println!("  Health:  http://{addr}/api/v1/healthz");
    println!("  Login:   POST http://{addr}/api/v1/auth/login");
    println!("  默认账号: admin / Admin@123456");
    println!("========================================\n");

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;
    Ok(())
}

/// 弱/占位密钥守卫：生产 profile 下仍用 dev 占位 jwt.secret / service_token 则拒绝启动；
/// 其余环境仅高声告警。规避"忘了注入 OA__JWT__SECRET 就用弱密钥上线"。
fn guard_secrets(cfg: &oa_infra::AppConfig, profile: &str) -> anyhow::Result<()> {
    let is_prod = matches!(profile, "prod" | "production" | "release");
    let weak_jwt = cfg.jwt.secret.len() < 32
        || cfg.jwt.secret.contains("please-change")
        || cfg.jwt.secret.contains("dev-secret");
    // 与 jwt.secret 检测对称：长度不足 / 占位关键字 / 空值均视为弱 token。
    let weak_token = cfg.flow.service_token.len() < 16
        || cfg.flow.service_token.contains("dev-only")
        || cfg.flow.service_token.contains("dev-secret")
        || cfg.flow.service_token.contains("please-change");

    if weak_jwt {
        if is_prod {
            anyhow::bail!(
                "生产环境(profile={profile})检测到弱/占位 jwt.secret，拒绝启动。\
                 请通过环境变量 OA__JWT__SECRET 注入 ≥32 位随机密钥。"
            );
        }
        tracing::warn!(
            "⚠️ 正在使用开发占位 jwt.secret(profile={profile})。上线前务必经 OA__JWT__SECRET 注入 ≥32 位随机密钥！"
        );
    }
    if weak_token && is_prod {
        anyhow::bail!(
            "生产环境检测到弱/占位 flow.service_token，拒绝启动。请经 OA__FLOW__SERVICE_TOKEN 注入。"
        );
    }
    Ok(())
}

async fn shutdown_signal() {
    let ctrl_c = async {
        tokio::signal::ctrl_c()
            .await
            .expect("install Ctrl+C handler");
    };
    #[cfg(unix)]
    let terminate = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("install SIGTERM handler")
            .recv()
            .await;
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c    => tracing::info!("收到 Ctrl+C，准备优雅退出"),
        _ = terminate => tracing::info!("收到 SIGTERM，准备优雅退出"),
    }
}
