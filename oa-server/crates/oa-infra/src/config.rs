use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct AppConfig {
    pub server: ServerConfig,
    pub database: DatabaseConfig,
    pub jwt: JwtConfig,
    pub flow: FlowConfig,
    /// 天气代理（open-meteo）。整段缺省时用 Default（北京），不影响旧配置文件。
    #[serde(default)]
    pub weather: WeatherConfig,
    /// 文件存储（FileStore 适配器）。整段缺省时用 Default（本地磁盘 data/uploads），不影响旧配置文件。
    #[serde(default)]
    pub storage: StorageConfig,
    /// 通知渠道（NotifyChannel 适配器）。整段缺省时用 Default（仅站内信 inapp），不影响旧配置文件。
    #[serde(default)]
    pub notify: NotifyConfig,
    /// 电子签章（诺慧签等）。整段缺省时用 Default（mock provider），不影响旧配置文件。
    #[serde(default)]
    pub esign: EsignConfig,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
    /// CORS 允许的源白名单。空 = 开发模式放开（allow_origin(Any)）；
    /// 非空 = 仅允许列出的源（生产应配为前端域名）。经 OA__SERVER__ALLOWED_ORIGINS 注入。
    #[serde(default)]
    pub allowed_origins: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DatabaseConfig {
    /// SQLite URL: `sqlite://data/oa-dev.sqlite?mode=rwc`
    /// MySQL URL: `mysql://oa:pwd@host:3306/oa_main`
    pub url: String,
    #[serde(default = "default_max_conn")]
    pub max_connections: u32,
    #[serde(default = "default_min_conn")]
    pub min_connections: u32,
}

fn default_max_conn() -> u32 {
    20
}
fn default_min_conn() -> u32 {
    2
}

#[derive(Debug, Clone, Deserialize)]
pub struct JwtConfig {
    pub secret: String,
    #[serde(default = "default_access_hours")]
    pub access_hours: i64,
    #[serde(default = "default_refresh_hours")]
    pub refresh_hours: i64,
}

fn default_access_hours() -> i64 {
    12
}
fn default_refresh_hours() -> i64 {
    168
}

#[derive(Debug, Clone, Deserialize)]
pub struct FlowConfig {
    /// Java 流程服务基址，例 `http://127.0.0.1:8081`
    pub base_url: String,
    /// 调用 Java 内部 API 的服务令牌
    #[serde(default)]
    pub service_token: String,
}

/// 天气代理配置（open-meteo 免费 API，无需 key）。字段级 `#[serde(default)]`：
/// 缺任一字段都回退默认（北京），保证旧配置文件零改动也能启动。
#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct WeatherConfig {
    /// 显示用城市名（仅展示，不参与查询）
    pub city: String,
    pub latitude: f64,
    pub longitude: f64,
    /// 内存缓存有效期（分钟），降低对 open-meteo 的外呼频率
    pub cache_minutes: u64,
}

impl Default for WeatherConfig {
    fn default() -> Self {
        Self {
            city: "北京".to_string(),
            latitude: 39.9042,
            longitude: 116.4074,
            cache_minutes: 20,
        }
    }
}

/// 文件存储配置（FileStore 适配器）。字段级 `#[serde(default)]`：缺任一字段都回退默认
/// （本地磁盘 data/uploads，单文件 50MB），保证旧配置文件零改动也能启动。
/// `kind`：local（默认）| s3 | oss | cos | minio；云厂商凭据后续在各自子段补充。
#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct StorageConfig {
    pub kind: String,
    pub local_root: String,
    pub max_size_mb: u64,
}

impl Default for StorageConfig {
    fn default() -> Self {
        Self {
            kind: "local".to_string(),
            local_root: "data/uploads".to_string(),
            max_size_mb: 50,
        }
    }
}

/// 通知渠道配置（NotifyChannel 适配器）。站内信（inapp）为自包含默认，无需任何外部账号；
/// 邮件/短信/企微/钉钉为可插拔适配器：填好对应子段凭据并 enabled=true 后切真实外呼，
/// 否则保持 mock（落流水、不报错）。整段可删（缺省即仅 inapp）。
#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct NotifyConfig {
    /// 流程/督办等系统事件的默认下发渠道（如 ["inapp"]）。
    pub default_channels: Vec<String>,
    pub smtp: ChannelCreds,
    pub sms: ChannelCreds,
    pub wecom: ChannelCreds,
    pub dingtalk: ChannelCreds,
}

impl Default for NotifyConfig {
    fn default() -> Self {
        Self {
            default_channels: vec!["inapp".to_string()],
            smtp: ChannelCreds::default(),
            sms: ChannelCreds::default(),
            wecom: ChannelCreds::default(),
            dingtalk: ChannelCreds::default(),
        }
    }
}

/// 通用渠道凭据占位。`enabled=false`（默认）时该渠道走 mock；填好 endpoint/key/secret
/// 并置 enabled=true 后由各适配器走真实协议（真实外呼实现见 Phase 5）。
#[derive(Debug, Clone, Deserialize, Default)]
#[serde(default)]
pub struct ChannelCreds {
    pub enabled: bool,
    pub endpoint: String,
    pub key: String,
    pub secret: String,
}

/// 电子签章配置（诺慧签等，item8）。`provider=mock`（默认）走本地模拟签章，无需账号；
/// 切 `nuohuiqian` 并填 base_url/app_id/app_secret/seal_id 后由真实适配器外呼（实现见后续）。
#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct EsignConfig {
    pub provider: String,
    pub base_url: String,
    pub app_id: String,
    pub app_secret: String,
    pub seal_id: String,
}

impl Default for EsignConfig {
    fn default() -> Self {
        Self {
            provider: "mock".to_string(),
            base_url: String::new(),
            app_id: String::new(),
            app_secret: String::new(),
            seal_id: String::new(),
        }
    }
}

impl AppConfig {
    /// 加载配置：默认读取 `config/default.toml` + `config/{APP_PROFILE}.toml` + 环境变量 `OA__SECTION__KEY`
    pub fn load() -> anyhow::Result<Self> {
        let profile = std::env::var("APP_PROFILE").unwrap_or_else(|_| "dev".into());
        let cfg = ::config::Config::builder()
            .add_source(::config::File::with_name("config/default"))
            .add_source(::config::File::with_name(&format!("config/{profile}")).required(false))
            .add_source(::config::Environment::with_prefix("OA").separator("__"))
            .build()?;
        Ok(cfg.try_deserialize()?)
    }
}
