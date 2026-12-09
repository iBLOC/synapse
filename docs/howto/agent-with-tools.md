---
title: Add Tools to an Agent
---

# Add Tools to an Agent

Enable your agent to perform actions (search, calculate, fetch data).

## Goal

Build an agent with a `Calculator` tool that the LLM can call.

## Step 1: Define the Tool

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

For a quick tool, `SimpleTool` takes a closure instead:

```rust
use synapse::adk::react::SimpleTool;

let calc = Arc::new(SimpleTool::new(
    "calculator",
    "Evaluates a basic arithmetic expression.",
    |args| Ok(format!("result for {args}")),
));
```

## Step 2: Build the Agent

```rust
let http = create_default_http_client();
let model = Arc::new(OpenAIModel::new(http, "sk-..."));

let agent = ChatModelAgent::new("math-agent", "A calculator", model)
    .with_tools(vec![Arc::new(Calculator) as Arc<Calculator>])
    .max_iterations(5);
```

## Step 3: Test

```rust
let input = AgentInput {
    messages: vec![Message::user("What is 5 + 3?")],
    enable_streaming: false,
};
let event = agent.run(input).await?;
// The agent will:
// 1. see the question
// 2. decide to call the calculator tool
// 3. get the result
// 4. answer "5 + 3 = 8"
```

## Adding Multiple Tools

```rust
let agent = ChatModelAgent::new("assistant", "A helpful assistant", model)
    .with_tools(vec![
        Arc::new(Calculator) as Arc<Calculator>,
        Arc::new(WebSearch) as Arc<WebSearch>,
    ]);
```

The LLM picks which tool to call based on the user's question.

## Tools as graph nodes

In the ADK 2.0 workflow runtime, a tool can also be a **node** of its own,
with its own retry and timeout policy:

```rust
use synapse::adk::workflow::prelude::*;

wf.add_node(
    "lookup",
    Arc::new(ToolNode::new("lookup", Arc::new(Calculator))),
);
```

## Next Steps

- [Multi-turn ReAct Agent](/howto/react-agent) — handle conversations
- [Connect to MCP Server](/howto/mcp-server) — use external tools
