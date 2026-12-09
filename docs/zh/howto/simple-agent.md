---
title: Build a Simple Agent
---

# 构建一个简单 Agent

30 行 Rust 写一个最小 LLM agent。

## 目标

做一个能吃用户消息、返回 LLM 回答的 agent。

## 代码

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

## 发生了什么

1. `OpenAIModel::new(http, key)` —— 包住 OpenAI 兼容 API
2. `ChatModelAgent::new(name, description, model)` —— 一个 ReAct agent
3. `agent.run(input)` —— 跑 agent 循环
4. `event.output.message` —— 最终的 assistant 消息

> **注。** `GraphReActAgent` 与 supervisor 那一族（`RouterSupervisor`、
> `OrchestratorAgent`、`HandoffSupervisor`、`HybridSupervisor`）**已退役**
> —— 它们在全仓零消费方。取代它们的是什么，见
> [ADK 2.0 兼容](/zh/concepts/adk2)。

## 下一步

- [给 Agent 添加工具](/zh/howto/agent-with-tools) —— 开启工具调用
- [多轮 ReAct Agent](/zh/howto/react-agent) —— 会话型 agent
