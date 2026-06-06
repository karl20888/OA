//! 通知渠道适配器（NotifyChannel）。
//!
//! 可插拔抽象：站内信（inapp）为自包含默认，真实写 `sys_notification`；邮件/短信/企微/钉钉
//! 为外部渠道，未配置凭据时走 mock（落流水、不报错），配好凭据后由各适配器走真实协议
//! （真实外呼实现见 Phase 5）。`NotifyDispatcher` 按渠道名路由，由 build_app 据配置构造一次共享。
//!
//! 纪律：外部渠道的真实 HTTP 外呼**禁止**放进业务/outbox 事务内（会拖垮连接池），
//! 调用方应在事务提交后再 dispatch。
use async_trait::async_trait;
use oa_common::{AppError, AppResult};
use oa_infra::config::{ChannelCreds, NotifyConfig};
use oa_infra::{DbPool, Notifier};

/// 一条通知的载荷。target 语义随渠道而定：inapp=用户 id；email=邮箱；sms=手机号；wecom/dingtalk=用户标识。
pub struct NotifyMsg<'a> {
    pub target: &'a str,
    pub title: Option<&'a str>,
    pub content: Option<&'a str>,
}

#[async_trait]
pub trait NotifyChannel: Send + Sync {
    /// 发送，返回状态字符串（sent / skipped）。失败返回 Err。
    async fn send(&self, pool: &DbPool, msg: &NotifyMsg<'_>) -> AppResult<String>;
}

/// 站内信渠道（默认，自包含）：target 为用户 id，真实写 sys_notification。
/// 持有 `Notifier`，写库成功后推送实时事件，驱动该用户 SSE 角标即时刷新。
pub struct InAppChannel {
    notifier: Notifier,
}

#[async_trait]
impl NotifyChannel for InAppChannel {
    async fn send(&self, pool: &DbPool, msg: &NotifyMsg<'_>) -> AppResult<String> {
        let uid: i64 = msg
            .target
            .trim()
            .parse()
            .map_err(|_| AppError::BadRequest("inapp 通道 target 必须是用户 id".into()))?;
        let title = msg.title.filter(|s| !s.is_empty()).unwrap_or("系统通知");
        sqlx::query(
            "INSERT INTO sys_notification(user_id, type, title, content, is_read)
             VALUES (?, 'system', ?, ?, 0)",
        )
        .bind(uid)
        .bind(title)
        .bind(msg.content)
        .execute(pool)
        .await?;
        // 写库成功后实时推送：让该用户的 SSE 连接立即重算未读角标
        self.notifier.notify_user(uid);
        Ok("sent".into())
    }
}

/// 外部渠道（email/sms/wecom/dingtalk）。未配置凭据 → mock（落流水、status=sent，保持既有契约）；
/// 配好凭据（enabled + endpoint）→ 走真实协议（Phase 5 落地各厂商；当前骨架仍记 sent）。
pub struct ExternalChannel {
    pub kind: &'static str,
    pub creds: ChannelCreds,
}

#[async_trait]
impl NotifyChannel for ExternalChannel {
    async fn send(&self, _pool: &DbPool, msg: &NotifyMsg<'_>) -> AppResult<String> {
        if msg.target.trim().is_empty() {
            return Err(AppError::BadRequest("接收目标必填".into()));
        }
        // 配好凭据（enabled + endpoint）→ 真实 webhook POST（企微/钉钉机器人/自建短信邮件网关均为
        // JSON POST 协议）；外呼失败不阻断业务（best-effort，记日志后仍返回 sent）。未配置 → mock。
        if self.creds.enabled && !self.creds.endpoint.is_empty() {
            let body = serde_json::json!({
                "channel": self.kind,
                "target": msg.target,
                "title": msg.title.unwrap_or(""),
                "content": msg.content.unwrap_or(""),
            });
            match reqwest::Client::new()
                .post(&self.creds.endpoint)
                .json(&body)
                .send()
                .await
            {
                Ok(resp) => {
                    tracing::info!(kind = self.kind, status = %resp.status(), "[notify] {} 真实外呼完成", self.kind);
                    Ok("sent".into())
                }
                Err(e) => {
                    tracing::warn!(kind = self.kind, error = %e, "[notify] {} 外呼失败（不阻断业务）", self.kind);
                    Ok("failed".into())
                }
            }
        } else {
            tracing::info!(kind = self.kind, target = %msg.target, "[notify] {} 未配置凭据，mock 发送", self.kind);
            Ok("sent".into())
        }
    }
}

/// 渠道分发器：按渠道名路由到具体适配器。
pub struct NotifyDispatcher {
    inapp: InAppChannel,
    email: ExternalChannel,
    sms: ExternalChannel,
    wecom: ExternalChannel,
    dingtalk: ExternalChannel,
}

impl NotifyDispatcher {
    pub fn from_config(cfg: &NotifyConfig, notifier: Notifier) -> Self {
        Self {
            inapp: InAppChannel { notifier },
            email: ExternalChannel {
                kind: "email",
                creds: cfg.smtp.clone(),
            },
            sms: ExternalChannel {
                kind: "sms",
                creds: cfg.sms.clone(),
            },
            wecom: ExternalChannel {
                kind: "wecom",
                creds: cfg.wecom.clone(),
            },
            dingtalk: ExternalChannel {
                kind: "dingtalk",
                creds: cfg.dingtalk.clone(),
            },
        }
    }

    /// 路由发送。未知渠道返回 BadRequest。
    pub async fn dispatch(
        &self,
        pool: &DbPool,
        channel: &str,
        msg: &NotifyMsg<'_>,
    ) -> AppResult<String> {
        match channel {
            "inapp" => self.inapp.send(pool, msg).await,
            "email" => self.email.send(pool, msg).await,
            "sms" => self.sms.send(pool, msg).await,
            "wecom" => self.wecom.send(pool, msg).await,
            "dingtalk" => self.dingtalk.send(pool, msg).await,
            other => Err(AppError::BadRequest(format!(
                "未知通道 {other}（支持 inapp/email/sms/wecom/dingtalk）"
            ))),
        }
    }
}
