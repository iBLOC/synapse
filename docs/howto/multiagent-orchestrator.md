---
title: MultiAgent Orchestrator
---

# MultiAgent: Fan-out and Join

> **The `OrchestratorAgent` API this page used to document is retired.**
> Fan-out is now ordinary graph structure: several edges from one node,
> and a `JoinNode` to merge the results back.

## Goal

Run several specialised agents in parallel and combine their results.

## Code

```rust
use std::sync::Arc;
use synapse::adk::workflow::prelude::*;
use serde_json::Value;

let mut wf = Workflow::new("fan-out");

wf.add_node(
    "researcher",
    Arc::new(AgentNode::new("researcher", researcher_agent)),
);
wf.add_node(
    "analyst",
    Arc::new(AgentNode::new("analyst", analyst_agent)),
);
wf.add_node("join", Arc::new(JoinNode::new("join")));

// Both specialists run.
wf.link("researcher", "join");
wf.link("analyst", "join");
wf.entry("researcher");
wf.entry("analyst");

let outcome = wf.run(Value::Null).await?;
```

The join node merges the upstream outputs into one object, keyed by the
upstream node id.

## Branch isolation

When parallel branches must not see each other's state, switch the
workflow to branch isolation:

```rust
wf.with_isolation(IsolationMode::Branch);
```

Each fan-out branch then gets its own state scope, so a write inside one
branch is invisible to its siblings. The join node merges the branch
scopes back into their common parent.

## Next Steps

- [MultiAgent patterns](/reference/multiagent-patterns) — the whole family
- [ADK 2.0 Compatibility](/concepts/adk2) — the compatibility statement
