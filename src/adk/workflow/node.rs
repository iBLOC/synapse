//! Workflow nodes — the ADK 2.0 node primitives.
//!
//! ADK 2.0 makes "everything is a node": agents, tools, plain functions,
//! human-input gates, dynamic orchestrators and join barriers all live in
//! the same graph and run on the same engine.

use std::collections::{BTreeMap, HashMap};
use std::fmt;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use serde_json::Value;

use crate::adk::workflow::error::WorkflowError;
use crate::adk::workflow::event::RequestInput;
use crate::adk::workflow::state::WorkflowState;

/// All nodes of a workflow, keyed by node id.
pub type NodeMap = HashMap<String, Arc<dyn WorkflowNode>>;

/// Boxed future returned by a node body.
pub type NodeFuture = Pin<Box<dyn Future<Output = Result<NodeResult, WorkflowError>> + Send>>;

/// Retry policy for a node — the ADK 2.0 `RetryConfig` equivalent.
#[derive(Clone)]
pub struct RetryConfig {
    /// Total attempts including the first one (ADK: `max_attempts`).
    pub max_attempts: u32,
    /// Delay before the first retry (ADK: `initial_delay`).
    pub initial_delay: Duration,
    /// Exponential backoff factor (official: `backoff_factor`; default 2.0).
    pub backoff_factor: f64,
    /// Optional predicate — ADK's `exceptions=[...]` list.
    pub should_retry: Option<Arc<dyn Fn(&WorkflowError) -> bool + Send + Sync>>,
}

impl fmt::Debug for RetryConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RetryConfig")
            .field("max_attempts", &self.max_attempts)
            .field("initial_delay", &self.initial_delay)
            .field("backoff_factor", &self.backoff_factor)
            .field("should_retry", &self.should_retry.is_some())
            .finish()
    }
}

impl RetryConfig {
    pub fn new(max_attempts: u32) -> Self {
        Self {
            max_attempts: max_attempts.max(1),
            initial_delay: Duration::from_millis(100),
            backoff_factor: 2.0,
            should_retry: None,
        }
    }
    pub fn with_initial_delay(mut self, d: Duration) -> Self {
        self.initial_delay = d;
        self
    }
    pub fn with_backoff_factor(mut self, m: f64) -> Self {
        self.backoff_factor = m;
        self
    }
    pub fn with_should_retry<F>(mut self, f: F) -> Self
    where
        F: Fn(&WorkflowError) -> bool + Send + Sync + 'static,
    {
        self.should_retry = Some(Arc::new(f));
        self
    }
    /// Delay before attempt `attempt + 1`.
    pub fn delay_for(&self, attempt: u32) -> Duration {
        let mult = self.backoff_factor.powi(attempt.saturating_sub(1) as i32);
        let ms = (self.initial_delay.as_millis() as f64) * mult;
        Duration::from_millis(ms.max(0.0).min(u64::MAX as f64) as u64)
    }
    /// May this error be retried on the given attempt number?
    pub fn allows(&self, err: &WorkflowError, attempt: u32) -> bool {
        if attempt >= self.max_attempts {
            return false;
        }
        match &self.should_retry {
            Some(f) => f(err),
            // An interrupt is a deliberate pause, never a transient failure.
            None => !matches!(err, WorkflowError::Interrupt(_)),
        }
    }
}

/// Per-node configuration — the ADK 2.0 `NodeConfig` equivalent.
#[derive(Debug, Clone)]
pub struct NodeConfig {
    pub name: String,
    /// Per-attempt timeout (ADK: `timeout`).
    pub timeout: Option<Duration>,
    /// Per-node retry policy (official: `retry_config` / Go's `RetryConfig`).
    pub retry_config: Option<RetryConfig>,
    /// `Some(true)` ⇒ re-entry on resume; `Some(false)`/None ⇒ handoff.
    pub rerun_on_resume: Option<bool>,
}

impl NodeConfig {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            timeout: None,
            retry_config: None,
            rerun_on_resume: None,
        }
    }
    pub fn with_timeout(&mut self, d: Duration) -> &mut Self {
        self.timeout = Some(d);
        self
    }
    pub fn with_retry_config(&mut self, r: RetryConfig) -> &mut Self {
        self.retry_config = Some(r);
        self
    }
    pub fn with_rerun_on_resume(&mut self, b: bool) -> &mut Self {
        self.rerun_on_resume = Some(b);
        self
    }
}

/// Context handed to a node body.
#[derive(Clone)]
pub struct NodeContext {
    pub node_id: String,
    /// 1-based attempt counter (ADK: `ctx.attempt_count`).
    pub attempt: u32,
    /// Shared workflow state (ADK: `ctx.state`).
    pub state: WorkflowState,
    pub run_id: String,
    /// All nodes of the workflow — dynamic nodes use it to run children.
    pub registry: Arc<NodeMap>,
}

