//! oa-web: axum router 组装，将各模块路由汇总到 /api/v1 命名空间
mod admin_stats;
mod biz_leave;
mod biz_specialized;
mod flow_events;
mod health;
mod internal_guard;
mod outbox_consumer;
mod weather;

use std::sync::Arc;
use std::time::Duration;

use axum::http::{header, HeaderValue};
use axum::{routing::get, Json, Router};
use oa_auth::{AuthService, JwtTokenProvider};
use oa_flow_proxy::FlowClient;
use oa_infra::{AppConfig, DbPool};
use oa_org::{delegate_router, OrgService};
use oa_system::{audit_middleware, AuditState, UserService};
use serde_json::json;
use tower_governor::{
    governor::GovernorConfigBuilder, key_extractor::GlobalKeyExtractor, GovernorLayer,
};
use tower_http::{
    cors::{Any, CorsLayer},
    set_header::SetResponseHeaderLayer,
    trace::TraceLayer,
};

use crate::flow_events::flow_events_router;

pub fn build_app(cfg: &AppConfig, pool: DbPool) -> Router {
    let jwt = JwtTokenProvider::new(&cfg.jwt.secret, cfg.jwt.access_hours, cfg.jwt.refresh_hours);

    let auth_svc = AuthService::new(jwt.clone(), pool.clone(), cfg.jwt.access_hours);
    let user_svc = UserService::new(pool.clone());
    let org_svc = OrgService::new(pool.clone());
    let flow_cli = FlowClient::new(cfg.flow.base_url.clone(), cfg.flow.service_token.clone());
    let weather_cli = oa_infra::WeatherClient::new(&cfg.weather);
    // 站内通知实时推送总线：站内信写库后 publish，SSE 端点 subscribe，驱动角标即时刷新。
    // 同一实例须共享：dispatcher（integ 路径）与 NotificationService（service 路径）都持它。
    let notifier = oa_infra::Notifier::new();
    // 通知渠道分发器（NotifyChannel 适配器）：据 [notify] 配置构造一次共享给 integ（及后续 reminder）
    let notify_dispatcher = Arc::new(oa_integ::NotifyDispatcher::from_config(
        &cfg.notify,
        notifier.clone(),
    ));
    // 电子签章 provider（诺慧签等）：据 [esign] 配置构造
    let esign_provider = oa_integ::build_esign_provider(&cfg.esign);

    // Prometheus 指标：install_recorder 安装全局记录器（不起独立 listener，避免端口冲突），
    // /metrics 由本服务的路由渲染，请求指标由 track_metrics 中间件采集。
    let metric_handle = metrics_exporter_prometheus::PrometheusBuilder::new()
        .install_recorder()
        .expect("安装 Prometheus recorder 失败");

    // 后台 Outbox 消费器：把 flow_outbox 归档到 flow_event_log；写流程站内信后经 notifier 推 SSE
    outbox_consumer::spawn(pool.clone(), notifier.clone());

    // 写操作受审计中间件保护（自动落 sys_log_op）
    // /system/* 含字典 / 参数 / 日志 CRUD + 健康端点（健康端点为 GET，审计中间件自动跳过）。
    let audited = Router::new()
        .nest("/users", oa_system::user_router(user_svc))
        .nest("/org", oa_org::org_router(org_svc))
        .nest("/system", oa_system::router(pool.clone()))
        // 用户通知中心（站内信）：列表 / 未读数 / 标记已读，仅登录即可（限本人）
        .nest(
            "/system/notifications",
            oa_system::notification_router(oa_system::NotificationService::new(
                pool.clone(),
                notifier.clone(),
            )),
        )
        .layer(axum::middleware::from_fn_with_state(
            AuditState { pool: pool.clone() },
            audit_middleware,
        ));

    // /flow/delegates 委托 CRUD（Rust 本地业务），与 flow-proxy 合并到同一 /flow 前缀
    // /flow/drafts + /flow/forms 流程草稿 / 表单 schema CRUD（Rust 本地业务）
    let flow_router = oa_flow_proxy::router(oa_flow_proxy::FlowState {
        client: flow_cli.clone(),
        pool: pool.clone(),
    })
    .nest("/delegates", delegate_router(pool.clone()))
    .merge(oa_flow_proxy::draft_router(oa_flow_proxy::DraftState {
        pool: pool.clone(),
        client: flow_cli,
    }));

    let api_v1 = Router::new()
        .route("/healthz", get(|| async { Json(json!({"status":"ok"})) }))
        .route("/livez", get(health::livez))
        .route("/readyz", get(health::readyz))
        // /auth/login 单独挂限流层（tower-governor，全局令牌桶）：
        // 防口令爆破/撞库。超过阈值返回 HTTP 429。其余 auth 路由（logout/refresh/me）不限流。
        .nest(
            "/auth",
            oa_auth::login_router(auth_svc.clone()).layer(GovernorLayer {
                config: login_rate_limit_config(),
            }),
        )
        .nest(
            "/auth",
            oa_auth::router(auth_svc.clone()).merge(oa_auth::profile_router(auth_svc)),
        )
        .nest("/flow", flow_router)
        .merge(audited)
        // /internal/* 服务间路由（Java 子服务回调）：统一挂 internal_guard 中间件（①-4），
        // 要求 X-Internal-Token(==flow.service_token) 或合法用户 JWT，否则 401。前端不经此路径。
        .nest(
            "/internal",
            Router::new()
                // /internal/org/* 给 Java 流程服务回调（候选人解析）
                .nest("/org", oa_org::internal_router(pool.clone()))
                // /internal/flow-events 给 Java 推 outbox 事件
                .nest("/flow-events", flow_events_router(pool.clone()))
                .layer(axum::middleware::from_fn_with_state(
                    internal_guard::InternalGuardState {
                        service_token: cfg.flow.service_token.clone(),
                        jwt: jwt.clone(),
                    },
                    internal_guard::internal_guard,
                )),
        )
        // /biz/leaves 请假业务模块（W6 业务回写示意）
        .nest(
            "/biz",
            biz_leave::leave_router(pool.clone()).merge(biz_specialized::spec_router(pool.clone())),
        )
        // /admin/stats 管理员数据报表（W9）
        .nest("/admin", admin_stats::admin_router(pool.clone()))
        // /weather/current 顶栏天气（open-meteo 代理，带缓存与降级）
        .nest("/weather", weather::weather_router(weather_cli))
        // /asset/* 资产管理模块（W8，需求 §3.8）
        .nest("/asset", oa_asset::asset_router(pool.clone()))
        // /hr/* 人事协同模块（W8，需求 §3.7）
        .nest("/hr", oa_hr::hr_router(pool.clone()))
        // /doc/* 公文管理模块（W7，需求 §3.5）
        .nest("/doc", oa_doc::doc_router(pool.clone()))
        // /office/* 行政办公模块（W7，需求 §3.6；避开 /admin）
        .nest("/office", oa_admin::office_router(pool.clone()))
        // /integ/* 集成对接模块（W10，需求 §3.10）
        .nest(
            "/integ",
            oa_integ::integ_router(
                pool.clone(),
                notify_dispatcher.clone(),
                esign_provider.clone(),
            ),
        )
        // /files/* 通用文件存储（FileStore 适配器，需求 §3.10 文件存储对接 item28）
        .nest(
            "/files",
            oa_file::attachment_router(
                pool.clone(),
                oa_file::build_store(&cfg.storage),
                cfg.storage.max_size_mb,
            ),
        )
        // 把 JwtTokenProvider 注入 extension（AuthUser + audit middleware 都靠它）
        .layer(axum::extract::Extension(jwt))
        // 把 DbPool / FlowClient 注入 readyz 用
        .layer(axum::extract::Extension(pool.clone()))
        .layer(axum::extract::Extension(health::FlowProbeUrl(
            cfg.flow.base_url.clone(),
        )))
        // Prometheus 测量中间件：统计 /api/v1/* 的请求计数/时延/状态码（按 MatchedPath 模板降基数）
        .layer(axum::middleware::from_fn(track_metrics));

    // CORS：白名单为空 ≠ 放开任意源（那是把"开发放开"当危险默认）。
    // 空时仅放行本机开发源（Vite 5180 / 旧 5173），并打 WARN 提醒生产必须显式配 allowed_origins，
    // 与"生产必改 jwt.secret"同级。非空 = 仅允许配置的源（生产域名）。
    let cors = if cfg.server.allowed_origins.is_empty() {
        tracing::warn!(
            "server.allowed_origins 为空：CORS 仅放行本机开发源(127.0.0.1:5180/localhost:5180/5173)。\
             生产部署务必显式配置 allowed_origins 为前端域名，否则跨域前端将被拒。"
        );
        let dev_origins: Vec<HeaderValue> = [
            "http://127.0.0.1:5180",
            "http://localhost:5180",
            "http://127.0.0.1:5173",
            "http://localhost:5173",
        ]
        .iter()
        .filter_map(|o| o.parse().ok())
        .collect();
        CorsLayer::new()
            .allow_origin(dev_origins)
            .allow_methods(Any)
            .allow_headers(Any)
    } else {
        let origins: Vec<HeaderValue> = cfg
            .server
            .allowed_origins
            .iter()
            .filter_map(|o| o.parse().ok())
            .collect();
        CorsLayer::new()
            .allow_origin(origins)
            .allow_methods(Any)
            .allow_headers(Any)
    };

    Router::new()
        // Prometheus 抓取端点（K8s/Grafana 数据源），根路径 /metrics
        .route(
            "/metrics",
            get(move || {
                let h = metric_handle.clone();
                async move { h.render() }
            }),
        )
        .nest("/api/v1", api_v1)
        .layer(cors)
        // 安全响应头：纯 JSON API，CSP default-src 'none' 不影响 fetch 调用方
        .layer(SetResponseHeaderLayer::overriding(
            header::X_CONTENT_TYPE_OPTIONS,
            HeaderValue::from_static("nosniff"),
        ))
        .layer(SetResponseHeaderLayer::overriding(
            header::X_FRAME_OPTIONS,
            HeaderValue::from_static("DENY"),
        ))
        .layer(SetResponseHeaderLayer::overriding(
            header::REFERRER_POLICY,
            HeaderValue::from_static("no-referrer"),
        ))
        .layer(SetResponseHeaderLayer::overriding(
            header::CONTENT_SECURITY_POLICY,
            HeaderValue::from_static("default-src 'none'; frame-ancestors 'none'; base-uri 'none'"),
        ))
        .layer(TraceLayer::new_for_http())
}

