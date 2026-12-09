---
title: MultiAgent
---

# MultiAgent

> **This page used to document a family that no longer exists.** The
> ADK 1.x multi-agent supervisors (`RouterSupervisor`, `HandoffSupervisor`,
> `HybridSupervisor`, `OrchestratorAgent`, `AgentTool`) and `GraphReActAgent`
> were **retired** — they had zero consumers across the workspace, and
> keeping them meant two ways to answer the same question. They are gone
> from the code; this page now describes what is actually there.

## What is there now

| Type | What it is | Where |
|---|---|---|
| `WorkflowAgent` | **A graph is an agent.** Wraps a `Workflow` and implements the `Agent` trait, so a workflow can be a node inside another workflow, or be hosted on the A2A wire. | `synapse::adk::workflow::WorkflowAgent` |
| `ChatModelAgent<M, T>` | A single LLM with tools, running a ReAct loop. | `synapse::adk::react::ChatModelAgent` |
| `DeepAgent<M>` | A deep-research-style agent with sub-agents. | `synapse::adk::deep::DeepAgent` |
| `Supervisor<M>` | A supervisor over named sub-agents. | `synapse::adk::deep::Supervisor` |
| `AgentOrchestrator` | Registry of agent *specs* (not agents) with lifecycle state and channel binding. | `synapse::agent::AgentOrchestrator` |

## The ADK 2.0 way: coordination is a graph

In ADK 2.0, multi-agent coordination is expressed as **one graph** whose
nodes are agents. That is how it works in Synapse today:

```rust
use synapse::adk::workflow::prelude::*;
use serde_json::Value;
use std::sync::Arc;

let mut wf = Workflow::new("research-and-write");

// An existing agent can be a node.
wf.add_node(
    "researcher",
    Arc::new(AgentNode::new("researcher", researcher_agent)),
);

// …and so can a whole sub-workflow.
wf.add_node(
    "sub_pipeline",
    Arc::new(AgentNode::new("sub_pipeline", Arc::new(WorkflowAgent::new(sub_wf)))),
);

// Routing between them is explicit.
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

This replaces the retired supervisor family with three things it did not
have:

- **The branch is decided by the engine**, not by an LLM tool call — a
  route value activates exactly one branch.
- **Each step has its own retry and timeout policy** (`RetryConfig`,
  `NodeConfig::timeout`), rather than one policy for the whole loop.
- **A human can be one of the nodes** (`HumanNode`), so an approval step
  is a first-class part of the graph.

See [ADK 2.0 Compatibility](/concepts/adk2) for the full compatibility
statement.

## Agent composition

`Agent` is a trait, so agents compose directly — and a `WorkflowAgent`
participates like any other:

```rust
let outer: Arc<dyn Agent> = Arc::new(WorkflowAgent::new(outer_wf));
let inner: Arc<dyn Agent> = Arc::new(WorkflowAgent::new(inner_wf));
```

## The registry

`AgentOrchestrator` is a **spec registry**, not a runtime: it holds
`AgentSpec` entries, tracks their status (`Idle` / `Running` / `Waiting` /
`Completed` / `Failed` / `Isolated`), and binds them to channels.

```rust
use synapse::agent::{AgentOrchestrator, AgentSpec};

let orchestrator = AgentOrchestrator::new();
let handle = orchestrator.register(AgentSpec::builder().id("researcher").build())?;
orchestrator.bind_channel("chat-1", &handle.id);
```

## See Also

- [ADK 2.0 Compatibility](/concepts/adk2) — the compatibility statement
- [Agent concept](/concepts/agent) — the `Agent` trait
- [Architecture](/concepts/architecture) — module tree
