//! 细粒度健康检查端点（W11 上线前）
//!
//! - `/api/v1/livez`：进程存活（无依赖）。K8s livenessProbe 用。
//! - `/api/v1/readyz`：依赖就绪（数据库 + Java 流程服务）。K8s readinessProbe 用。
//!
//! 任一依赖故障 → 503，body 给出 components 详情。
use axum::{extract::Extension, http::StatusCode, response::IntoResponse, Json};
use oa_infra::DbPool;
use serde_json::json;
use std::sync::OnceLock;
use std::time::{Duration, Instant};

/// 包一层让 Extension 可以区分注入的 base_url（不只是裸 String）
#[derive(Clone)]
pub struct FlowProbeUrl(pub String);

pub async fn livez() -> impl IntoResponse {
    (StatusCode::OK, Json(json!({"status":"ok","probe":"livez"})))
}

pub async fn readyz(
    Extension(pool): Extension<DbPool>,
    Extension(flow_url): Extension<FlowProbeUrl>,
) -> impl IntoResponse {
    let mut all_ok = true;
    let mut components = serde_json::Map::new();

    // db 探测
    let t0 = Instant::now();
    let db_state = match sqlx::query_scalar::<_, i64>("SELECT 1")
        .fetch_one(&pool)
        .await
    {
        Ok(_) => "ok",
        Err(_) => {
            all_ok = false;
            "down"
        }
    };
    components.insert(
        "db".into(),
        json!({
            "status": db_state,
            "latencyMs": t0.elapsed().as_millis(),
        }),
    );

    // java 流程服务探测（3s 超时，避免拖死 readyz）
    let t1 = Instant::now();
    let java_state = match probe_java(&flow_url.0).await {
        Ok(()) => "ok",
        Err(_) => {
            all_ok = false;
            "down"
        }
    };
    components.insert(
        "flowService".into(),
        json!({
            "status": java_state,
            "latencyMs": t1.elapsed().as_millis(),
            "baseUrl":   flow_url.0,
        }),
    );

    let body = json!({
        "status":     if all_ok { "ok" } else { "degraded" },
        "components": components,
    });
    let code = if all_ok {
        StatusCode::OK
    } else {
        StatusCode::SERVICE_UNAVAILABLE
    };
    (code, Json(body))
}

async fn probe_java(base_url: &str) -> Result<(), String> {
    // 复用单例 reqwest 客户端:每次 readyz 新建客户端会丢失连接池、冷连接重建,
    // 实测把探测从 ~0.5s 拖到 ~2.8s,逼近 k8s readinessProbe 默认 1s 超时致 Pod 永不就绪。
    static PROBE_CLIENT: OnceLock<reqwest::Client> = OnceLock::new();
    let client = PROBE_CLIENT.get_or_init(|| {
        reqwest::Client::builder()
            .timeout(Duration::from_secs(3))
            .connect_timeout(Duration::from_secs(2))
            .build()
            .expect("build readyz probe client")
    });
    let url = format!("{}/api/internal/v1/flow-engine/healthz", base_url);
    let resp = client.get(&url).send().await.map_err(|e| e.to_string())?;
    if !resp.status().is_success() {
        return Err(format!("status {}", resp.status()));
    }
    Ok(())
}
