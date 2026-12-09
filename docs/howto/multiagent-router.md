---
title: MultiAgent Router
---

# MultiAgent: Routing

> **The supervisor API this page used to document is retired.**
> `RouterSupervisor` and its siblings had zero consumers across the
> workspace and were removed. Routing is now a `RouterNode` in a graph,
> where the **engine** activates the matching branch.

## Goal

Route a request to one of several specialised agents.

## Code

```rust
use std::sync::Arc;
use synapse::adk::workflow::prelude::*;
use serde_json::Value;

let mut wf = Workflow::new("router");

// The router emits a route value.
wf.add_node(
    "router",
    Arc::new(RouterNode::new("router", |_ctx: NodeContext, input: Value| async move {
        // In practice this is where a classifier decides.
        let route = if input.get("kind").and_then(|v| v.as_str()) == Some("bug") {
            "BUG"
        } else {
            "OTHER"
        };
        Ok((Value::Null, vec![route.to_string()]))
    })),
);

// Each branch is an agent node.
wf.add_node(
    "bug",
    Arc::new(AgentNode::new("bug", bug_agent)),
);
wf.add_node(
    "other",
    Arc::new(AgentNode::new("other", other_agent)),
);

wf.route(
    "router",
    vec![
        (Route::string("BUG"), "bug"),
        (Route::string("OTHER"), "other"),
    ],
);

let outcome = wf.run(Value::Null).await?;
```

## Why this is better than an LLM-routed supervisor

- **Exactly one branch runs.** The engine activates the branch whose
  matcher accepts the emitted value; the others are skipped.
- **A catch-all is explicit.** `wf.default_route("router", "other")`
  declares the fallback, so "no route matched" is a declared outcome
  rather than an accident.
- **Route values match as strings**, like the official ADK 2.0 rule —
  `Route::int(1)` and `Route::string("1")` both match the value `"1"`.

## Next Steps

- [MultiAgent patterns](/reference/multiagent-patterns) — the whole family
- [ADK 2.0 Compatibility](/concepts/adk2) — the compatibility statement
