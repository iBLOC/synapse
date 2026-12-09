---
title: Multi-turn ReAct Agent
---

# Multi-turn ReAct Agent

Handle multi-turn conversations with memory and tool use.

## Goal

Build a conversational agent that maintains message history across
turns and uses tools as needed.

## Approach

`ChatModelAgent` maintains message history automatically. You pass the
full message list each time.

## Code

```rust
use std::sync::Arc;
use synapse::adk::agent::{Agent, AgentInput};
use synapse::adk::react::{ChatModelAgent, SimpleTool};
use synapse::components::model::OpenAIModel;
use synapse::llm::create_default_http_client;
use synapse::schema::Message;

let http = create_default_http_client();
let model = Arc::new(OpenAIModel::new(http, "sk-..."));
let calc = Arc::new(SimpleTool::new(
    "calculator",
    "Performs basic arithmetic",
    |args| Ok(format!("result for {args}")),
));
let agent = ChatModelAgent::new("assistant", "A helpful assistant", model)
    .with_tools(vec![calc])
    .max_iterations(10);

// Maintain history
let mut history: Vec<Message> = Vec::new();

history.push(Message::user("What is 5 + 3?"));
let event = agent.run(AgentInput {
    messages: history.clone(),
    enable_streaming: false,
}).await?;
if let Some(msg) = event.output.message {
    history.push(msg);
}

history.push(Message::user("Multiply that by 2"));
let event = agent.run(AgentInput {
    messages: history.clone(),
    enable_streaming: false,
}).await?;
```

## With Session Management

For persistent sessions, use `Runner`:

```rust
use synapse::adk::runner::Runner;

let runner = Runner::new(Box::new(agent));

let session_id = "user-123";
let history = session_store.get_or_create(session_id).await;

let event = runner.run(AgentInput {
    messages: history,
    enable_streaming: false,
}).await?;

if let Some(msg) = event.output.message {
    session_store.append(session_id, msg).await;
}
```

## max_iterations Tradeoff

- **Low (3–5):** faster, but may fail on complex multi-tool tasks
- **High (10–20):** more capable, but slower and may loop

For most applications, `max_iterations = 5–10` is a good default.

## Next Steps

- [Build a RAG Pipeline](/howto/rag-pipeline) — add knowledge retrieval
- [MultiAgent patterns](/reference/multiagent-patterns) — coordinate several agents
