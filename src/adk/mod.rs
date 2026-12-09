// ⚠️ **P4a 刀（分期表记 2026-11-20；落地提交 `dc76107` 的作者日期是 2026-11-27）**：这一族原来还挂着 `multiagent/`
// （`AgentTool`／`RouterSupervisor`／`HandoffSupervisor`／`HybridSupervisor`
// 那一族 —— ADK 1.x 时代的**多 agent 协调**）⇒ ⇒ **零消费方**
// （全仓十三个仓逐字量过：只有它自己内部互相引用）⇒ ⇒ 随旧引擎一起退休。
// ⇒ ⇒ 现在 `adk` 下面**只剩一个 agent 运行时**：`workflow/`（ADK 2.0 那一套）。
pub mod agent;
pub mod deep;
pub mod react;
pub mod runner;
pub mod state;
pub mod stream;
pub mod workflow;

pub use agent::{Agent, AgentError, AgentEvent, AgentInput, AgentOutput};
