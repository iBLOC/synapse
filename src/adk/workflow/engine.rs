//! The ADK 2.0 workflow engine.
//!
//! One engine drives everything: plain functions, agents, tools, human gates,
//! dynamic orchestrators and join barriers. The three things the previous
//! engine (synapse `compose::graph`) got wrong are fixed here:
//!
//! 1. **Routing really routes.** A routed edge is *activated* only when the
//!    source emitted a matching route value; every other branch is *skipped*.
//!    The old engine reported `Null` to the losing branches but never
//!    `mark_done`-ed them, so both branches ran.
//! 2. **A skipped branch does not block.** A node whose upstream edges are
//!    all skipped is skipped itself, and its own outgoing edges are skipped
//!    in turn — the skip propagates.
//! 3. **The final output is deterministic.** It is the output of the one
//!    terminal node that actually ran; several running terminals are an
//!    error (add a join node) instead of "last predecessor of a HashMap".

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::Arc;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio::time::timeout;

use crate::adk::workflow::error::WorkflowError;
use crate::adk::workflow::event::{Event, NodeInfo, RequestInput};
use crate::adk::workflow::node::{NodeContext, NodeInput, NodeMap, NodeResult, WorkflowNode};
use crate::adk::workflow::platform::Platform;
use crate::adk::workflow::route::Route;
use crate::adk::workflow::state::WorkflowState;

/// Lifecycle of one edge.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EdgeStatus {
    /// The source finished and this branch was selected.
    Activated,
    /// The source finished but this branch was not selected.
    Skipped,
}

/// One edge of the workflow graph.
#[derive(Debug, Clone)]
pub struct Edge {
    pub from: String,
    pub to: String,
    /// `None` ⇒ unconditional (chain) edge. `Some(m)` ⇒ routed edge.
    pub matcher: Option<Route>,
}

impl Edge {
    pub fn chain(from: impl Into<String>, to: impl Into<String>) -> Self {
        Self {
            from: from.into(),
            to: to.into(),
            matcher: None,
        }
    }
    pub fn routed(from: impl Into<String>, to: impl Into<String>, matcher: Route) -> Self {
        Self {
            from: from.into(),
            to: to.into(),
            matcher: Some(matcher),
        }
    }
    fn key(&self) -> String {
        format!("{}->{}", self.from, self.to)
    }
}

/// A checkpoint — everything needed to resume a paused workflow.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Checkpoint {
    pub workflow_name: String,
    pub done: Vec<String>,
    pub outputs: BTreeMap<String, Value>,
    pub routes: BTreeMap<String, Vec<String>>,
    pub edges: BTreeMap<String, EdgeStatus>,
    pub state: BTreeMap<String, Value>,
    /// State scopes (ADK 2.0 `isolationScope`) — one entry per branch scope.
    #[serde(default)]
    pub scopes: BTreeMap<String, ScopeSnapshot>,
    /// Node id ⇒ scope id.
    #[serde(default)]
    pub scope_of: BTreeMap<String, String>,
    pub interrupted_node: String,
    pub pending_input: RequestInput,
}

/// One scope's snapshot — the state a branch carried.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ScopeSnapshot {
    #[serde(default)]
    pub parent: Option<String>,
    #[serde(default)]
    pub state: BTreeMap<String, Value>,
}

/// An event sink — the engine's **streaming outlet**.
///
/// ADK 2.0 emits events **as the run progresses**. The pre-2.0 engine only
/// collected them into a `Vec` and handed the whole batch back when the run
/// ended ⇒ ⇒ a consumer that needs progress (the AG-UI event stream, the
/// A2A stream) had **no way in** ⇒ ⇒ this sink is that way in.
pub type EventSink = Arc<dyn Fn(Event) + Send + Sync>;

/// The outcome of a run (or a resume).
#[derive(Debug, Clone)]
pub enum RunOutcome {
    Completed {
        output: Value,
        events: Vec<Event>,
    },
    Interrupted {
        request: RequestInput,
        checkpoint: Checkpoint,
        events: Vec<Event>,
    },
}

/// ADK 2.0 `isolationScope` — how parallel branches share state.
///
/// ADK 2.0 (Go 2.0 announcement, verbatim): *"isolate parallel branches so
/// one branch's chatter never leaks into another's LLM prompt history"*.
/// `Shared` is the 1.x behaviour (one state map for the whole run);
/// `Branch` gives every fan-out branch its own state scope, so a write
/// inside one branch is invisible to its siblings. A join node merges the
/// branch scopes it joins back into their common parent scope.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum IsolationMode {
    /// One shared state map (the pre-2.0 behaviour).
    Shared,
    /// One state scope per parallel branch.
    Branch,
}

/// The scope every node lives in when there is no isolation.
pub const ROOT_SCOPE: &str = "root";

/// A state scope — one branch's private view of the workflow state.
#[derive(Debug, Clone)]
struct ScopeState {
    id: String,
    parent: Option<String>,
    state: WorkflowState,
}

