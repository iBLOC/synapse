//! Workflow error type.

use thiserror::Error;

use crate::adk::workflow::event::RequestInput;

#[derive(Debug, Clone, Error)]
pub enum WorkflowError {
    #[error("node {node} failed: {message}")]
    NodeFailed { node: String, message: String },
    #[error("node {node} timed out after {ms}ms")]
    Timeout { node: String, ms: u64 },
    #[error("workflow interrupted: {0}")]
    Interrupt(RequestInput),
    #[error("unknown node: {0}")]
    UnknownNode(String),
    #[error("no route matched and no default branch declared for node {0}")]
    NoRouteMatched(String),
    #[error("ambiguous terminal nodes {0:?} — add a join node to merge them")]
    AmbiguousTerminal(Vec<String>),
    #[error("workflow has no terminal node")]
    NoTerminal,
    #[error("workflow validation failed: {0}")]
    Validation(String),
    #[error("workflow deadlocked: {0}")]
    Deadlock(String),
    /// The answer carries an **interrupt id** that this workflow is **not**
    /// waiting for — the id does not pair with the pending request.
    ///
    /// ⚠️ **为什么这是错而不是「忽略」**：官方口径是**按 id 配对**
    ///   （`ctx.ResumedInput(req.InterruptID)` ＝ 取**特定 id** 那条；官方
    ///   `ResumeEntry.interruptId` 逐字：*「The interrupt being answered.」*）
    ///   ⇒ ⇒ 回答一枚**不是这次提问**的 id ⇒ ⇒ **配不回对** ⇒ ⇒ 官方那一族
    ///   行为是「取不到」⇒ ⇒ 我们**明确报错**（不许默默跑下去 ⇒ ⇒ 那会
    ///   「跑得像成功、其实答的不是那一次」——失败长得像成功的同族）。
    #[error("resume id {given} does not answer the pending interrupt {expected}")]
    InterruptIdMismatch { given: String, expected: String },
}
