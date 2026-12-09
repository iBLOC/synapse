---
title: Quick Start
---

# 快速开始

5 分钟让 Synapse 跑起来。

## 安装

把 Synapse 加进 `Cargo.toml`：

```toml
[dependencies]
synapse = "0.1"
tokio = { version = "1", features = ["full"] }
```

## 你的第一个工作流

ADK 2.0 的 workflow 运行时是 Synapse 的核心执行模型：一张图，节点是函数、
工具、agent，或者一个人。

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

这个例子不需要 key、不需要网络 —— 可运行的版本是 `examples/adk2_workflow.rs`：

```bash
cargo run --example adk2_workflow
```

## 你的第一个 LLM agent

单个 LLM ＋ 工具，用 `ChatModelAgent`：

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

## 加一个工具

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

## 跑测试

```bash
cargo test --lib
```

库内测试不需要任何外部依赖。

## 下一步

- [ADK 2.0 兼容](/zh/concepts/adk2) —— 哪些已支持、哪些已退役
- [构建一个简单 Agent](/zh/howto/simple-agent) — 详细分步讲解
- [架构](/zh/concepts/architecture) — 理解框架架构