/// The workflow graph plus its nodes.
pub struct Workflow {
    pub name: String,
    pub nodes: NodeMap,
    /// ADK 2.0 `isolationScope` — default `Shared` (one state map).
    pub isolation: IsolationMode,
    /// Insertion order of node ids — the engine uses it for deterministic
    /// scheduling and for reporting ambiguous terminals.
    pub node_order: Vec<String>,
    pub edges: Vec<Edge>,
    /// Explicit entry nodes (ADK 2.0's `START`). When empty, every node
    /// without incoming edges is treated as an entry — but a workflow that
    /// uses dynamic nodes should declare its entries explicitly, otherwise a
    /// child node would also be run as a top-level entry.
    pub entries: Vec<String>,
    /// Explicit terminal node (when the graph has several running terminals).
    pub terminal: Option<String>,
    /// ⚠️ **官方 `invocationId`** —— 官方口径（逐字）：*「history is attributed
    ///   to a run by invocation ID, not by this name」* ⇒ ⇒ 这一枚 id 是
    ///   **「本次运行」**的标识 ⇒ ⇒ 事件上的 `invocationId` 必须**一次 run 一枚**
    ///   ⇒ ⇒ 宿主系统**已经有自己的 run id** 时（端脑的 `execution_id`）⇒ ⇒
    ///   让它**进来** ⇒ ⇒ 引擎发的与宿主自己补的事件**是同一枚** ⇒ ⇒ 官方
    ///   消费者按 invocationId 归并历史时**不会把一次运行劈成两半**。
    pub invocation_id: Option<String>,
    /// ⚠️ **官方 `platform`** —— 「现在」与「id」的**可注入**来源 ⇒ ⇒ 官方那段
    ///   注释逐字说这个口子是为了 *deterministic, replay-safe events* ⇒ ⇒ 注入
    ///   ⇒ ⇒ 同一个输入重放两遍 ⇒ ⇒ 得到**逐字相同**的一串事件。
    pub platform: Platform,
}