impl NodeContext {
    pub fn state_get(&self, key: &str) -> Option<Value> {
        self.state.get(key)
    }
    pub fn state_set(&self, key: impl Into<String>, value: Value) {
        self.state.set(key, value);
    }
}

impl fmt::Debug for NodeContext {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("NodeContext")
            .field("node_id", &self.node_id)
            .field("attempt", &self.attempt)
            .field("run_id", &self.run_id)
            .finish()
    }
}

/// What a node produced.
#[derive(Debug, Clone, Default)]
pub struct NodeResult {
    pub output: Value,
    /// Routing values — ADK 2.0's `Event(route=...)`.
    pub routes: Vec<String>,
}

impl NodeResult {
    pub fn new(output: Value) -> Self {
        Self {
            output,
            routes: Vec::new(),
        }
    }
    pub fn with_route(mut self, route: impl Into<String>) -> Self {
        self.routes.push(route.into());
        self
    }
    pub fn with_routes<I, S>(mut self, routes: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.routes = routes.into_iter().map(Into::into).collect();
        self
    }
}

/// Input for a node: the outputs of its activated upstream nodes.
#[derive(Debug, Clone, Default)]
pub struct NodeInput {
    /// `upstream node id ⇒ its output`.
    pub upstream: BTreeMap<String, Value>,
}

impl NodeInput {
    /// A single upstream value (entry nodes get the workflow input).
    pub fn single(value: Value) -> Self {
        let mut upstream = BTreeMap::new();
        upstream.insert("__input__".to_string(), value);
        Self { upstream }
    }
    pub fn from_map(upstream: BTreeMap<String, Value>) -> Self {
        Self { upstream }
    }
    /// The value the node body receives: one upstream ⇒ that value,
    /// several ⇒ a `{upstream_id: value}` map.
    pub fn value(&self) -> Value {
        match self.upstream.len() {
            0 => Value::Null,
            1 => self.upstream.values().next().cloned().unwrap_or(Value::Null),
            _ => serde_json::to_value(&self.upstream).unwrap_or(Value::Null),
        }
    }
}

/// A node in the workflow graph.
#[async_trait]
pub trait WorkflowNode: Send + Sync {
    fn name(&self) -> &str;
    fn config(&self) -> &NodeConfig;
    async fn run(&self, ctx: NodeContext, input: NodeInput) -> Result<NodeResult, WorkflowError>;
}

// ── Function node ────────────────────────────────────────────────────────────

/// Wraps a plain async function as a node (ADK 2.0 `FunctionNode`).
pub struct FunctionNode {
    config: NodeConfig,
    #[allow(clippy::type_complexity)]
    body: Arc<dyn Fn(NodeContext, Value) -> NodeFuture + Send + Sync>,
}

impl FunctionNode {
    pub fn new<F, Fut>(name: impl Into<String>, body: F) -> Self
    where
        F: Fn(NodeContext, Value) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<Value, WorkflowError>> + Send + 'static,
    {
        let config = NodeConfig::new(name);
        let wrapped: Arc<dyn Fn(NodeContext, Value) -> NodeFuture + Send + Sync> =
            Arc::new(move |ctx: NodeContext, input: Value| {
                let fut = body(ctx, input);
                Box::pin(async move { fut.await.map(NodeResult::new) }) as NodeFuture
            });
        Self {
            config,
            body: wrapped,
        }
    }
    /// Mutable access to the node config (timeout / retry / resume mode).
    pub fn config_mut(&mut self) -> &mut NodeConfig {
        &mut self.config
    }
}

#[async_trait]
impl WorkflowNode for FunctionNode {
    fn name(&self) -> &str {
        &self.config.name
    }
    fn config(&self) -> &NodeConfig {
        &self.config
    }
    async fn run(&self, ctx: NodeContext, input: NodeInput) -> Result<NodeResult, WorkflowError> {
        (self.body)(ctx, input.value()).await
    }
}

// ── Tool node ────────────────────────────────────────────────────────────────

/// Runs a platform tool as a node (ADK 2.0 tool node).
pub struct ToolNode {
    config: NodeConfig,
    tool: Arc<dyn crate::tools::Tool>,
}

impl ToolNode {
    pub fn new(name: impl Into<String>, tool: Arc<dyn crate::tools::Tool>) -> Self {
        Self {
            config: NodeConfig::new(name),
            tool,
        }
    }
    pub fn config_mut(&mut self) -> &mut NodeConfig {
        &mut self.config
    }
}

