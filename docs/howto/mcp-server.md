---
title: Connect to MCP Server
---

# Connect to MCP Server

Use external MCP tools (from any MCP-compatible server) in your
Synapse agents.

## Goal

Connect to an MCP server (Python, Node, or any other implementation),
list its tools, and use them in a Synapse agent.

## Stdio Transport (Local Subprocess)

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

## HTTP Transport (Remote Server)

```rust
use std::sync::Arc;
use synapse::mcp::HttpMcpClient;

let mut client = HttpMcpClient::new("https://mcp.example.com");
client.initialize().await?;
let tools = client.list_tools().await?;
```

## Writing a Mock MCP Server (for Testing)

A minimal Python MCP server:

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

## See Also

- [MCP concepts](/concepts/mcp)
- [A2A how-to](/howto/a2a-cross-process)
