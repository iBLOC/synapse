---
title: MultiAgent Hybrid
---

# MultiAgent: Mixed Routing

> **The `HybridSupervisor` API this page used to document is retired.**
> Combining routing and hand-off is now just a graph that contains both
> — a router node and explicit edges.

## Goal

Route first, then hand off — a mix of the two patterns.

## Code

```rust
use std::sync::Arc;
use synapse::adk::workflow::prelude::*;
use serde_json::Value;

let mut wf = Workflow::new("hybrid");

// Step 1 — an explicit route.
wf.add_node(
    "triage",
    Arc::new(RouterNode::new("triage", |_ctx: NodeContext, _input: Value| async move {
        Ok((Value::Null, vec!["SPECIALIST".to_string()]))
    })),
);
wf.add_node(
    "specialist",
    Arc::new(AgentNode::new("specialist", specialist_agent)),
);
wf.route("triage", vec![(Route::string("SPECIALIST"), "specialist")]);

// Step 2 — a hand-off from the specialist.
wf.add_node(
    "reviewer",
    Arc::new(AgentNode::new("reviewer", reviewer_agent)),
);
wf.link("specialist", "reviewer");

let outcome = wf.run(Value::Null).await?;
```

## Why one graph is enough

The retired `HybridSupervisor` had to encode two coordination styles in
one type. A graph does not: routing and hand-off are just different
kinds of edges, and both can appear in the same workflow.

## Next Steps

- [MultiAgent patterns](/reference/multiagent-patterns) — the whole family
- [ADK 2.0 Compatibility](/concepts/adk2) — the compatibility statement
