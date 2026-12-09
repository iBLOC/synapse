---
title: Multi-turn ReAct Agent
---

# 多轮 ReAct Agent

处理带记忆与工具的多轮对话。

## 目标

做一个跨轮维护消息历史、需要时用工具的会话 agent。

## 做法

`ChatModelAgent` 自动维护消息历史 —— 每次把完整的历史传进去即可。

## 代码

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

// 维护历史
let mut history: Vec<Message> = Vec::new();

// 第 1 轮
history.push(Message::user("What is 5 + 3?"));
let event = agent.run(AgentInput {
    messages: history.clone(),
    enable_streaming: false,
}).await?;
if let Some(msg) = event.output.message {
    history.push(msg);
}

// 第 2 轮（LLM 看得见第 1 轮的上下文）
history.push(Message::user("Multiply that by 2"));
let event = agent.run(AgentInput {
    messages: history.clone(),
    enable_streaming: false,
}).await?;
```

## 配会话管理

要持久化的会话，用 `Runner`：

```rust
use synapse::adk::runner::Runner;

let runner = Runner::new(Box::new(agent));

// 在 web 服务里，按 session id 存历史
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

## max_iterations 的取舍

- **低（3–5）**：更快，但复杂的多工具任务可能做不完
- **高（10–20）**：更能干，但更慢、也可能打转

多数应用里，`max_iterations = 5–10` 是个好默认。

## 下一步

- [构建 RAG 流水线](/zh/howto/rag-pipeline) —— 接入知识检索
- [MultiAgent 模式](/zh/reference/multiagent-patterns) —— 协调多个 agent