impl Workflow {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            isolation: IsolationMode::Shared,
            nodes: HashMap::new(),
            node_order: Vec::new(),
            edges: Vec::new(),
            entries: Vec::new(),
            terminal: None,
            invocation_id: None,
            platform: Platform::new(),
        }
    }

    /// Declare an entry node (ADK 2.0's `START`).
    pub fn entry(&mut self, id: &str) -> &mut Self {
        if !self.entries.iter().any(|e| e == id) {
            self.entries.push(id.to_string());
        }
        self
    }

    pub fn add_node(&mut self, id: impl Into<String>, node: Arc<dyn WorkflowNode>) -> &mut Self {
        let id = id.into();
        if !self.nodes.contains_key(&id) {
            self.node_order.push(id.clone());
        }
        self.nodes.insert(id, node);
        self
    }

    /// Unconditional chain: `a -> b -> c`.
    pub fn chain(&mut self, ids: &[&str]) -> &mut Self {
        for pair in ids.windows(2) {
            self.edges.push(Edge::chain(pair[0], pair[1]));
        }
        self
    }

    pub fn link(&mut self, from: &str, to: &str) -> &mut Self {
        self.edges.push(Edge::chain(from, to));
        self
    }

    /// Routed branches: `router -> {BUG: a, OTHER: b}`.
    pub fn route(&mut self, from: &str, branches: Vec<(Route, &str)>) -> &mut Self {
        for (matcher, to) in branches {
            self.edges.push(Edge::routed(from, to, matcher));
        }
        self
    }

    /// Catch-all branch — 官方那个 **`Default` 哨兵**（官方**没有**「兜底路由」
    /// 那个字符串常量 ⇒ ⇒ 兜底是一条**边**，不是一个字符串）。
    pub fn default_route(&mut self, from: &str, to: &str) -> &mut Self {
        self.edges.push(Edge::routed(from, to, Route::default_route()));
        self
    }

    /// Set the isolation mode (ADK 2.0 `isolationScope`).
    pub fn with_isolation(&mut self, mode: IsolationMode) -> &mut Self {
        self.isolation = mode;
        self
    }

    /// Set the **official `invocationId`** for this workflow's runs.
    ///
    /// ⚠️ 官方口径（逐字）：*「history is attributed to a run by invocation ID,
    ///   not by this name」* ⇒ ⇒ **不设** ⇒ ⇒ 引擎**每次 run 自己生成一枚**
    ///   （一次 run 一枚 ⇒ ⇒ 官方消费者按它归并历史是对得上的）；**设了** ⇒ ⇒
    ///   宿主的 run id 与引擎的**逐字一致** ⇒ ⇒ 宿主页自己补的事件（不在引擎
    ///   那个出口上的）也**归到同一枚** ⇒ ⇒ 「一次运行」在官方消费者眼里
    ///   **只有一次**（不然就是**形状对了语义错了**的同族）。
    pub fn with_invocation_id(&mut self, id: impl Into<String>) -> &mut Self {
        self.invocation_id = Some(id.into());
        self
    }

    /// 装上官方那个 `platform`（时间／UUID 的 **provider**）。
    ///
    /// ⚠️ 官方那一份是「装到 **ctx** 上」（`platform.WithTimeProvider(ctx, p)`）
    ///   ⇒ ⇒ 我们这边挂在**运行载体**上 ⇒ ⇒ 形态差，语义同 ⇒ ⇒ 官方那段
    ///   注释说的 *deterministic, replay-safe events* 在我们这边**也成立**。
    pub fn with_platform(&mut self, platform: Platform) -> &mut Self {
        self.platform = platform;
        self
    }

    /// The `invocationId` this run's events carry (官方那一枚).
    fn invocation_id_for_run(&self) -> String {
        self.invocation_id
            .clone()
            .unwrap_or_else(|| uuid::Uuid::new_v4().to_string())
    }

    pub fn with_terminal(&mut self, id: &str) -> &mut Self {
        self.terminal = Some(id.to_string());
        self
    }

    pub fn validate(&self) -> Result<(), WorkflowError> {
        if self.nodes.is_empty() {
            return Err(WorkflowError::Validation("workflow has no nodes".into()));
        }
        for edge in &self.edges {
            if !self.nodes.contains_key(&edge.from) {
                return Err(WorkflowError::Validation(format!(
                    "edge source '{}' is not a node",
                    edge.from
                )));
            }
            if !self.nodes.contains_key(&edge.to) {
                return Err(WorkflowError::Validation(format!(
                    "edge target '{}' is not a node",
                    edge.to
                )));
            }
        }
        Ok(())
    }

    /// The nodes that actually take part in a run: the declared entries
    /// (or every node without incoming edges when no entry is declared) plus
    /// everything reachable from them. Nodes outside that set — e.g. a child
    /// used only by a dynamic node — never run.
    pub fn active_nodes(&self) -> Vec<String> {
        let seeds: Vec<String> = if self.entries.is_empty() {
            self.node_order
                .iter()
                .filter(|id| !self.edges.iter().any(|e| &e.to == *id))
                .cloned()
                .collect()
        } else {
            self.entries.clone()
        };
        let mut active: BTreeSet<String> = BTreeSet::new();
        let mut queue: Vec<String> = Vec::new();
        for seed in seeds {
            if self.nodes.contains_key(&seed) && active.insert(seed.clone()) {
                queue.push(seed);
            }
        }
        while let Some(current) = queue.pop() {
            for edge in self.edges.iter().filter(|e| e.from == current) {
                if active.insert(edge.to.clone()) {
                    queue.push(edge.to.clone());
                }
            }
        }
        self.node_order
            .iter()
            .filter(|id| active.contains(*id))
            .cloned()
            .collect()
    }

    /// Run the workflow from the start.
    pub async fn run(&self, input: Value) -> Result<RunOutcome, WorkflowError> {
        self.run_with_sink(input, None).await
    }

    /// Run the workflow from the start, **streaming the events out** as they
    /// happen.
    ///
    /// ⚠️ **为什么要有这一格**：ADK 2.0 的事件是**发生时**就有的；2.0 之前
    /// 的引擎只把它们攒进一个 `Vec`，等 run 结束才交出去 ⇒ ⇒ 消费者
    /// （AG-UI 的事件流／A2A 的流）**拿不到中间态** ⇒ ⇒ 这一格就是那个出口。
    pub async fn run_with_sink(
        &self,
        input: Value,
        sink: Option<EventSink>,
    ) -> Result<RunOutcome, WorkflowError> {
        self.validate()?;
        let state = WorkflowState::new();
        let mut rs = RunState::new(input, state);
        // ⚠️ **官方 `invocationId`** —— 这一次 run 的那一枚（调用方指定了就用
        //   它；没指定就引擎自己生成 ⇒ ⇒ **一次 run 一枚**）。
        rs.run_id = self.invocation_id_for_run();
        self.drive(&mut rs, sink).await
    }

    /// Resume a paused workflow with the human's answer.
    pub async fn resume(
        &self,
        checkpoint: Checkpoint,
        user_input: Value,
    ) -> Result<RunOutcome, WorkflowError> {
        self.resume_with_sink(checkpoint, user_input, None).await
    }

    /// Resume a paused workflow **answering a specific interrupt** — the
    /// official, id-paired way (ADK 2.0).
    ///
    /// ⚠️ **为什么多一个入口**：官方口径逐字（`workflow/state.go`）——
    ///   `NodeState.ResumedInputs` ＝ *「accumulates response payloads …
    ///   **keyed by its InterruptID**」*，节点侧取的是
    ///   `ctx.ResumedInput(req.InterruptID)`（**按 id 取**）⇒ ⇒ **id 是配对的
    ///   钥匙**，不是装饰 ⇒ ⇒ 而 [`Self::resume`]（不带 id）**不看 id** ⇒ ⇒
    ///   回答一枚**别的**提问也会照跑 ⇒ ⇒ 「跑得像成功、其实答的不是那一次」。
    ///
    /// ⚠️ **这一格与官方的差别（如实记账）**：官方是「**新 run** ＋ 按 id 归档」
    ///   （`RunState` 逐字：*「It is not carried across turns … a resume turn
    ///   rebuilds it by scanning session event history」*）⇒ ⇒ 我们仍是
    ///   「**同 run 续跑 checkpoint**」⇒ ⇒ 这一刀**只**把 id 变成**真钥匙**
    ///   （配不上 ⇒ ⇒ **明确报错**），**不**换那套续跑模型（那是更大的
    ///   产品决策：R2❺）。
    ///
    /// ⚠️ **配不上为什么报错而不是忽略**：官方那一族的行为是「按 id 取，取不到
    ///   ⇒ 没有回答」⇒ ⇒ 节点会**再问一次**；我们这边**没有**那条
    ///   「再问一次」的路径 ⇒ ⇒ 默默跑下去就是「**假装答对了**」⇒ ⇒
    ///   **失败长得像成功**的同族 ⇒ ⇒ 明确报错。
    pub async fn resume_answering(
        &self,
        checkpoint: Checkpoint,
        interrupt_id: &str,
        answer: Value,
    ) -> Result<RunOutcome, WorkflowError> {
        let expected = checkpoint.pending_input.interrupt_id.clone();
        // ⚠️ **空 id ⇒ 不许配**：官方 `ResumeEntry.interruptId` 是**必填**
        //   ⇒ ⇒ 空 = 客户端没说清在回答哪一次 ⇒ ⇒ 配不上 ⇒ ⇒ 报错。
        if expected.is_empty() {
            return Err(WorkflowError::InterruptIdMismatch {
                given: interrupt_id.to_string(),
                expected: "(none pending)".to_string(),
            });
        }
        if interrupt_id != expected {
            return Err(WorkflowError::InterruptIdMismatch {
                given: interrupt_id.to_string(),
                expected,
            });
        }
        self.resume_with_sink(checkpoint, answer, None).await
    }

    /// Resume a paused workflow, **streaming the events out** as they happen.
    pub async fn resume_with_sink(
        &self,
        checkpoint: Checkpoint,
        user_input: Value,
        sink: Option<EventSink>,
    ) -> Result<RunOutcome, WorkflowError> {
        self.validate()?;
        if checkpoint.workflow_name != self.name {
            return Err(WorkflowError::Validation(format!(
                "checkpoint belongs to workflow '{}', not '{}'",
                checkpoint.workflow_name, self.name
            )));
        }
        let mut rs = RunState::from_checkpoint(checkpoint);
        // ⚠️ **官方 `invocationId`** —— 我们是「同一个 run 续跑」⇒ ⇒ 与原来
        //   那次 run **同一枚**（调用方指定了就用同一枚）。
        rs.run_id = self.invocation_id_for_run();
        let interrupted = rs.interrupted_node.clone();
        let node = self
            .nodes
            .get(&interrupted)
            .cloned()
            .ok_or_else(|| WorkflowError::UnknownNode(interrupted.clone()))?;
        let rerun = node.config().rerun_on_resume.unwrap_or(false);
        if rerun {
            // Re-entry: the node body runs again, and already-finished
            // children are replayed from their state instead of re-running.
            rs.done.remove(&interrupted);
            rs.input_overrides.insert(interrupted.clone(), user_input);
        } else {
            // Handoff: the reply becomes the interrupted node's output and
            // flows to its successor; the node itself does not run again.
            rs.outputs.insert(interrupted.clone(), user_input);
            rs.routes.insert(interrupted.clone(), Vec::new());
            rs.done.insert(interrupted.clone());
        }
        self.drive(&mut rs, sink).await
    }

    /// The engine loop.
    async fn drive(
        &self,
        rs: &mut RunState,
        sink: Option<EventSink>,
    ) -> Result<RunOutcome, WorkflowError> {
        let registry = Arc::new(self.nodes.clone());
        if rs.active.is_empty() {
            rs.active = self.active_nodes();
        }
        if rs.active.is_empty() {
            return Err(WorkflowError::Deadlock(
                "no reachable entry node — declare one with Workflow::entry()".into(),
            ));
        }
        loop {
            self.resolve_edges(rs);

            let runnable = self.runnable(rs);
            if runnable.is_empty() {
                if rs.finished(&rs.active.clone()) {
                    break;
                }
                let pending: Vec<String> = self
                    .edges
                    .iter()
                    .filter(|e| !rs.edge_status.contains_key(&e.key()))
                    .map(|e| e.key())
                    .collect();
                return Err(WorkflowError::Deadlock(format!(
                    "no runnable node; unresolved edges: {pending:?}"
                )));
            }

            // Run the ready wave. Nodes are independent, so they run
            // concurrently; results are collected in declaration order so the
            // outcome stays deterministic.
            // ADK 2.0 `isolationScope`: every node of this wave gets its
            // state scope **before** it runs.
            self.assign_scopes(rs, &runnable);

            let mut spawned: Vec<(String, Arc<dyn WorkflowNode>, NodeContext, NodeInput)> = Vec::new();
            for id in &runnable {
                let node = self
                    .nodes
                    .get(id)
                    .cloned()
                    .ok_or_else(|| WorkflowError::UnknownNode(id.clone()))?;
                let scope = rs
                    .scope_of
                    .get(id)
                    .cloned()
                    .unwrap_or_else(|| ROOT_SCOPE.to_string());
                let scope_state = rs
                    .scopes
                    .get(&scope)
                    .map(|s| s.state.clone())
                    .unwrap_or_else(|| rs.state.clone());
                let ctx = NodeContext {
                    node_id: id.clone(),
                    attempt: 1,
                    state: scope_state,
                    run_id: rs.run_id.clone(),
                    registry: registry.clone(),
                };
                let input = self.node_input(id, rs);
                spawned.push((id.clone(), node, ctx, input));
            }

            // Nodes that share a scope run **sequentially** (declaration
            // order) ⇒ ⇒ a same-scope write is deterministic; different
            // scopes run concurrently ⇒ ⇒ that is the parallelism, and
            // that is exactly what the isolation keeps apart.
            let mut groups: Vec<(
                String,
                Vec<(String, Arc<dyn WorkflowNode>, NodeContext, NodeInput)>,
            )> = Vec::new();
            for item in spawned {
                let scope = rs
                    .scope_of
                    .get(&item.0)
                    .cloned()
                    .unwrap_or_else(|| ROOT_SCOPE.to_string());
                match groups.iter_mut().find(|(s, _)| *s == scope) {
                    Some((_, list)) => list.push(item),
                    None => groups.push((scope, vec![item])),
                }
            }

            let mut handles = Vec::new();
            for (_scope, items) in groups {
                let ids: Vec<String> = items.iter().map(|(id, _, _, _)| id.clone()).collect();
                handles.push((
                    ids,
                    tokio::spawn(async move {
                        let mut out = Vec::new();
                        for (id, node, ctx, input) in items {
                            let r = run_node_with_policy(node, ctx, input).await;
                            out.push((id, r));
                        }
                        out
                    }),
                ));
            }

            let mut results: Vec<(String, Result<NodeResult, WorkflowError>, u32)> = Vec::new();
            for (ids, handle) in handles {
                match handle.await {
                    Ok(items) => {
                        for (id, r) in items {
                            match r {
                                Ok((res, attempt)) => results.push((id, Ok(res), attempt)),
                                Err(err) => results.push((id, Err(err), 1)),
                            }
                        }
                    }
                    Err(join) => {
                        let failed = ids.first().cloned().unwrap_or_else(|| "scope".to_string());
                        results.push((
                            failed.clone(),
                            Err(WorkflowError::NodeFailed {
                                node: failed,
                                message: format!("node panicked: {join}"),
                            }),
                            1,
                        ))
                    }
                }
            }

            // Deterministic order: declaration order.
            let order: HashMap<&String, usize> = self
                .node_order
                .iter()
                .enumerate()
                .map(|(i, id)| (id, i))
                .collect();
            results.sort_by_key(|(id, _, _)| order.get(id).copied().unwrap_or(usize::MAX));

            // ⚠️ **第几次尝试不再上线**：官方的事件上没有这个字段（官方把
            //   它放在**运行记账**里：`NodeState.Attempt`）⇒ ⇒ 节点自己拿得到
            //   （`ctx.attempt`），事件上不再冒充官方。
            for (id, result, _attempt) in results {
                match result {
                    Ok(res) => {
                        rs.outputs.insert(id.clone(), res.output.clone());
                        rs.routes.insert(id.clone(), res.routes.clone());
                        rs.done.insert(id.clone());
                        // ⚠️ **官方 `NewEvent` 的形状**：出厂就带那四样
                        //   （`id`／`timestamp`／`invocationId`／`actions`）⇒ ⇒
                        //   官方消费者读到的是**真值**而不是零值 ⇒ ⇒ 而
                        //   adk-python 侧 `actions` 的两个 dict 是
                        //   **non-Optional** ⇒ ⇒ 缺席＝整条事件被带走。
                        let event = Event {
                            node_info: NodeInfo::new(id.clone()),
                            output: Some(res.output),
                            // ⚠️ 官方 `routes` 是 **`[]string`** ⇒ ⇒ 路由值**本来就是**
                            //   官方那枚字符串（产出侧与匹配侧都是它 ⇒ ⇒ 不再有一层
                            //   「类型化的路由值」要在上线前转换）。
                            routes: res.routes.clone(),
                            isolation_scope: self.scope_id_of(rs, &id),
                            requested_input: None,
                            ..Event::new_with(&self.platform, rs.run_id.clone(), self.node_name(&id))
                        };
                        // ⚠️ **事件出口**：先交给 sink（消费者**当场**能看见），
                        // 再攒进 run 的事件表（结束后仍可整批取回）。
                        if let Some(sink) = &sink {
                            sink(event.clone());
                        }
                        rs.events.push(event);
                    }
                    Err(WorkflowError::Interrupt(request)) => {
                        // ⚠️ 官方口径：`interruptId` **必填**，而且留空时由
                        //   **引擎填一枚新 UUID**（推荐默认）⇒ ⇒ 我们在这里填
                        //   ⇒ ⇒ 事件、checkpoint、调用方拿到的是**同一枚 id**
                        //   ⇒ ⇒ 「谁回答了这次提问」能被对上。
                        let mut request = request;
                        request.ensure_interrupt_id();
                        let checkpoint = rs.to_checkpoint(&self.name, &id, &request);
                        let event = Event {
                            node_info: NodeInfo::new(id.clone()),
                            output: None,
                            routes: Vec::new(),
                            isolation_scope: self.scope_id_of(rs, &id),
                            requested_input: Some(request.clone()),
                            ..Event::new_with(&self.platform, rs.run_id.clone(), self.node_name(&id))
                        };
                        if let Some(sink) = &sink {
                            sink(event.clone());
                        }
                        rs.events.push(event);
                        return Ok(RunOutcome::Interrupted {
                            request,
                            checkpoint,
                            events: rs.events.clone(),
                        });
                    }
                    Err(err) => return Err(err),
                }
            }
        }

        // Terminal selection — deterministic.
        let output = self.terminal_output(rs)?;
        rs.state.clear_temp();
        for scope in rs.scopes.values() {
            scope.state.clear_temp();
        }
        Ok(RunOutcome::Completed {
            output,
            events: rs.events.clone(),
        })
    }

    /// Resolve the outgoing edges of every finished source.
    fn resolve_edges(&self, rs: &mut RunState) {
        for source in self.node_order.clone() {
            let out_edges: Vec<&Edge> = self.edges.iter().filter(|e| e.from == source).collect();
            if out_edges.is_empty() {
                continue;
            }
            let source_done = rs.done.contains(&source);
            let source_skipped = rs.skipped.contains(&source);
            if !source_done && !source_skipped {
                continue;
            }
            let emitted = rs.routes.get(&source).cloned().unwrap_or_default();
            let matched: Vec<String> = out_edges
                .iter()
                .filter(|e| {
                    e.matcher
                        .as_ref()
                        .map(|m| m.matches(&emitted))
                        .unwrap_or(false)
                })
                .map(|e| e.key())
                .collect();
            let has_default = out_edges
                .iter()
                .any(|e| e.matcher.as_ref().map(|m| m.is_default()).unwrap_or(false));
            for edge in out_edges {
                let key = edge.key();
                if rs.edge_status.contains_key(&key) {
                    continue;
                }
                let status = if source_skipped {
                    EdgeStatus::Skipped
                } else {
                    match &edge.matcher {
                        // Chain edge — always activated.
                        None => EdgeStatus::Activated,
                        Some(m) => {
                            if m.is_default() {
                                // The catch-all fires only when nothing else matched.
                                if matched.is_empty() && has_default {
                                    EdgeStatus::Activated
                                } else {
                                    EdgeStatus::Skipped
                                }
                            } else if matched.iter().any(|k| k == &key) {
                                EdgeStatus::Activated
                            } else {
                                EdgeStatus::Skipped
                            }
                        }
                    }
                };
                rs.edge_status.insert(key, status);
            }
        }
    }

    /// Which nodes can run in the next wave?
    fn runnable(&self, rs: &mut RunState) -> Vec<String> {
        let mut runnable = Vec::new();
        for id in rs.active.clone() {
            let id = &id;
            if rs.done.contains(id) || rs.skipped.contains(id) {
                continue;
            }
            let incoming: Vec<&Edge> = self.edges.iter().filter(|e| &e.to == id).collect();
            if incoming.is_empty() {
                // Entry node — always runnable.
                runnable.push(id.clone());
                continue;
            }
            let resolved = incoming
                .iter()
                .all(|e| rs.edge_status.contains_key(&e.key()));
            if !resolved {
                continue;
            }
            let activated = incoming
                .iter()
                .any(|e| rs.edge_status.get(&e.key()) == Some(&EdgeStatus::Activated));
            if activated {
                runnable.push(id.clone());
            } else {
                // Every upstream branch was skipped ⇒ this node is skipped,
                // and the skip propagates to its own outgoing edges.
                rs.skipped.insert(id.clone());
            }
        }
        runnable
    }

    /// The input a node receives.
    fn node_input(&self, id: &str, rs: &RunState) -> NodeInput {
        if let Some(value) = rs.input_overrides.get(id) {
            return NodeInput::single(value.clone());
        }
        let mut upstream = BTreeMap::new();
        for edge in self.edges.iter().filter(|e| &e.to == id) {
            if rs.edge_status.get(&edge.key()) != Some(&EdgeStatus::Activated) {
                continue;
            }
            if let Some(value) = rs.outputs.get(&edge.from) {
                upstream.insert(edge.from.clone(), value.clone());
            }
        }
        if upstream.is_empty() {
            return NodeInput::single(rs.input.clone());
        }
        NodeInput::from_map(upstream)
    }

    /// Pick the workflow output — the one terminal node that actually ran.
    fn terminal_output(&self, rs: &RunState) -> Result<Value, WorkflowError> {
        if let Some(explicit) = &self.terminal {
            return rs
                .outputs
                .get(explicit)
                .cloned()
                .ok_or_else(|| WorkflowError::UnknownNode(explicit.clone()));
        }
        let terminals: Vec<&String> = rs
            .active
            .iter()
            .filter(|id| !self.edges.iter().any(|e| &e.from == *id))
            .collect();
        let ran: Vec<String> = terminals
            .iter()
            .filter(|id| rs.done.contains(**id))
            .map(|id| (*id).clone())
            .collect();
        match ran.len() {
            0 => Err(WorkflowError::NoTerminal),
            1 => Ok(rs.outputs.get(&ran[0]).cloned().unwrap_or(Value::Null)),
            _ => Err(WorkflowError::AmbiguousTerminal(ran)),
        }
    }
}

