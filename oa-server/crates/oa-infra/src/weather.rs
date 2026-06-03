//! 天气外呼客户端：代理 open-meteo 免费公共 API（无需 key），带内存缓存与降级。
//!
//! 仿 `oa-flow-proxy::FlowClient` 的 reqwest 封装范式。要点：
//! - 内存缓存（TTL 可配），降低对 open-meteo 的外呼频率；
//! - 外网不可达 / 超时 / 解析失败时优雅降级：有旧缓存（即便过期）则返回旧值，
//!   否则返回 `AppError::External`（前端据此隐藏天气组件，不白屏不报 500）。
use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

use oa_common::{AppError, AppResult};
use serde::Serialize;
use tokio::sync::Mutex;

use crate::config::WeatherConfig;

/// 对前端暴露的天气数据（响应体 data 字段）。
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WeatherData {
    pub city: String,
    pub temperature: f64,
    /// 中文天气描述（由 WMO weather_code 映射）
    pub text: String,
    /// WMO weather_code 原值（前端可据此选图标）
    pub code: i64,
    /// open-meteo 返回的观测时间
    pub updated_at: String,
}

struct Cached {
    data: WeatherData,
    fetched_at: Instant,
}

/// 天气客户端：持有 reqwest::Client + 进程内缓存。可 Clone（作为 axum State）。
#[derive(Clone)]
pub struct WeatherClient {
    city: String,
    lat: f64,
    lon: f64,
    ttl: Duration,
    http: reqwest::Client,
    // 按坐标 key（"lat,lon"）分桶缓存，支持多城市各自 TTL。
    cache: Arc<Mutex<HashMap<String, Cached>>>,
}

impl WeatherClient {
    pub fn new(cfg: &WeatherConfig) -> Self {
        Self {
            city: cfg.city.clone(),
            lat: cfg.latitude,
            lon: cfg.longitude,
            ttl: Duration::from_secs(cfg.cache_minutes.max(1) * 60),
            http: reqwest::Client::builder()
                .timeout(Duration::from_secs(6))
                .build()
                .expect("build weather reqwest client"),
            cache: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    /// 取指定坐标的当前天气（lat/lon/city 缺省回退配置默认城市）。
    /// 按坐标分桶缓存：命中未过期缓存直接返回；否则外呼 open-meteo。
    /// 外呼失败时降级：有该坐标旧缓存（即便过期）返回旧值，否则 `Err(External)`。
    pub async fn current(
        &self,
        lat: Option<f64>,
        lon: Option<f64>,
        city: Option<String>,
    ) -> AppResult<WeatherData> {
        let lat = lat.unwrap_or(self.lat);
        let lon = lon.unwrap_or(self.lon);
        // city 仅作显示名：裁剪到 24 字符、空则回退默认；不参与 URL（防注入）。
        let city = city
            .map(|c| c.trim().chars().take(24).collect::<String>())
            .filter(|c| !c.is_empty())
            .unwrap_or_else(|| self.city.clone());
        let key = format!("{lat:.3},{lon:.3}");
        {
            let guard = self.cache.lock().await;
            if let Some(c) = guard.get(&key) {
                if c.fetched_at.elapsed() < self.ttl {
                    return Ok(c.data.clone());
                }
            }
        }
        match self.fetch(lat, lon, &city).await {
            Ok(data) => {
                let mut guard = self.cache.lock().await;
                guard.insert(
                    key,
                    Cached {
                        data: data.clone(),
                        fetched_at: Instant::now(),
                    },
                );
                Ok(data)
            }
            Err(e) => {
                // 降级：外呼失败时回退该坐标的旧缓存（即便已过期）。
                let guard = self.cache.lock().await;
                match guard.get(&key) {
                    Some(c) => Ok(c.data.clone()),
                    None => Err(e),
                }
            }
        }
    }

    async fn fetch(&self, lat: f64, lon: f64, city: &str) -> AppResult<WeatherData> {
        let url = format!(
            "https://api.open-meteo.com/v1/forecast?latitude={lat}&longitude={lon}&current=temperature_2m,weather_code"
        );
        let resp = self
            .http
            .get(&url)
            .send()
            .await
            .map_err(|e| AppError::External(format!("调天气服务失败: {e}")))?;
        let status = resp.status();
        let text = resp
            .text()
            .await
            .map_err(|e| AppError::External(format!("读天气响应失败: {e}")))?;
        if !status.is_success() {
            return Err(AppError::External(format!("天气服务状态码 {status}")));
        }
        let v: serde_json::Value = serde_json::from_str(&text)
            .map_err(|e| AppError::External(format!("天气返回非 JSON: {e}")))?;
        let cur = v
            .get("current")
            .ok_or_else(|| AppError::External("天气响应缺 current".into()))?;
        let temperature = cur
            .get("temperature_2m")
            .and_then(|x| x.as_f64())
            .ok_or_else(|| AppError::External("天气响应缺 temperature_2m".into()))?;
        let code = cur
            .get("weather_code")
            .and_then(|x| x.as_i64())
            .unwrap_or(-1);
        let updated_at = cur
            .get("time")
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .to_string();
        Ok(WeatherData {
            city: city.to_string(),
            temperature,
            text: weather_text(code).to_string(),
            code,
            updated_at,
        })
    }
}

/// WMO weather_code → 中文天气描述。
/// 参见 https://open-meteo.com/en/docs（WMO Weather interpretation codes）。
pub fn weather_text(code: i64) -> &'static str {
    match code {
        0 => "晴",
        1 => "晴间多云",
        2 => "多云",
        3 => "阴",
        45 | 48 => "雾",
        51 | 53 | 55 => "毛毛雨",
        56..=57 => "冻毛毛雨",
        61 | 63 | 65 => "雨",
        66..=67 => "冻雨",
        71 | 73 | 75 => "雪",
        77 => "雪粒",
        80..=82 => "阵雨",
        85..=86 => "阵雪",
        95 => "雷雨",
        96 | 99 => "雷雨伴冰雹",
        _ => "未知",
    }
}
