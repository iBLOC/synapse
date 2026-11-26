//! 官方 `platform` 包在我们这边的那一格 —— **「现在」与「id」可注入**。
//!
//! ⚠️ **官方一手**（`google/adk-go` main，commit `dfe94f9c…`，2026-11-19 取）
//!   `platform/time.go` 逐字：
//!   · `type TimeProvider func() time.Time`
//!   · `func WithTimeProvider(ctx context.Context, provider TimeProvider) context.Context`
//!   · `func Now(ctx context.Context) time.Time`
//!   `platform/uuid.go` 逐字：
//!   · `type UUIDProvider func() string`
//!   · `func WithUUIDProvider(ctx context.Context, provider UUIDProvider) context.Context`
//!   · `func NewUUID(ctx context.Context) string`
//!   官方 `session.NewEvent` 的注释逐字：
//!   *「The event ID and timestamp are obtained through the platform package,
//!   so a time or UUID provider installed on ctx … controls them. This lets
//!   callers such as workflow engines produce **deterministic, replay-safe
//!   events**.」*
//!
//! ⚠️ **形态差（诚实记账）**：官方靠 **ctx** 携带 provider（**隐式**）⇒ ⇒
//!   我们 Rust 侧**没有 ctx** ⇒ ⇒ 改用一个**显式**的 `Platform` 载体传 ⇒ ⇒
//!   **行为一致**（provider 可注入 ⇒ ⇒ deterministic／replay-safe）、
//!   **形态不同**（显式传 vs ctx 携带）⇒ ⇒ 「官方一致」这一族里，这一层
//!   对齐的是**语义**（可注入），不是**写法**（ctx）。
//!
//! ⚠️ **为什么这不是「自己发明的抽象」**：官方那个注释**逐字**说这个口子是
//!   为了 **deterministic, replay-safe events** ⇒ ⇒ 不装它 ⇒ ⇒ 同一个输入
//!   重放两遍 ⇒ ⇒ 得到**两串不同**的事件 id 与时间戳 ⇒ ⇒ 事件**不可 diff、
//!   不可回放、不可当金标准** ⇒ ⇒ 「跑得出来」但**对不上**。

use std::sync::Arc;

use chrono::{DateTime, Utc};

/// 官方 `platform.TimeProvider`（逐字：`func() time.Time`）。
pub type TimeProvider = Arc<dyn Fn() -> DateTime<Utc> + Send + Sync>;

/// 官方 `platform.UUIDProvider`（逐字：`func() string`）。
pub type UUIDProvider = Arc<dyn Fn() -> String + Send + Sync>;

/// 官方 `platform` 包的**载体**（官方靠 ctx 携带 ⇒ ⇒ 我们显式传）。
///
/// ⚠️ **默认档＝官方默认口径**：官方 `Now` 回落 `time.Now`、`NewUUID` 回落
///   `uuid.NewString` ⇒ ⇒ 我们默认也是**墙钟 ＋ 随机 UUID v4** ⇒ ⇒ 不注入
///   provider 的时候，行为与官方**逐字一致**。
#[derive(Clone)]
pub struct Platform {
    time: TimeProvider,
    uuid: UUIDProvider,
}

impl Platform {
    /// 默认档：**墙钟 ＋ 随机 UUID v4**（官方默认口径）。
    pub fn new() -> Self {
        Self {
            time: Arc::new(Utc::now),
            uuid: Arc::new(|| uuid::Uuid::new_v4().to_string()),
        }
    }

    /// 官方 `platform.WithTimeProvider`。
    ///
    /// ⚠️ **官方那一份是「装到 ctx 上」**（`WithTimeProvider(ctx, provider)`）
    ///   ⇒ ⇒ 我们这边是**挂在载体上**（`self`）⇒ ⇒ 形态差，语义同。
    pub fn with_time_provider(mut self, provider: TimeProvider) -> Self {
        self.time = provider;
        self
    }

    /// 官方 `platform.WithUUIDProvider`。
    pub fn with_uuid_provider(mut self, provider: UUIDProvider) -> Self {
        self.uuid = provider;
        self
    }

    /// 官方 `platform.Now`。
    pub fn now(&self) -> DateTime<Utc> {
        (self.time)()
    }

    /// 官方 `platform.NewUUID`。
    pub fn new_uuid(&self) -> String {
        (self.uuid)()
    }
}

impl Default for Platform {
    fn default() -> Self {
        Self::new()
    }
}