impl Workflow {
    /// ADK 2.0 `isolationScope` — assign a state scope to every node of the
    /// next wave.
    ///
    /// · A **fan-out** (a source with two or more *activated* out-edges)
    ///   gives every activated branch its own scope, seeded with a **copy**
    ///   of the parent scope's state ⇒ ⇒ a write inside one branch never
    ///   reaches its siblings.
    /// · A node whose activated upstreams live in different scopes is a
    ///   **join** ⇒ ⇒ the branch states are merged into their common
    ///   ancestor scope and the join continues there.
    /// · Everything else inherits its upstream's scope.
    fn assign_scopes(&self, rs: &mut RunState, runnable: &[String]) {
        rs.scopes
            .entry(ROOT_SCOPE.to_string())
            .or_insert_with(|| ScopeState {
                id: ROOT_SCOPE.to_string(),
                parent: None,
                state: rs.state.clone(),
            });
        let branch = self.isolation == IsolationMode::Branch;
        // Several entries ⇒ START fans out ⇒ each entry is its own branch.
        let multi_entry = self.entries.len() > 1;
        for id in runnable {
            let activated: Vec<String> = self
                .edges
                .iter()
                .filter(|e| &e.to == id)
                .filter(|e| rs.edge_status.get(&e.key()) == Some(&EdgeStatus::Activated))
                .map(|e| e.from.clone())
                .collect();
            if activated.is_empty() {
                if branch && multi_entry {
                    let sid = format!("{ROOT_SCOPE}#entry:{id}");
                    let seed = rs
                        .scopes
                        .get(ROOT_SCOPE)
                        .map(|s| s.state.snapshot())
                        .unwrap_or_default();
                    rs.scopes.insert(
                        sid.clone(),
                        ScopeState {
                            id: sid.clone(),
                            parent: Some(ROOT_SCOPE.to_string()),
                            state: WorkflowState::from_snapshot(seed),
                        },
                    );
                    rs.scope_of.insert(id.clone(), sid);
                } else {
                    rs.scope_of.insert(id.clone(), ROOT_SCOPE.to_string());
                }
                continue;
            }
            let upstream_scopes: Vec<String> = activated
                .iter()
                .map(|from| {
                    rs.scope_of
                        .get(from)
                        .cloned()
                        .unwrap_or_else(|| ROOT_SCOPE.to_string())
                })
                .collect();
            let distinct: BTreeSet<&String> = upstream_scopes.iter().collect();
            if distinct.len() > 1 {
                // JOIN — merge the branch scopes into their common ancestor.
                let parent = common_ancestor(&upstream_scopes, &rs.scopes);
                merge_scope_states(rs, &parent, &upstream_scopes);
                rs.scope_of.insert(id.clone(), parent);
                continue;
            }
            let up_scope = upstream_scopes[0].clone();
            let forked = activated
                .iter()
                .any(|from| self.activated_out_count(rs, from) >= 2);
            if branch && forked {
                let sid = format!("{up_scope}#{id}");
                let seed = rs
                    .scopes
                    .get(&up_scope)
                    .map(|s| s.state.snapshot())
                    .unwrap_or_default();
                rs.scopes.insert(
                    sid.clone(),
                    ScopeState {
                        id: sid.clone(),
                        parent: Some(up_scope.clone()),
                        state: WorkflowState::from_snapshot(seed),
                    },
                );
                rs.scope_of.insert(id.clone(), sid);
            } else {
                rs.scope_of.insert(id.clone(), up_scope);
            }
        }
    }

