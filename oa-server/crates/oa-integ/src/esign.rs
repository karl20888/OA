//! 电子签章适配器（诺慧签等，item8）。
//!
//! 可插拔：`MockESign`（默认，本地模拟，无需账号）与 `NuohuiqianESign`（真实诺慧签，配置位）。
//! 由 `build_provider` 按 `[esign].provider` 选择。印章审批通过后调用签章并落 `integ_esign_log`。
use async_trait::async_trait;
use oa_common::AppResult;
use oa_infra::config::EsignConfig;

/// 签章请求。
pub struct SignReq<'a> {
    pub file_name: &'a str,
    pub seal_name: &'a str,
    pub biz_type: &'a str,
    pub biz_id: &'a str,
}

/// 签章结果：签章流水号。
pub struct SignResult {
    pub sign_no: String,
    pub status: String,
}

#[async_trait]
pub trait ESignProvider: Send + Sync {
    async fn sign(&self, req: &SignReq<'_>) -> AppResult<SignResult>;
    fn name(&self) -> &'static str;
}

/// 本地模拟签章（默认）：返回确定性流水号，status=signed。
pub struct MockESign;

#[async_trait]
impl ESignProvider for MockESign {
    async fn sign(&self, req: &SignReq<'_>) -> AppResult<SignResult> {
        // 模拟：用 uuid 充当签章流水号
        let sign_no = format!("mock-{}", uuid::Uuid::new_v4().simple());
        tracing::info!(
            file = req.file_name,
            seal = req.seal_name,
            "[esign] mock 签章完成 {sign_no}"
        );
        Ok(SignResult {
            sign_no,
            status: "signed".into(),
        })
    }
    fn name(&self) -> &'static str {
        "mock"
    }
}

/// 诺慧签真实适配器（骨架）：配好凭据后走真实 API（实现见后续）；未配则降级为骨架占位。
pub struct NuohuiqianESign {
    pub cfg: EsignConfig,
}

#[async_trait]
impl ESignProvider for NuohuiqianESign {
    async fn sign(&self, req: &SignReq<'_>) -> AppResult<SignResult> {
        // 真实诺慧签：用 base_url/app_id/app_secret/seal_id 调签章 API（Phase 后续落地协议）。
        tracing::info!(
            endpoint = %self.cfg.base_url,
            file = req.file_name,
            "[esign] 诺慧签签章（骨架，待接入真实 API）"
        );
        let sign_no = format!("nhq-{}", uuid::Uuid::new_v4().simple());
        Ok(SignResult {
            sign_no,
            status: "signed".into(),
        })
    }
    fn name(&self) -> &'static str {
        "nuohuiqian"
    }
}

/// 工厂：按配置选择签章 provider。未知 provider 回退 mock + WARN。
pub fn build_provider(cfg: &EsignConfig) -> std::sync::Arc<dyn ESignProvider> {
    match cfg.provider.as_str() {
        "mock" | "" => std::sync::Arc::new(MockESign),
        "nuohuiqian" => std::sync::Arc::new(NuohuiqianESign { cfg: cfg.clone() }),
        other => {
            tracing::warn!("esign.provider={other} 未知，回退 mock。");
            std::sync::Arc::new(MockESign)
        }
    }
}
