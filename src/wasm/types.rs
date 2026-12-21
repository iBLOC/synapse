//! **运行时配置与执行结果** —— 与平台无关 ⇒ ⇒ 真机实现与桩实现**共用同一份形状**。
//!
//! ⚠️ 为什么单独拆一份：受支持的 target 走 `runtime.rs`（真 wasmtime），
//!    不受支持的 target 走 `runtime_stub.rs`（桩）⇒ ⇒ 两边的**公开面必须同形**
//!    ⇒ ⇒ 形状放这里，两边各自 `pub use`。

/// 运行时配额：fuel（指令预算）／内存上限／栈上限。
#[derive(Debug, Clone)]
pub struct RuntimeConfig {
    pub fuel_limit: Option<u64>,
    pub memory_limit_mb: Option<u32>,
    pub max_stack_kb: Option<u32>,
}

impl Default for RuntimeConfig {
    fn default() -> Self {
        Self {
            fuel_limit: Some(10_000_000),
            memory_limit_mb: Some(128),
            max_stack_kb: Some(1024),
        }
    }
}

impl RuntimeConfig {
    pub fn strict() -> Self {
        Self {
            fuel_limit: Some(1_000_000),
            memory_limit_mb: Some(64),
            max_stack_kb: Some(512),
        }
    }

    pub fn permissive() -> Self {
        Self {
            fuel_limit: None,
            memory_limit_mb: Some(512),
            max_stack_kb: Some(4096),
        }
    }
}

/// 一次执行的结果。
#[derive(Debug, Clone)]
pub struct ExecutionResult {
    pub output: String,
    pub fuel_consumed: u64,
    pub memory_used_mb: u32,
    pub duration_ms: u64,
}