    /// How many out-edges of `source` are activated?
    fn activated_out_count(&self, rs: &RunState, source: &str) -> usize {
        self.edges
            .iter()
            .filter(|e| e.from == source)
            .filter(|e| rs.edge_status.get(&e.key()) == Some(&EdgeStatus::Activated))
            .count()
    }

    /// The node's name — **官方 `author`**。
    fn node_name(&self, id: &str) -> String {
        self.nodes
            .get(id)
            .map(|n| n.name().to_string())
            .unwrap_or_else(|| id.to_string())
    }

    /// The scope id to report on an event (ADK 2.0 `isolationScope`).
    fn scope_id_of(&self, rs: &RunState, node_id: &str) -> Option<String> {
        if self.isolation != IsolationMode::Branch {
            return None;
        }
        Some(
            rs.scope_of
                .get(node_id)
                .cloned()
                .unwrap_or_else(|| ROOT_SCOPE.to_string()),
        )
    }
}

/// The deepest scope that is an ancestor of every scope in `scopes`.
fn common_ancestor(scopes: &[String], map: &BTreeMap<String, ScopeState>) -> String {
    let mut chain: Vec<String> = Vec::new();
    let mut cur = scopes
        .first()
        .cloned()
        .unwrap_or_else(|| ROOT_SCOPE.to_string());
    loop {
        chain.push(cur.clone());
        match map.get(&cur).and_then(|s| s.parent.clone()) {
            Some(parent) => cur = parent,
            None => break,
        }
    }
    for candidate in &chain {
        if scopes
            .iter()
            .all(|scope| scope_is_ancestor(map, scope, candidate))
        {
            return candidate.clone();
        }
    }
    ROOT_SCOPE.to_string()
}

