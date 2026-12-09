---
title: Connect to MCP Server
---

# 连接 MCP Server

在 Synapse 的 agent 里用外部 MCP 工具（任何 MCP 兼容的服务端都行）。

## 目标

连上一个 MCP 服务端（Python、Node 或任何实现），列出它的工具，
并在 Synapse 的 agent 里用起来。

## stdio 传输（本地子进程）

```rust
use std::sync::Arc;
use tokio::sync::Mutex;
use synapse::adk::agent::{Agent, AgentInput};
use synapse::adk::react::ChatModelAgent;
use synapse::components::model::OpenAIModel;
use synapse::llm::create_default_http_client;
use synapse::mcp::{McpToolAdapter, StdioMcpClient};
use synapse::schema::Message;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut client = StdioMcpClient::spawn("python3", &["my_mcp_server.py"])?;

    let init_result = client.initialize().await?;
    println!("Connected to: {}", init_result.server_info.name);

    let tools = client.list_tools().await?;

    let client_arc = Arc::new(Mutex::new(client));
    let mcp_tools: Vec<Arc<McpToolAdapter>> = tools
        .into_iter()
        .map(|t| Arc::new(McpToolAdapter::new(t, client_arc.clone())))
        .collect();

    let http = create_default_http_client();
    let model = Arc::new(OpenAIModel::new(http, "sk-..."));
    let agent = ChatModelAgent::new("mcp-agent", "Uses MCP tools", model)
        .with_tools(mcp_tools);

    let event = agent.run(AgentInput {
        messages: vec![Message::user("Use the MCP tool to do X")],
        enable_streaming: false,
    }).await?;

    Ok(())
}
```

## HTTP 传输（远端服务端）

```rust
use std::sync::Arc;
use synapse::mcp::HttpMcpClient;

let mut client = HttpMcpClient::new("https://mcp.example.com");
client.initialize().await?;
let tools = client.list_tools().await?;
```

## 写一个 mock MCP 服务端（用于测试）

一个最小的 Python MCP 服务端：

```python
import sys
import json

def send(obj):
    body = json.dumps(obj)
    sys.stdout.write(f"Content-Length: {len(body)}\r\n\r\n{body}")
    sys.stdout.flush()

def read_message():
    headers = {}
    while True:
        line = sys.stdin.readline().strip()
        if not line:
            break
        k, v = line.split(":", 1)
        headers[k.strip()] = v.strip()
    body = sys.stdin.read(int(headers["Content-Length"]))
    return json.loads(body)

# Handle initialize
init_request = read_message()
send({
    "jsonrpc": "2.0",
    "id": init_request["id"],
    "result": {
        "protocolVersion": "2024-11-05",
        "serverInfo": {"name": "mock", "version": "1.0"},
        "capabilities": {}
    }
})
```

## 相关阅读

- [MCP 概念](/zh/concepts/mcp)
- [A2A 实操](/zh/howto/a2a-cross-process)
