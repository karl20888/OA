//! 天气端点：`GET /api/v1/weather/current`。
//!
//! 代理 open-meteo（`oa_infra::WeatherClient`，带缓存与降级）。登录可见（挂 `AuthUser`），
//! 供前端顶栏展示城市 + 温度 + 中文天气。外网不可达时 client 内部降级，前端隐藏组件。
use axum::{
    extract::{Query, State},
    routing::get,
    Router,
};
use oa_auth::AuthUser;
use oa_common::{ApiResponse, AppResult};
use oa_infra::{WeatherClient, WeatherData};
use serde::Deserialize;

pub fn weather_router(client: WeatherClient) -> Router {
    Router::new()
        .route("/current", get(current))
        .with_state(client)
}

/// 前端可传 lat/lon（浏览器定位或城市选择器）+ city 显示名；都缺省则用配置默认城市。
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct WeatherQuery {
    lat: Option<f64>,
    lon: Option<f64>,
    city: Option<String>,
}

async fn current(
    State(client): State<WeatherClient>,
    _u: AuthUser,
    Query(q): Query<WeatherQuery>,
) -> AppResult<ApiResponse<WeatherData>> {
    let data = client.current(q.lat, q.lon, q.city).await?;
    Ok(ApiResponse::ok(data))
}