/// Is `ancestor` on the parent chain of `scope`?
fn scope_is_ancestor(map: &BTreeMap<String, ScopeState>, scope: &str, ancestor: &str) -> bool {
    let mut cur = scope.to_string();
    loop {
        if cur == ancestor {
            return true;
        }
        match map.get(&cur).and_then(|s| s.parent.clone()) {
            Some(parent) => cur = parent,
            None => return false,
        }
    }
}

/// Merge branch scopes into their parent scope (declaration order ⇒ ⇒ a
/// later branch wins for the same key ⇒ ⇒ deterministic).
fn merge_scope_states(rs: &mut RunState, parent: &str, sources: &[String]) {
    let mut merged: BTreeMap<String, Value> = rs
        .scopes
        .get(parent)
        .map(|s| s.state.snapshot())
        .unwrap_or_default();
    for sid in sources {
        if sid == parent {
            continue;
        }
        if let Some(scope) = rs.scopes.get(sid) {
            for (k, v) in scope.state.snapshot() {
                merged.insert(k, v);
            }
        }
    }
    if let Some(target) = rs.scopes.get(parent).map(|s| s.state.clone()) {
        for (k, v) in merged {
            target.set(k, v);
        }
    }
}

/// Run one node honouring its retry policy and per-attempt timeout.
async fn run_node_with_policy(
    node: Arc<dyn WorkflowNode>,
    ctx: NodeContext,
    input: NodeInput,
) -> Result<(NodeResult, u32), WorkflowError> {
    let config = node.config().clone();
    let mut attempt: u32 = 1;
    loop {
        let mut child_ctx = ctx.clone();
        child_ctx.attempt = attempt;
        let fut = node.run(child_ctx, input.clone());
        let outcome = match config.timeout {
            Some(limit) => match timeout(limit, fut).await {
                Ok(res) => res,
                Err(_) => Err(WorkflowError::Timeout {
                    node: config.name.clone(),
                    ms: limit.as_millis() as u64,
                }),
            },
            None => fut.await,
        };
        match outcome {
            Ok(result) => return Ok((result, attempt)),
            Err(err) => {
                let retryable = config
                    .retry_config
                    .as_ref()
                    .map(|policy| policy.allows(&err, attempt))
                    .unwrap_or(false);
                if !retryable {
                    return Err(err);
                }
                let delay = config
                    .retry_config
                    .as_ref()
                    .map(|p| p.delay_for(attempt))
                    .unwrap_or(Duration::ZERO);
                if !delay.is_zero() {
                    tokio::time::sleep(delay).await;
                }
                attempt += 1;
            }
        }
    }
}

