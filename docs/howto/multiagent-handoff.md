---
title: MultiAgent Handoff
---

# MultiAgent: Hand-off

> **The `HandoffSupervisor` API this page used to document is retired.**
> A hand-off is now an explicit edge: each node's output is the next
> node's input, and the sequence is visible in the graph.

## Goal

Move a conversation from one specialist to another.

## Code

```rust
use std::sync::Arc;
use synapse::adk::workflow::prelude::*;
use serde_json::Value;

let mut wf = Workflow::new("handoff");

wf.add_node(
    "billing",
    Arc::new(AgentNode::new("billing", billing_agent)),
);
wf.add_node(
    "refund",
    Arc::new(AgentNode::new("refund", refund_agent)),
);

// The chain is the hand-off.
wf.link("billing", "refund");

let outcome = wf.run(Value::Null).await?;
```

## Deciding where to hand off

If the next step depends on the content, put a router in front of it and
route explicitly:

```rust
wf.add_node(
    "triage",
    Arc::new(RouterNode::new("triage", |_ctx: NodeContext, input: Value| async move {
        let route = if input.as_str().unwrap_or("").contains("refund") {
            "REFUND"
        } else {
            "BILLING"
        };
        Ok((Value::Null, vec![route.to_string()]))
    })),
);
wf.route(
    "triage",
    vec![
        (Route::string("BILLING"), "billing"),
        (Route::string("REFUND"), "refund"),
    ],
);
```

## A person in the hand-off

When a hand-off needs approval, use a `HumanNode` — it pauses the graph
and resumes with the answer, paired by `interruptId`.

## Next Steps

- [MultiAgent patterns](/reference/multiagent-patterns) — the whole family
- [ADK 2.0 Compatibility](/concepts/adk2) — the compatibility statement
