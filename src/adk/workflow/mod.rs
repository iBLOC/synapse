//! ADK 2.0 Workflow Runtime — synapse's graph execution engine.
//!
//! This module is synapse's implementation of the ADK 2.0 execution model:
//! agents, tools, plain functions, human gates, dynamic orchestrators and
//! join barriers are all *nodes* in one graph, and the engine routes between
//! them explicitly.
//!
//! Compared with the pre-2.0 shape (a hierarchical `Agent` runner plus
//! `compose::graph`), the differences that matter are:
//!
//! | ADK 2.0 | here |
//! |---|---|
//! | `Workflow(edges=[...])` | [`Workflow`] + [`Workflow::chain`] / [`Workflow::route`] |
//! | router emits `Event(route=...)` | `Vec<String>` on [`NodeResult`] |
//! | `Default` catch-all sentinel | [`Route::default_route`] |
//! | `RetryConfig` per node | [`RetryConfig`] on [`NodeConfig`] |
//! | per-node `timeout` | [`NodeConfig::timeout`] |
//! | `RequestInput` + `rerun_on_resume` | [`HumanNode`] + [`NodeConfig::rerun_on_resume`] |
//! | `Event` with `nodeInfo`/`output`/`routes` | [`Event`] |
//! | dynamic node (`ctx.run_node`) | [`DynamicNode`] + [`DynamicCtx::run_node`] |
//! | `JoinNode` fan-in barrier | [`JoinNode`] |
//! | a graph is an agent | [`WorkflowAgent`] |

pub mod agent;
pub mod engine;
pub mod error;
pub mod event;
pub mod node;
/// 官方 `platform` 包 —— 「现在」与「id」**可注入**（deterministic／replay-safe）。
pub mod platform;
pub mod route;
pub mod state;

#[cfg(test)]
mod isolation_tests;
#[cfg(test)]
mod official_tests;
#[cfg(test)]
mod stream_tests;
#[cfg(test)]
mod tests;

pub use agent::WorkflowAgent;
pub use engine::{Checkpoint, Edge, EdgeStatus, EventSink, RunOutcome, Workflow};
pub use error::WorkflowError;
pub use event::{Event, EventActions, NodeInfo, RequestInput};
pub use node::{
    AgentNode, DynamicCtx, DynamicNode, FunctionNode, HumanNode, JoinNode, NodeConfig, NodeContext,
    NodeInput, NodeMap, NodeResult, RetryConfig, RouterNode, ToolNode, WorkflowNode,
};
pub use platform::{Platform, TimeProvider, UUIDProvider};
pub use route::Route;
pub use state::{WorkflowState, TEMP_PREFIX};

/// Convenience import of the names used most often.
pub mod prelude {
    pub use super::agent::WorkflowAgent;
    pub use super::engine::{Checkpoint, Edge, EdgeStatus, EventSink, RunOutcome, Workflow};
    pub use super::error::WorkflowError;
    pub use super::event::{Event, NodeInfo, RequestInput};
    pub use super::node::{
        AgentNode, DynamicCtx, DynamicNode, FunctionNode, HumanNode, JoinNode, NodeConfig,
        NodeContext, NodeInput, NodeMap, NodeResult, RetryConfig, RouterNode, ToolNode, WorkflowNode,
    };
    pub use super::platform::{Platform, TimeProvider, UUIDProvider};
    pub use super::route::Route;
    pub use super::state::{WorkflowState, TEMP_PREFIX};
}