/// Mutable state of one run.
struct RunState {
    input: Value,
    state: WorkflowState,
    done: BTreeSet<String>,
    skipped: BTreeSet<String>,
    outputs: BTreeMap<String, Value>,
    routes: BTreeMap<String, Vec<String>>,
    edge_status: BTreeMap<String, EdgeStatus>,
    input_overrides: BTreeMap<String, Value>,
    events: Vec<Event>,
    interrupted_node: String,
    run_id: String,
    /// Nodes that take part in this run.
    active: Vec<String>,
    /// State scopes (ADK 2.0 `isolationScope`).
    scopes: BTreeMap<String, ScopeState>,
    /// Node id ⇒ scope id.
    scope_of: BTreeMap<String, String>,
}

impl RunState {
    fn new(input: Value, state: WorkflowState) -> Self {
        Self {
            input,
            state,
            done: BTreeSet::new(),
            skipped: BTreeSet::new(),
            outputs: BTreeMap::new(),
            routes: BTreeMap::new(),
            edge_status: BTreeMap::new(),
            input_overrides: BTreeMap::new(),
            events: Vec::new(),
            interrupted_node: String::new(),
            run_id: uuid::Uuid::new_v4().to_string(),
            active: Vec::new(),
            scopes: BTreeMap::new(),
            scope_of: BTreeMap::new(),
        }
    }

