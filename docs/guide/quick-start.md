---
title: Quick Start
---

# Quick Start

Get up and running with Synapse in 5 minutes.

## Installation

Add Synapse to your `Cargo.toml`:

```toml
[dependencies]
synapse = "0.1"
tokio = { version = "1", features = ["full"] }
```

## Your first workflow

The ADK 2.0 workflow runtime is the core execution model in Synapse: a
graph whose nodes are functions, tools, agents, or a person.

```rust
use std::sync::Arc;
use synapse::adk::workflow::prelude::*;
use serde_json::Value;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut wf = Workflow::new("greeting");
    wf.add_node(
        "greet",
        Arc::new(FunctionNode::new("greet", |_ctx: NodeContext, _input: Value| async move {
            Ok(Value::String("Hello from Synapse!".into()))
        })),
    );

    let outcome = wf.run(Value::Null).await?;
    match outcome {
        RunOutcome::Completed { output, .. } => println!("{output}"),
        RunOutcome::Interrupted { .. } => println!("paused, waiting for an answer"),
    }
    Ok(())
}
```

That example needs no key and no network — the runnable version is
`examples/adk2_workflow.rs`:

```bash
cargo run --example adk2_workflow
```

## Your first agent with an LLM

For a single LLM with tools, use `ChatModelAgent`:

```rust
use std::sync::Arc;
use synapse::adk::agent::{Agent, AgentInput};
use synapse::adk::react::{ChatModelAgent, SimpleTool};
use synapse::components::model::OpenAIModel;
use synapse::schema::Message;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let http = Arc::new(synapse::http_client::ReqwestHttpClient::new());
    let model = Arc::new(OpenAIModel::new(http, "your-openai-key"));

    let agent = ChatModelAgent::new("assistant", "A helpful AI assistant", model);

    let input = AgentInput {
        messages: vec![Message::user("Hello, who are you?")],
        enable_streaming: false,
    };

    let event = agent.run(input).await?;
    if let Some(msg) = event.output.message {
        println!("Agent: {msg:?}");
    }
    Ok(())
}
```

## Add a tool

```rust
use synapse::adk::react::SimpleTool;

let calc = Arc::new(SimpleTool::new(
    "calculator",
    "Performs basic arithmetic",
    |args| Ok(format!("result for {args}")),
));

let agent = ChatModelAgent::new("math-agent", "A calculator", model)
    .with_tools(vec![calc]);
```

## Run tests

```bash
cargo test --lib
```

The library tests run without external dependencies.

## Next Steps

- [ADK 2.0 Compatibility](/concepts/adk2) — what is supported, what is retired
- [Build a Simple Agent](/howto/simple-agent) — detailed walkthrough
- [Architecture](/concepts/architecture) — understand the framework