#[async_trait]
impl WorkflowNode for ToolNode {
    fn name(&self) -> &str {
        &self.config.name
    }
    fn config(&self) -> &NodeConfig {
        &self.config
    }
    async fn run(&self, _ctx: NodeContext, input: NodeInput) -> Result<NodeResult, WorkflowError> {
        let out = self
            .tool
            .execute(input.value())
            .await
            .map_err(|e| WorkflowError::NodeFailed {
                node: self.config.name.clone(),
                message: e.to_string(),
            })?;
        let value = if out.is_error {
            Value::String(out.content.clone())
        } else {
            serde_json::from_str(&out.content).unwrap_or(Value::String(out.content.clone()))
        };
        Ok(NodeResult::new(value))
    }
}

// ── Agent node ───────────────────────────────────────────────────────────────

/// Runs an existing `Agent` as a node (ADK 2.0 agent node).
///
/// Our 1.x `Agent` trait speaks messages; the workflow data plane speaks
/// JSON values. This node bridges the two: the input value is rendered as
/// the user message, and the agent's reply becomes the node output.
pub struct AgentNode {
    config: NodeConfig,
    agent: Arc<dyn crate::adk::agent::Agent>,
}

impl AgentNode {
    pub fn new(name: impl Into<String>, agent: Arc<dyn crate::adk::agent::Agent>) -> Self {
        Self {
            config: NodeConfig::new(name),
            agent,
        }
    }
    pub fn config_mut(&mut self) -> &mut NodeConfig {
        &mut self.config
    }
}

fn value_to_text(value: &Value) -> String {
    match value {
        Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

fn message_to_value(message: &crate::schema::Message) -> Value {
    let v = serde_json::to_value(message).unwrap_or(Value::Null);
    if let Some(text) = v
        .get("content")
        .and_then(|c| c.get("text"))
        .and_then(|t| t.as_str())
    {
        return serde_json::from_str(text).unwrap_or_else(|_| Value::String(text.to_string()));
    }
    v
}

#[async_trait]
impl WorkflowNode for AgentNode {
    fn name(&self) -> &str {
        &self.config.name
    }
    fn config(&self) -> &NodeConfig {
        &self.config
    }
    async fn run(&self, _ctx: NodeContext, input: NodeInput) -> Result<NodeResult, WorkflowError> {
        use crate::adk::agent::{AgentInput, AgentOutput};
        use crate::schema::Message;

        let agent_input = AgentInput {
            messages: vec![Message::user(value_to_text(&input.value()))],
            enable_streaming: false,
        };
        let event = self.agent.run(agent_input).await.map_err(|e| WorkflowError::NodeFailed {
            node: self.config.name.clone(),
            message: e.to_string(),
        })?;
        if let Some(action) = &event.output.action {
            if let Some(interrupt) = &action.interrupted {
                return Err(WorkflowError::Interrupt(RequestInput::new(
                    interrupt.message.clone(),
                )));
            }
        }
        let output = match event.output {
            AgentOutput {
                message: Some(message),
                ..
            } => message_to_value(&message),
            _ => Value::Null,
        };
        Ok(NodeResult::new(output))
    }
}

// ── Human node ───────────────────────────────────────────────────────────────

/// Pauses the workflow and asks a human (ADK 2.0 human-input node).
pub struct HumanNode {
    config: NodeConfig,
    request: RequestInput,
}

impl HumanNode {
    pub fn new(name: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            config: NodeConfig::new(name),
            request: RequestInput::new(message),
        }
    }
    pub fn with_payload(mut self, payload: Value) -> Self {
        self.request = self.request.with_payload(payload);
        self
    }
    pub fn with_response_schema(mut self, schema: Value) -> Self {
        self.request = self.request.with_response_schema(schema);
        self
    }
    pub fn config_mut(&mut self) -> &mut NodeConfig {
        &mut self.config
    }
}

#[async_trait]
impl WorkflowNode for HumanNode {
    fn name(&self) -> &str {
        &self.config.name
    }
    fn config(&self) -> &NodeConfig {
        &self.config
    }
    async fn run(&self, _ctx: NodeContext, _input: NodeInput) -> Result<NodeResult, WorkflowError> {
        Err(WorkflowError::Interrupt(self.request.clone()))
    }
}

// ── Join node ────────────────────────────────────────────────────────────────

/// Fan-in barrier: waits for every upstream and merges their outputs
/// (ADK 2.0 `JoinNode`).
pub struct JoinNode {
    config: NodeConfig,
}

impl JoinNode {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            config: NodeConfig::new(name),
        }
    }
    pub fn config_mut(&mut self) -> &mut NodeConfig {
        &mut self.config
    }
}