    fn from_checkpoint(checkpoint: Checkpoint) -> Self {
        // The root scope **is** the run state — same inner map, so a write
        // in the root scope lands in the checkpointed state.
        let root_state = WorkflowState::from_snapshot(checkpoint.state.clone());
        let mut scopes: BTreeMap<String, ScopeState> = BTreeMap::new();
        scopes.insert(
            ROOT_SCOPE.to_string(),
            ScopeState {
                id: ROOT_SCOPE.to_string(),
                parent: None,
                state: root_state.clone(),
            },
        );
        for (id, snap) in checkpoint.scopes.iter() {
            if id == ROOT_SCOPE {
                continue;
            }
            scopes.insert(
                id.clone(),
                ScopeState {
                    id: id.clone(),
                    parent: snap.parent.clone(),
                    state: WorkflowState::from_snapshot(snap.state.clone()),
                },
            );
        }
        Self {
            input: Value::Null,
            state: root_state,
            scopes,
            scope_of: checkpoint.scope_of,
            done: checkpoint.done.into_iter().collect(),
            skipped: BTreeSet::new(),
            outputs: checkpoint.outputs,
            routes: checkpoint.routes,
            edge_status: checkpoint.edges,
            input_overrides: BTreeMap::new(),
            events: Vec::new(),
            interrupted_node: checkpoint.interrupted_node,
            run_id: uuid::Uuid::new_v4().to_string(),
            active: Vec::new(),
        }
    }

    fn finished(&self, active: &[String]) -> bool {
        active
            .iter()
            .all(|id| self.done.contains(id) || self.skipped.contains(id))
    }

    fn to_checkpoint(
        &self,
        workflow_name: &str,
        interrupted: &str,
        request: &RequestInput,
    ) -> Checkpoint {
        Checkpoint {
            workflow_name: workflow_name.to_string(),
            done: self.done.iter().cloned().collect(),
            outputs: self.outputs.clone(),
            routes: self.routes.clone(),
            edges: self.edge_status.clone(),
            state: self.state.snapshot(),
            scopes: self
                .scopes
                .iter()
                .map(|(id, scope)| {
                    (
                        id.clone(),
                        ScopeSnapshot {
                            parent: scope.parent.clone(),
                            state: scope.state.snapshot(),
                        },
                    )
                })
                .collect(),
            scope_of: self.scope_of.clone(),
            interrupted_node: interrupted.to_string(),
            pending_input: request.clone(),
        }
    }
}