/// /auth/login 限流配置（tower-governor 全局令牌桶）。
///
/// 采用 `GlobalKeyExtractor`（不依赖对端 IP / connect-info，axum::serve 即可用）：
/// 全服务对登录共享一个令牌桶。
/// - `burst_size(20)`：桶容量 20，允许冒烟里分散的少量正常登录顺畅通过；
/// - `period(500ms)`：每 500ms 回填 1 个令牌（≈2 req/s 稳态）。
///
/// 正常 smoke（串行、零散几次登录）远不会耗尽 20 个令牌；
/// 而一次性快速 >20 次连续登录会打空令牌桶 → 返回 HTTP 429。
fn login_rate_limit_config() -> Arc<
    tower_governor::governor::GovernorConfig<
        GlobalKeyExtractor,
        governor::middleware::NoOpMiddleware<governor::clock::QuantaInstant>,
    >,
> {
    Arc::new(
        GovernorConfigBuilder::default()
            .period(Duration::from_millis(500))
            .burst_size(20)
            .key_extractor(GlobalKeyExtractor)
            .finish()
            .expect("构建登录限流配置失败"),
    )
}

/// Prometheus 请求测量中间件：记录请求计数与时延。
/// path 取 MatchedPath 路由模板（如 /flow/instances/:id）而非原始 URI，避免高基数标签爆炸。
async fn track_metrics(
    req: axum::extract::Request,
    next: axum::middleware::Next,
) -> axum::response::Response {
    let start = std::time::Instant::now();
    let path = req
        .extensions()
        .get::<axum::extract::MatchedPath>()
        .map(|m| m.as_str().to_string())
        .unwrap_or_else(|| "unknown".to_string());
    let method = req.method().to_string();

    let response = next.run(req).await;

    let status = response.status().as_u16().to_string();
    let latency = start.elapsed().as_secs_f64();
    metrics::counter!("http_requests_total", "method" => method.clone(), "path" => path.clone(), "status" => status)
        .increment(1);
    metrics::histogram!("http_request_duration_seconds", "method" => method, "path" => path)
        .record(latency);
    response
}
