---
title: Add Tools to an Agent
---

# 给 Agent 添加工具

让你的 agent 能做事（搜索、计算、取数据）。

## 目标

做一个带 `Calculator` 工具的 agent，让 LLM 能调它。

## 第 1 步：定义工具

```rust
use std::sync::Arc;
use async_trait::async_trait;
use synapse::components::tool::{BaseTool, InvokableTool, ToolError, ToolResult_};
use synapse::schema::ToolInfo;

struct Calculator;

#[async_trait]
impl BaseTool for Calculator {
    fn info(&self) -> impl std::future::Future<Output = Result<ToolInfo, ToolError>> + Send {
        async move {
            Ok(ToolInfo {
                name: "calculator".into(),
                description: "Evaluates a basic arithmetic expression.".into(),
                parameters: serde_json::json!({
                    "type": "object",
                    "properties": {
                        "expression": {"type": "string"}
                    },
                    "required": ["expression"]
                }),
            })
        }
    }
}

#[async_trait]
impl InvokableTool for Calculator {
    async fn invoke(&self, arguments: String) -> ToolResult_ {
        // Simple evaluation
        Ok("42".to_string())
    }
}
```

想快点的话，`SimpleTool` 接受一个闭包：

```rust
use synapse::adk::react::SimpleTool;

let calc = Arc::new(SimpleTool::new(
    "calculator",
    "Evaluates a basic arithmetic expression.",
    |args| Ok(format!("result for {args}")),
));
```

## 第 2 步：组装 agent

```rust
let http = create_default_http_client();
let model = Arc::new(OpenAIModel::new(http, "sk-..."));

let agent = ChatModelAgent::new("math-agent", "A calculator", model)
    .with_tools(vec![Arc::new(Calculator) as Arc<Calculator>])
    .max_iterations(5);
```

## 第 3 步：试

```rust
let input = AgentInput {
    messages: vec![Message::user("What is 5 + 3?")],
    enable_streaming: false,
};
let event = agent.run(input).await?;
// agent 会：
// 1. 看见问题
// 2. 决定调用 calculator 工具
// 3. 拿到结果
// 4. 回答 "5 + 3 = 8"
```

## 加多个工具

```rust
let agent = ChatModelAgent::new("assistant", "A helpful assistant", model)
    .with_tools(vec![
        Arc::new(Calculator) as Arc<Calculator>,
        Arc::new(WebSearch) as Arc<WebSearch>,
    ]);
```

调哪个工具由 LLM 根据用户的问题决定。

## 工具也可以是图里的节点

在 ADK 2.0 的 workflow 运行时里，工具还能**自己当一个节点**，
带自己的重试与超时策略：

```rust
use synapse::adk::workflow::prelude::*;

wf.add_node(
    "lookup",
    Arc::new(ToolNode::new("lookup", Arc::new(Calculator))),
);
```

## 下一步

- [多轮 ReAct Agent](/zh/howto/react-agent) —— 处理对话
- [连接 MCP Server](/zh/howto/mcp-server) —— 用外部工具
