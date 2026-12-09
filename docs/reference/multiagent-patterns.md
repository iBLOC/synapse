---
title: MultiAgent Patterns
---

# MultiAgent Patterns

> **The four supervisor patterns this page used to list are retired.**
> `RouterSupervisor`, `OrchestratorAgent`, `HandoffSupervisor` and
> `HybridSupervisor` were removed along with the ADK 1.x multi-agent
> family; they had zero consumers across the workspace. What remains is
> the ADK 2.0 way — coordination expressed as one graph.

## The pattern now: a graph of nodes

| Coordination need | How it is expressed now |
|---|---|
| Route to one of several specialists | A `RouterNode` emits a route value; exactly one branch is activated |
| Fan out to several specialists | Several edges from one node; each branch runs |
| Merge results back together | A `JoinNode` merges the upstream outputs |
| Sequential hand-off | Explicit `link` edges — each node's output is the next node's input |
| A person in the loop | A `HumanNode` pauses the graph and resumes with the answer |
| A step that may fail and be retried | `RetryConfig` on that node |
| A step that must not hang | `NodeConfig::timeout` on that node |

## Quick API reference

```rust
use synapse::adk::workflow::prelude::*;
use serde_json::Value;
use std::sync::Arc;

let mut wf = Workflow::new("multi-agent");

// A router picks the branch.
wf.add_node(
    "router",
    Arc::new(RouterNode::new("router", |_ctx, _input| async move {
        Ok((Value::Null, vec!["WRITE".to_string()]))
    })),
);

// An existing agent is a node.
wf.add_node(
    "researcher",
    Arc::new(AgentNode::new("researcher", researcher_agent)),
);

// So is a whole sub-workflow.
wf.add_node(
    "writer",
    Arc::new(AgentNode::new("writer", Arc::new(WorkflowAgent::new(writer_wf)))),
);

wf.route(
    "router",
    vec![
        (Route::string("RESEARCH"), "researcher"),
        (Route::string("WRITE"), "writer"),
    ],
);

let outcome = wf.run(Value::Null).await?;
```

## What this buys over the retired patterns

- **The branch is decided by the engine.** A route value activates exactly
  one branch — the retired supervisors decided by an LLM tool call, which
  could pick no branch at all.
- **Per-step policy.** Retry and timeout belong to the node, not to the
  whole loop.
- **Nesting is ordinary composition.** A sub-workflow is just another
  node.

## See Also

- [MultiAgent concepts](/concepts/multiagent)
- [ADK 2.0 Compatibility](/concepts/adk2)
