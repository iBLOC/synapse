---
title: MultiAgent
---

# MultiAgent

> **这一页原来写的是一族**已经不存在**的东西。** ADK 1.x 的多 agent
> supervisor 那一族（`RouterSupervisor`、`HandoffSupervisor`、
> `HybridSupervisor`、`OrchestratorAgent`、`AgentTool`）与 `GraphReActAgent`
> **已退役** —— 理由是它们在全仓**零消费方**，留着等于同一个问题有两套答案。
> 它们已从代码里删掉；这一页现在写的是**实际还在的东西**。

## 现在实际有什么

| 类型 | 是什么 | 在哪 |
|---|---|---|
| `WorkflowAgent` | **一张图就是一个 agent。** 包住一个 `Workflow` 并实现 `Agent` trait ⇒ ⇒ 一张图能当另一张图的节点，也能挂到 A2A 那条路上。 | `synapse::adk::workflow::WorkflowAgent` |
| `ChatModelAgent<M, T>` | 单个 LLM ＋ 工具，跑 ReAct 循环。 | `synapse::adk::react::ChatModelAgent` |
| `DeepAgent<M>` | deep-research 那一族的 agent，带子 agent。 | `synapse::adk::deep::DeepAgent` |
| `Supervisor<M>` | 一组具名子 agent 之上的 supervisor。 | `synapse::adk::deep::Supervisor` |
| `AgentOrchestrator` | agent **规格**（不是 agent 本身）的注册表，带生命周期状态与通道绑定。 | `synapse::agent::AgentOrchestrator` |

## ADK 2.0 的做法：协调就是一张图

在 ADK 2.0 里，多 agent 协调表达成**一张图**，节点是 agent —— Synapse
今天就是这么做的：

```rust
use synapse::adk::workflow::prelude::*;
use serde_json::Value;
use std::sync::Arc;

let mut wf = Workflow::new("research-and-write");

// 一个已有的 agent 可以当节点。
wf.add_node(
    "researcher",
    Arc::new(AgentNode::new("researcher", researcher_agent)),
);

// …子流程也可以。
wf.add_node(
    "sub_pipeline",
    Arc::new(AgentNode::new("sub_pipeline", Arc::new(WorkflowAgent::new(sub_wf)))),
);

// 它们之间的路由是显式的。
wf.add_node(
    "router",
    Arc::new(RouterNode::new("router", |_ctx, _input| async move {
        Ok((Value::Null, vec!["WRITE".to_string()]))
    })),
);
wf.route("router", vec![(Route::string("RESEARCH"), "researcher")]);
wf.link("researcher", "router");
wf.link("sub_pipeline", "router");
```

这替掉了已退役的 supervisor 那一族，并多出三件它们没有的事：

- **分支由引擎决定**，而不是靠 LLM 的一次工具调用 —— 一个路由值**只**激活
  一条分支。
- **每一步有自己的重试与超时策略**（`RetryConfig`、`NodeConfig::timeout`），
  而不是整个循环一套策略。
- **人可以是一个节点**（`HumanNode`）⇒ ⇒ 审批那一步是图里的一等公民。

完整的兼容口径见 [ADK 2.0 兼容](/zh/concepts/adk2)。

## Agent 的组合

`Agent` 是 trait ⇒ ⇒ agent 直接组合，而 `WorkflowAgent` 与别的 agent
平级：

```rust
let outer: Arc<dyn Agent> = Arc::new(WorkflowAgent::new(outer_wf));
let inner: Arc<dyn Agent> = Arc::new(WorkflowAgent::new(inner_wf));
```

## 注册表

`AgentOrchestrator` 是**规格注册表**，不是运行时：它装 `AgentSpec` 条目、
跟踪状态（`Idle` / `Running` / `Waiting` / `Completed` / `Failed` /
`Isolated`），并把它们绑到通道上。

```rust
use synapse::agent::{AgentOrchestrator, AgentSpec};

let orchestrator = AgentOrchestrator::new();
let handle = orchestrator.register(AgentSpec::builder().id("researcher").build())?;
orchestrator.bind_channel("chat-1", &handle.id);
```

## 相关页面

- [ADK 2.0 兼容](/zh/concepts/adk2) —— 兼容口径
- [Agent 概念](/zh/concepts/agent) —— `Agent` trait
- [架构](/zh/concepts/architecture) —— 模块树