#[async_trait]
impl WorkflowNode for JoinNode {
    fn name(&self) -> &str {
        &self.config.name
    }
    fn config(&self) -> &NodeConfig {
        &self.config
    }
    async fn run(&self, _ctx: NodeContext, input: NodeInput) -> Result<NodeResult, WorkflowError> {
        let merged = serde_json::to_value(&input.upstream).unwrap_or(Value::Null);
        Ok(NodeResult::new(merged))
    }
}


// ── Router node ──────────────────────────────────────────────────────────────

/// Boxed future for a router body.
pub type RouterFuture = Pin<Box<dyn Future<Output = Result<NodeResult, WorkflowError>> + Send>>;

/// A node that emits routing values (ADK 2.0's router node).
///
/// The body returns the node output plus the route values; the engine picks
/// the outgoing branches whose matcher accepts one of those values.
pub struct RouterNode {
    config: NodeConfig,
    #[allow(clippy::type_complexity)]
    body: Arc<dyn Fn(NodeContext, Value) -> RouterFuture + Send + Sync>,
}

impl RouterNode {
    pub fn new<F, Fut>(name: impl Into<String>, body: F) -> Self
    where
        F: Fn(NodeContext, Value) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<(Value, Vec<String>), WorkflowError>> + Send + 'static,
    {
        let config = NodeConfig::new(name);
        let wrapped: Arc<dyn Fn(NodeContext, Value) -> RouterFuture + Send + Sync> =
            Arc::new(move |ctx: NodeContext, input: Value| {
                let fut = body(ctx, input);
                Box::pin(async move {
                    fut.await
                        .map(|(output, routes)| NodeResult { output, routes })
                }) as RouterFuture
            });
        Self {
            config,
            body: wrapped,
        }
    }
    pub fn config_mut(&mut self) -> &mut NodeConfig {
        &mut self.config
    }
}

#[async_trait]
impl WorkflowNode for RouterNode {
    fn name(&self) -> &str {
        &self.config.name
    }
    fn config(&self) -> &NodeConfig {
        &self.config
    }
    async fn run(&self, ctx: NodeContext, input: NodeInput) -> Result<NodeResult, WorkflowError> {
        (self.body)(ctx, input.value()).await
    }
}

// ── Dynamic node ─────────────────────────────────────────────────────────────

/// Context for a dynamic orchestrator body (ADK 2.0 `ctx.run_node`).
pub struct DynamicCtx {
    ctx: NodeContext,
}

impl DynamicCtx {
    pub fn node_context(&self) -> &NodeContext {
        &self.ctx
    }
    /// Run a child node. Children already finished (recorded in the shared
    /// state) are **skipped** — this is ADK 2.0's automatic checkpointing.
    pub async fn run_node(&mut self, id: &str, input: Value) -> Result<Value, WorkflowError> {
        let state_key = format!("{}::child::{}", self.ctx.node_id, id);
        if let Some(done) = self.ctx.state.get(&state_key) {
            return Ok(done);
        }
        let node = self
            .ctx
            .registry
            .get(id)
            .cloned()
            .ok_or_else(|| WorkflowError::UnknownNode(id.to_string()))?;
        let child_ctx = NodeContext {
            node_id: id.to_string(),
            attempt: 1,
            state: self.ctx.state.clone(),
            run_id: self.ctx.run_id.clone(),
            registry: self.ctx.registry.clone(),
        };
        let result = node.run(child_ctx, NodeInput::single(input)).await?;
        self.ctx.state.set(state_key, result.output.clone());
        Ok(result.output)
    }
}

/// Host-language orchestrator (ADK 2.0 dynamic workflow node).
pub struct DynamicNode {
    config: NodeConfig,
    #[allow(clippy::type_complexity)]
    body: Arc<dyn Fn(DynamicCtx) -> NodeFuture + Send + Sync>,
}

impl DynamicNode {
    pub fn new<F, Fut>(name: impl Into<String>, body: F) -> Self
    where
        F: Fn(DynamicCtx) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<Value, WorkflowError>> + Send + 'static,
    {
        let config = NodeConfig::new(name);
        let wrapped: Arc<dyn Fn(DynamicCtx) -> NodeFuture + Send + Sync> =
            Arc::new(move |ctx: DynamicCtx| {
                let fut = body(ctx);
                Box::pin(async move { fut.await.map(NodeResult::new) }) as NodeFuture
            });
        Self {
            config,
            body: wrapped,
        }
    }
    pub fn config_mut(&mut self) -> &mut NodeConfig {
        &mut self.config
    }
}

#[async_trait]
impl WorkflowNode for DynamicNode {
    fn name(&self) -> &str {
        &self.config.name
    }
    fn config(&self) -> &NodeConfig {
        &self.config
    }
    async fn run(&self, ctx: NodeContext, _input: NodeInput) -> Result<NodeResult, WorkflowError> {
        (self.body)(DynamicCtx { ctx }).await
    }
}
