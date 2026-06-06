//! 站内通知实时推送总线：进程内 broadcast，载荷为「有新通知的用户 id」。
//!
//! 发布方：任何写入 `sys_notification` 的路径（`NotificationService::create` 与
//! oa-integ 的 `InAppChannel`）在写库成功后 `notify_user(uid)`。
//! 订阅方：`/api/v1/system/notifications/stream` SSE 端点按本人 uid 过滤后，
//! 每次都从 DB 重算未读数再推送（DB 为权威，事件本身只是「该刷新了」的信号）。
//!
//! 单进程内有效；多实例部署需换 Redis pub/sub 之类的跨进程总线（当前单体足够）。
use tokio::sync::broadcast;

/// 通道容量：积压超过此值时慢订阅者会收到 `Lagged`。因订阅端每次都从 DB 重算未读数，
/// 丢的只是「有更新」的提示而非数据本身，故 Lagged 无害——照常重算一次即可。
const CHANNEL_CAPACITY: usize = 1024;

/// 实时通知总线（可克隆，克隆体内部共享同一 broadcast 通道）。
#[derive(Clone)]
pub struct Notifier {
    tx: broadcast::Sender<i64>,
}

impl Notifier {
    pub fn new() -> Self {
        let (tx, _rx) = broadcast::channel(CHANNEL_CAPACITY);
        Self { tx }
    }

    /// 通知「用户 `user_id` 有新站内信」。无订阅者时 `send` 返回 Err 属正常，静默忽略。
    pub fn notify_user(&self, user_id: i64) {
        let _ = self.tx.send(user_id);
    }

    /// 订阅总线，得到一个接收端（每个 SSE 连接一个）。
    pub fn subscribe(&self) -> broadcast::Receiver<i64> {
        self.tx.subscribe()
    }
}

impl Default for Notifier {
    fn default() -> Self {
        Self::new()
    }
}
