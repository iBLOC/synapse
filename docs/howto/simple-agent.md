---
title: Build a Simple Agent
---

# Build a Simple Agent

A minimal LLM agent in 30 lines of Rust.

## Goal

Create an agent that takes a user message and returns an LLM response.

## Code

```rust
use std::sync::Arc;
use synapse::adk::agent::{Agent, AgentInput};
use synapse::adk::react::ChatModelAgent;
use synapse::components::model::OpenAIModel;
use synapse::llm::create_default_http_client;
use synapse::schema::Message;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let http = create_default_http_client();
    let model = Arc::new(OpenAIModel::new(http, "sk-..."));

    let agent = ChatModelAgent::new("assistant", "A helpful AI assistant", model);

    let input = AgentInput {
        messages: vec![Message::user("What is the meaning of life?")],
        enable_streaming: false,
    };

    let event = agent.run(input).await?;

    if let Some(msg) = event.output.message {
        println!("Response: {:?}", msg.content);
    }

    Ok(())
}
```

## What's happening?

1. `OpenAIModel::new(http, key)` — wraps the OpenAI-compatible API
2. `ChatModelAgent::new(name, description, model)` — a ReAct agent
3. `agent.run(input)` — executes the agent loop
4. `event.output.message` — the final assistant message

> **Note.** `GraphReActAgent` and the supervisor family (`RouterSupervisor`,
> `OrchestratorAgent`, `HandoffSupervisor`, `HybridSupervisor`) were
> **retired** — they had zero consumers across the workspace. See
> [ADK 2.0 Compatibility](/concepts/adk2) for what replaced them.

## Next Steps

- [Add Tools to an Agent](/howto/agent-with-tools) — enable tool use
- [Multi-turn ReAct Agent](/howto/react-agent) — conversational agent
