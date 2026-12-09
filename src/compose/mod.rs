//! **compose** —— 只剩**共享的流式内核**那一半。
//!
//! ⚠️ **P4a 刀（分期表记 2026-11-20；落地提交 `dc76107` 的作者日期是 2026-11-27）**：这一族原来还装着**旧的 BSP 图引擎**
//! （`graph`／`tool_node`／`chain`／`node` ＋ `state`／`checkpoint`）⇒ ⇒
//! 那些面**零消费方**（全仓十三个仓逐字量过）⇒ ⇒ 随 ADK 2.0 的新引擎
//! （`crate::adk::workflow`）一起退休。
//!
//! ⇒ ⇒ **留下来的是 `runnable`** —— 它的 `Context`／`StreamReader`／
//! `StreamWriter` 是**活的**（provider／tool／transport／stream／llm 那一族
//! 都在用）⇒ ⇒ **旧引擎删得掉，流式内核删不得**。
//!
//! ⚠️ **旧名的坑**：`compose` 曾经导出过一个也叫 `Workflow` 的类型
//! （旧 BSP 图引擎那张图）⇒ ⇒ 与新引擎的 `adk::workflow::Workflow`
//! **同名不同义** ⇒ ⇒ 那一枚已经随 `graph` 一起退休 ⇒ ⇒ 现在 `Workflow`
//! 这个名字**只有一个含义**。
pub mod runnable;

pub use runnable::{
    channel, Context, Runnable, RunnableError, RunnableResult, StreamReader, StreamWriter,
};
