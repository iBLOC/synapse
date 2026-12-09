# Synapse

**Rust-based intelligent agent development framework** — 对标 LangChain / Eino，提供 LLM agent、RAG、MultiAgent、MCP、A2A、WASM 隔离、ACP、lobe 等核心能力。
*Rust intelligent-agent development framework — provides LLM agents, RAG, MultiAgent, MCP, A2A, WASM sandboxing, ACP, lobe lifecycle glue, and more.*

[![Tests](https://img.shields.io/badge/tests-557%20passing-brightgreen)]()
[![Rust](https://img.shields.io/badge/rust-1.85%2B-blue)]()
[![License](https://img.shields.io/badge/license-Apache_2.0-blue.svg)](LICENSE)

📖 **完整文档 Full documentation:** <https://ibloc.github.io/synapse/> · 本地构建 *build locally*: `cd docs && npm install && npm run dev`（VitePress / VitePress）

---

## ✨ 核心能力 / Core Capabilities

| 能力 / Capability | 状态 / Status | 说明 / Description |
|------|:------:|------|
| Runnable（流式内核 / streaming kernel） | ✅ | 可组合执行原语 / Composable execution primitives |
| **ADK 2.0 workflow 运行时 / runtime** | ✅ | `synapse::adk::workflow` —— 节点 ＋ 边 ＋ 显式路由 / nodes + edges + explicit routing |
| **ADK 2.0 节点族 / node family** | ✅ | `AgentNode`／`ToolNode`／`FunctionNode`／`RouterNode`／`JoinNode`／`HumanNode`／`DynamicNode` |
| DocumentTransformer + 3 chunkers | ✅ | Character / Recursive / Markdown |
| Embedding (OpenAI) + RAG (InMemory) | ✅ | 余弦相似度 + threshold 过滤 / Cosine similarity + threshold |
| **MCP client** (stdio) | ✅ | Model Context Protocol — client role |
| **MCP server** | ✅ | 把 Synapse 工具暴露为 MCP server / Expose Synapse tools as an MCP server |
| **A2A 协议 / A2A protocol**（官方 SDK / official SDK） | ✅ | Agent-to-Agent 通信 / Communication (JSON-RPC + SSE) |
| **A2A metadata wire-forwarding** | ✅ | `__encephalon_meta_v1__` 通道 / Channel |
| WasiHttpClient (wasip2) | ✅ | WASM 隔离运行时支持 (含 SSE) / WASM sandbox runtime (incl. SSE) |
| **End-to-end streaming** | ✅ | `AgentStreamEvent` 全链路 / End-to-end pipeline, 取消可中断 / cancellation-aware |
| OpenAIClient + AnthropicClient | ✅ | 多 LLM provider / Multi-LLM provider |
| **图式协调 / graph coordination** | ✅ | 协调用**一张图**表达（`RouterNode`／`AgentNode`／`JoinNode`／`HumanNode`）/ coordination as one graph |
| **Document 统一 / Unified `Document`** | ✅ | 单一类型 / Single type |
| **ACP client** *(feature = `acp`)* | ✅ | 驱动 opencode / claude-code-acp / codex-acp 走 stdio JSON-RPC |
| **`transport::ziti`** *(feature = `ziti`)* | ✅ | 零信任 A2A over OpenZiti dark services |
| **`synapse::lobe`** (v0.4) | ✅ | Stateless skill lifecycle glue + A2A server scaffolding |
| **Audio providers** (ASR + TTS) | ✅ | `AsrProvider` / `TtsProvider` 走 OpenAI-compatible endpoint |
| **Provider catalog** | ✅ | 19 预设 + 双标准 list_models (OpenAI / Claude) / Dual-standard model listing |
| Retry policy | ✅ | 4 模式 backoff / 4-mode backoff |

## 🎯 独特能力 / Differentiators

> 其他框架没有的 / Things other frameworks don't have.

- **A2A 协议 / A2A protocol** — 通过官方 SDK（`a2a-lf`／`a2a-server-lf`／`a2a-client-lf`）实现标准 A2A v1.0 (跨进程 agent 通信, JSON-RPC over SSE) / Cross-process agent communication via the official SDK.
- **WASM 隔离 / WASM sandboxing** — `WasiHttpClient` 让 agent 在端脑（Telencephalon）WASM 沙箱中运行，HTTP 走 wasi::http（不依赖 native reqwest）/ Agents run inside a Telencephalon (端脑) WASM sandbox; HTTP goes through `wasi::http` (no native reqwest dependency).
- **End-to-end streaming** — `AgentStreamEvent` 单总线, 贯穿 LLM provider → agent → multi-agent → A2A wire / Single bus from LLM provider through agent, multi-agent, and A2A wire.
- **WASM agent ABI v1** — `synapse_abi_version=1` 稳定 ABI, 编译为 `wasm32-wasip2` 即可被任意 supervisor 加载 / Stable ABI; compile to `wasm32-wasip2` and any supervisor can load it.
- **ADK 2.0 的图式协调 / graph coordination** — 协调不再是四个各自实现的「模式」⇒ ⇒ 一张图里用节点与显式路由表达：`RouterNode`（路由）／`AgentNode`（子 agent）／`JoinNode`（合并）／`HumanNode`（人机门）⇒ ⇒ 口径见 [ADK 2.0 兼容](docs/concepts/adk2.md).
- **ACP client** — 复用官方 `agent-client-protocol` 2.2 SDK，把 opencode / claude-code-acp / codex-acp 的 stdio JSON-RPC 流接成普通 `AgentStreamEvent`，让 Synapse 复用现有 agent 抽象驱动任何 ACP-speaking 编码 agent / Reuse the official `agent-client-protocol` 2.2 SDK; surface opencode / claude-code-acp / codex-acp stdio JSON-RPC as ordinary `AgentStreamEvent`s so Synapse can drive any ACP-speaking coding agent through its existing agent abstractions.
- **`transport::ziti`** — 零信任 A2A over OpenZiti dark services（替代明文 mTLS over LAN）/ Zero-trust A2A over OpenZiti dark services (alternative to plaintext mTLS over LAN). 公网 IP 完全不可见 / Public IP is invisible.
- **`synapse::lobe`** — 10 行代码搭一个 stateless skill executor + A2A server，注册到 encephalon / 10-line boilerplate for a stateless skill executor with an A2A server, registered with encephalon.

---

## 🚀 快速开始 / Quick Start

### 1. ADK 2.0 workflow 运行时（路由 ＋ 节点）

```rust
use std::sync::Arc;
use serde_json::Value;
use synapse::adk::workflow::prelude::*;

let mut wf = Workflow::new("my-workflow");
wf.add_node(
    "router",
    Arc::new(RouterNode::new("router", |_ctx, _input| async move {
        Ok((Value::Null, vec!["BUG".to_string()]))
    })),
);
wf.add_node(
    "bug",
    Arc::new(FunctionNode::new("bug", |_ctx, _input| async move {
        Ok(Value::String("BUG".into()))
    })),
);
// 只有命中的那条边被激活（路由真生效）/ only the matching edge is activated
wf.route("router", vec![(Route::string("BUG"), "bug")]);

let outcome = wf.run(Value::Null).await?;
```

可跑的完整版：`cargo run --example adk2_workflow`（**零 key、零网络**）。

### 2. 多 agent 协调（图式：一张图 ＋ 显式路由）

```rust
use std::sync::Arc;
use serde_json::Value;
use synapse::adk::workflow::prelude::*;

// 一张子图先包成 agent（WorkflowAgent 实现 Agent trait）
let mut sub = Workflow::new("sub");
sub.add_node(
    "work",
    Arc::new(FunctionNode::new("work", |_ctx, _input| async move {
        Ok(Value::String("DONE".into()))
    })),
);
sub.entry("work");

let mut wf = Workflow::new("coordination");
// 子图当节点用（AgentNode）/ a graph as a node
wf.add_node(
    "worker",
    Arc::new(AgentNode::new("worker", Arc::new(WorkflowAgent::new(sub)))),
);
// join 屏障：等上游都到了再合并 / fan-in barrier
wf.add_node("merge", Arc::new(JoinNode::new("merge")));
wf.link("worker", "merge");
```

### 3. RAG + Chunking

```rust
use std::sync::Arc;
use synapse::components::document::Document;
use synapse::components::embedding::openai::OpenAIEmbedding;
// `Indexer` trait lives in `components::indexer` (not in `components::rag`)
use synapse::components::indexer::Indexer;
use synapse::components::rag::{InMemoryIndexer, InMemoryVectorStore};
use synapse::components::transformer::{DocumentTransformer, RecursiveCharacterTextSplitter};
use synapse::transport::native::ReqwestHttpClient;

let splitter = RecursiveCharacterTextSplitter::new(1000, 200);
let docs = vec![Document::new("doc-1", "hello world", "text/plain")];
let chunks = splitter.transform(docs).await?;

let store = Arc::new(InMemoryVectorStore::new());
// embedding needs an HTTP client + key; the model is set with `.with_model(..)`
let embedder = Arc::new(
    OpenAIEmbedding::new(Arc::new(ReqwestHttpClient::default()), "your-api-key")
        .with_model("text-embedding-3-small"),
);
let indexer = InMemoryIndexer::new(store, embedder);
indexer.index(chunks).await?;
```

### 4. 人机门 ＋ 节点级重试（HumanNode / RetryConfig）

```rust
use std::sync::Arc;
use serde_json::Value;
use synapse::adk::workflow::prelude::*;

let mut wf = Workflow::new("hitl");
// 人工节点把图**暂停**；interruptId 把「这次提问」与「这次回答」配对
wf.add_node("ask", Arc::new(HumanNode::new("ask", "approve?")));
wf.add_node(
    "after",
    Arc::new(FunctionNode::new("after", |_ctx, _input| async move {
        Ok(Value::String("AFTER".into()))
    })),
);
wf.link("ask", "after");

// 节点级重试挂在**节点**上，不是挂在整张图上
let mut flaky = FunctionNode::new("flaky", |_ctx, _input| async move {
    Ok(Value::String("FLAKY_OK".into()))
});
flaky.config_mut().with_retry_config(RetryConfig::new(3));
wf.add_node("flaky", Arc::new(flaky));
```

> **退役说明。** 旧的「MultiAgent 四模式」（Router／Orchestrator／Handoff／Hybrid）
> 与旧 BSP 图引擎那一族（`GraphReActAgent`／`ToolsNode`／`compose::graph` …）
> **已随 ADK 2.0 收口整体退役** —— 协调改用**图**来表达 ⇒ ⇒
> 口径见 [ADK 2.0 兼容](docs/concepts/adk2.md)（中英两套）。

### 5. MCP — Client (stdio) / Client role over stdio

```rust
use synapse::mcp::StdioMcpClient;

let mut client = StdioMcpClient::spawn("python3", &["mcp_server.py"])?;
// 这两个是**同步**调用（stdio 往返在函数内完成）/ both are synchronous calls
client.initialize()?;
let tools = client.list_tools()?;

// Tools 包装为 Synapse InvokableTool：
// Wrap tools as a Synapse InvokableTool:
// use synapse::mcp::McpToolAdapter;
```

### 6. MCP — Server / Server role (new)

```rust
use synapse::mcp::server::SimpleMcpServer;
use synapse::mcp::types::{McpCallToolResult, McpContent, McpTextContent};
use synapse::mcp::{McpResult, ToolHandler};

// 把 Synapse 工具挂到 MCP server 上，让外部 MCP client (Claude Desktop 等) 调用
// Mount Synapse tools on an MCP server so external MCP clients (Claude Desktop, etc.)
// can call them.
struct EchoHandler;

#[async_trait::async_trait]
impl ToolHandler for EchoHandler {
    async fn execute(&self, arguments: serde_json::Value) -> McpResult<McpCallToolResult> {
        let text = arguments
            .get("input")
            .and_then(|v| v.as_str())
            .unwrap_or("no input");
        Ok(McpCallToolResult {
            content: vec![McpContent::Text(McpTextContent { text: text.to_string() })],
            is_error: false,
        })
    }
}

let server = SimpleMcpServer::new("my-server", "0.1.0")
    .with_tool("echo", "echo the input", None, EchoHandler);
```

### 7. A2A — Host a Synapse agent / Host a Synapse agent as an A2A server

```rust
use synapse::a2a::server::A2AServerBuilder;
use synapse::a2a::card::AgentCard;
use std::sync::Arc;

let agent: Arc<dyn synapse::adk::agent::Agent> = todo!();
let card = AgentCard::new("my-agent", "A helpful assistant", "http://0.0.0.0:8080", "1.0.0");
A2AServerBuilder::new(agent, card)
    .bind("0.0.0.0:8080".parse()?)
    .serve().await?;
```

### 8. A2A — Call a remote peer / 调用远端 A2A peer

```rust
// Call a remote A2A peer / 调用远端 A2A peer:
let client = synapse::a2a::client::A2AClient::new("https://peer.example.com").await?;
// 官方 SDK 的方法名是 `SendMessage`／`SendStreamingMessage`／`GetTask`
// `send_message_stream` is an async fn ⇒ ⇒ `.await?` hands back the `StreamReader`
let mut stream = client
    .send_message_stream(synapse::schema::Message::user("hi"))
    .await?;
while let Some(event) = stream.next().await { /* ... */ }
```

### 9. ACP client — drive an external coding agent *(feature = `acp`)*

```rust,no_run
# #[cfg(feature = "acp")]
# async fn run() -> Result<(), synapse::acp::AcpError> {
use synapse::acp::{AcpAgentSpec, AcpClient};

// Talk to `opencode --acp` / `claude-agent-acp` / `codex-acp` (preset helpers).
let client = AcpClient::connect(AcpAgentSpec::opencode()).await?;

// Send one prompt; consume the stream of `AgentStreamEvent`s.
let mut events = client.session().prompt("Summarise this file").await?;
while let Some(ev) = events.next().await {
    // ToolStart / ToolEnd / TokenDelta / FinalAnswer — same as a native agent.
}
# Ok(()) }
```

详见 / See [`src/acp/mod.rs`](src/acp/mod.rs) 顶部的模块文档 (Wire model + 为什么用官方 SDK + 已知缺口)。

### 10. `synapse::lobe` — stateless skill + A2A in 10 lines

```rust,no_run
use std::sync::Arc;
use synapse::lobe::{LobeApp, SkillContext, SkillOutput, StatelessSkill};

struct EchoSkill;

// 一个 skill = 一个 async 函数（`handle`）＋ 一个 id（`skill_id`）
// A skill = one async fn (`handle`) plus one id (`skill_id`).
#[async_trait::async_trait]
impl StatelessSkill for EchoSkill {
    async fn handle(&self, _ctx: Box<dyn SkillContext>) -> Result<SkillOutput, String> {
        Ok(SkillOutput::text("echo"))
    }

    fn skill_id(&self) -> &'static str {
        "echo"
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    LobeApp::builder()
        .name("echo")
        .description("Echo skill")
        .bind("0.0.0.0:9101")
        .skill(Arc::new(EchoSkill))
        .build()
        .run()
        .await
        .map_err(|e| -> Box<dyn std::error::Error + Send + Sync> { e.into() })?;
    Ok(())
}
```

自动获得：AgentCard 注册到 encephalon + axum A2A server + `StatelessSkill` lifecycle glue。
*You automatically get: AgentCard registration with encephalon + an axum A2A server + StatelessSkill lifecycle glue.*

---

## 🏗️ 架构 / Architecture

```
┌─────────────────────────────────────────────────────────────┐
│  Adk (Agent Development Kit)                                │
│   ├─ Agent trait                                            │
│   ├─ ChatModelAgent (LLM agent + tools)                     │
│   └─ workflow (ADK 2.0 runtime)                             │
│      ├─ Workflow / WorkflowAgent (a graph is an agent)       │
│      ├─ AgentNode / ToolNode / FunctionNode / RouterNode     │
│      └─ JoinNode / HumanNode / DynamicNode                  │
├─────────────────────────────────────────────────────────────┤
│  Components                                                 │
│   ├─ Model: OpenAI, Anthropic, custom                       │
│   ├─ Tool: BaseTool, InvokableTool, StreamableTool          │
│   ├─ Document: parser, transformer                          │
│   │   ├─ CharacterTextSplitter                              │
│   │   ├─ RecursiveCharacterTextSplitter                     │
│   │   └─ MarkdownHeaderSplitter                             │
│   ├─ Embedding: OpenAI                                      │
│   ├─ Indexer: InMemory (pgvector 等规划中 / planned)         │
│   └─ Retriever: InMemory (cosine)                           │
├─────────────────────────────────────────────────────────────┤
│  lobe (v0.4) — stateless skill lifecycle glue               │
│   ├─ StatelessSkill / SkillContext / SkillOutput traits     │
│   ├─ ProviderSet (LLM + TTS + ASR + Emotion bundle)        │
│   ├─ LobeApp (10-line server + encephalon registration)     │
│   ├─ lobe::metrics, lobe::history (HistorySummarizer)       │
│   └─ lobe::media_pipeline (audio/video ingest + emit)       │
├─────────────────────────────────────────────────────────────┤
│  acp (feature = "acp") — drive external ACP agents          │
│   ├─ AcpAgentSpec (opencode / claude_code / codex / custom) │
│   ├─ AcpClient (spawn + initialize handshake + dispatch)    │
│   ├─ AcpSession (per-prompt stream of AgentStreamEvent)     │
│   └─ translate.rs (SessionUpdate → AgentStreamEvent)        │
├─────────────────────────────────────────────────────────────┤
│  mcp — Model Context Protocol                               │
│   ├─ StdioMcpClient (client role)                           │
│   ├─ HttpMcpClient (HTTP transport)                         │
│   ├─ McpServer (server role — expose Synapse tools)         │
│   └─ McpToolAdapter (wrap MCP tool → InvokableTool)         │
├─────────────────────────────────────────────────────────────┤
│  providers — LLMProvider + audio providers                  │
│   ├─ OpenAIProvider / AnthropicProvider / Reqwest           │
│   ├─ providers::catalog (19 presets, dual-standard list)    │
│   ├─ providers::retry (4-mode backoff)                      │
│   └─ providers::audio::{AsrProvider, TtsProvider}           │
├─────────────────────────────────────────────────────────────┤
│  Protocol                                                   │
│   ├─ a2a — A2A Adapter + metadata wire-forwarding           │
│   │        (__encephalon_meta_v1__ packed channel)          │
│   └─ HybridRAG / Rerank / Retriever                         │
├─────────────────────────────────────────────────────────────┤
│  Transport (cross-platform HTTP)                            │
│   ├─ HttpClient trait                                       │
│   ├─ ReqwestHttpClient (native)                             │
│   ├─ WasiHttpClient (wasip2)                                │
│   └─ transport::ziti (feature = "ziti", OpenZiti dark mode)  │
│        ├─ ZitiGateway / ZitiListener / ZitiStream           │
│        ├─ ZitiHttpClient / ConnectionPool                   │
│        └─ serve(router, identity, service) one-liner        │
├─────────────────────────────────────────────────────────────┤
│  Cross-cutting                                              │
│   ├─ session / session events (typed log + replay)          │
│   ├─ skills (namespace + registration)                      │
│   ├─ decision (memory store) / memory helpers               │
│   ├─ events / callbacks / channels                          │
│   ├─ thought (chain-of-thought helpers)                     │
│   ├─ scheduler / task                                       │
│   ├─ structured (typed lambda outputs)                      │
│   └─ trace_context (distributed tracing)                    │
└─────────────────────────────────────────────────────────────┘
```

---

## 🧪 测试 / Tests

```bash
cargo test                           # default features — 557 lib tests
cargo test --features acp            # +9 ACP client tests
cargo test --features ziti           # +Ziti transport tests
cargo test --all-features            # everything
```

**557 个 lib 单测全绿**（截至 2026-12-09，`cargo test --offline --lib`）＋ 集成目标**逐个**跑全绿
⇒ ⇒ 数字以当次读数为准，别抄旧数（一次跑全部集成目标在本机会 OOM ⇒ ⇒ 逐目标跑）。
*557 lib unit tests green as of 2026-12-09 (`cargo test --offline --lib`); the integration targets are run one by one (a single all-targets run OOMs on this machine).*

```bash
cargo test --lib providers          # provider catalog + retry policy
cargo test --lib acp --features acp # ACP client + SessionUpdate translator
cargo test --lib lobe               # StatelessSkill + LobeApp
cargo test --lib transport          # HttpClient trait + native/wasi impls
```

## 🚀 可运行示例 / Runnable Examples

```bash
cargo run --example adk2_workflow              # ADK 2.0 workflow 运行时（零 key 零网络）
cargo run --example rag_pipeline               # RAG 流水线 / RAG pipeline
cargo run --example a2a_interop_server -- 9099  # A2A 服务端（给官方 ADK 客户端打）
```

可运行示例都在 `examples/` 下，由 `cargo build --examples` 编译把关；其中 `adk2_workflow` **零 key、零网络**（CI 可跑），其余按各自源码顶部的说明准备环境变量。
*Runnable examples live under `examples/`, compiled by `cargo build --examples`; `adk2_workflow` needs no key and no network (CI can run it), the others document their own setup.*

---

## 📦 编译目标 / Build Targets

### 默认 / Default

```bash
cargo build                           # 完整功能 / full native build (axum + reqwest + a2a-rs)
cargo build --release                 # 发布构建 / release build
```

### WASM (`wasm32-wasip2`)

```bash
cargo build --release --target wasm32-wasip2
```

`WasiHttpClient` 让 agent 在 WASM 沙箱中运行（通过 host function 调用 HTTP）。A2A server 在 native 端；agent WASM 通过 `synapse:host/a2a-call` import 调用外部 peer。
*`WasiHttpClient` lets the agent run inside a WASM sandbox (HTTP goes through host functions). The A2A server stays native; agent WASM calls external peers through the `synapse:host/a2a-call` import.*

### Agent 模板 / Agent template (`templates/agent/`)

```bash
cd templates/agent
cargo build --release --target wasm32-wasip2  # 产出可加载的 .wasm / produces a loadable .wasm
```

### Feature flags

| Feature | 用途 / Purpose | 依赖 / Depends on | 默认 / Default |
|---------|------|------|:---:|
| *(none)* | 默认 native 构建，涵盖 a2a/adk/components/lobe/mcp/providers/transport (不含 acp / ziti) | — | ✅ |
| `acp` | ACP client（驱动外部编码 agent）/ Drive external ACP agents over stdio | `agent-client-protocol` 2.2 | ❌ |
| `ziti` | `transport::ziti` 零信任 dark service | `ziti-sdk` 0.3 (third-party) | ❌ |
| `audio` | ASR / TTS 启用 / Enable ASR / TTS providers | `reqwest` multipart | ❌ |

> ACP 与 ziti 都不在 wasm32 上编译 — 上游 SDK 不支持。*ACP and ziti do not compile on `wasm32` — the upstream SDKs do not support it.*

---

## 🆕 近期增量 / Recent Changes

### v0.5 — ACP + Lobe + Audio (2026-09)

- **`synapse::acp` client** — 官方 `agent-client-protocol` 2.2 SDK 驱动 opencode / claude-code-acp / codex-acp；复用 Synapse 现有 `AgentStreamEvent` 总线，四个常见 JSON-RPC 陷阱（协议协商 / 请求关联 / `$/cancelRequest` / stdio framing）一律交给 SDK 兜底。
  *Official `agent-client-protocol` 2.2 SDK driving opencode / claude-code-acp / codex-acp; reuses Synapse's existing `AgentStreamEvent` bus and delegates the four common JSON-RPC traps (protocol negotiation / request correlation / `$/cancelRequest` / stdio framing) to the upstream SDK.*
- **`synapse::lobe`** — v0.4 stateless skill lifecycle：traits (StatelessSkill / SkillContext / SkillOutput / EmotionProvider / LobeEnv)、LobeApp 10 行 server 模板、ProviderSet bundle、HistorySummarizer、metrics。
  *v0.4 stateless skill lifecycle: traits (StatelessSkill / SkillContext / SkillOutput / EmotionProvider / LobeEnv), LobeApp 10-line server scaffold, ProviderSet bundle, HistorySummarizer, metrics.*
- **Audio providers** — `AsrProvider` / `TtsProvider` 走 OpenAI-compatible endpoint；替代各 lobe 里重复写的 HTTP 样板。
  *`AsrProvider` / `TtsProvider` over OpenAI-compatible endpoints; replaces HTTP boilerplate scattered across lobes.*
- **`transport::ziti`** — 零信任 A2A over OpenZiti dark services（公网 IP 完全不可见）；feature gated。
  *Zero-trust A2A over OpenZiti dark services (public IP invisible); feature gated.*

### v0.4 — A2A + WASM-A2A bridge (2026-07)

- **A2A metadata wire-forwarding** — encephalon 把 `metadata['name']` 打包成 `__encephalon_meta_v1__` 透传到 `into_a2a_message`，Synapse 端用 `decode_metadata_from_name` 还原。
  *encephalon packs `metadata['name']` into `__encephalon_meta_v1__` and forwards it through `into_a2a_message`; Synapse decodes with `decode_metadata_from_name`.*
- **WASM-A2A sync bridge** — `call_entry` 现在真的从 linear memory 读 N 字节（之前返回 placeholder），真实 WASM agent 端到端打通。
  *`call_entry` now actually reads N bytes from linear memory (was returning a placeholder); real WASM agents reach the A2A server end-to-end.*

### v0.3 — End-to-end streaming + a2a-rs SDK (2026-07)

- **`AgentStreamEvent`** — 单总线贯穿 LLM provider → agent → multi-agent → A2A wire；取消可中断。
  *Single bus from LLM provider through agent, multi-agent, and A2A wire; cancellation-aware.*
- **a2a-rs SDK 集成** — 官方 `a2a-lf` 0.3 / `a2a-server-lf` 0.4 / `a2a-client-lf` 0.2。
  *Official `a2a-lf` 0.3 / `a2a-server-lf` 0.4 / `a2a-client-lf` 0.2 integration.*
- **WASM agent ABI v1** — `synapse_abi_version=1` 稳定 ABI；`cargo build --target wasm32-wasip2` 即被任意 supervisor 加载。
  *Stable `synapse_abi_version=1` ABI; compile to `wasm32-wasip2` and any supervisor can load it.*
- **MSRV 1.85**（从 1.75 升级 / bumped from 1.75）。

### v0.2 — Provider catalog + Provider config + Dual-standard listing

- `providers::catalog` 19 预设（OpenAI / Anthropic / DeepSeek / 智谱 / 通义 / Ollama / 本地模型 …），OpenAI + Claude 双标准 list_models。
  *19 presets (OpenAI / Anthropic / DeepSeek / Zhipu / Qwen / Ollama / local neuron …) with dual-standard list_models.*
- `providers::config` 加密 schema store + `all_schemas()`。
  *Encrypted schema store + `all_schemas()` for AI agent runtime.*

### v0.1 — Initial release

- Runnable / Chain / GraphReActAgent / ToolsNode / Document / Embedding / RAG / MCP client (stdio) / A2A / WasiHttpClient / 4-mode MultiAgent.
  （**这一行是 v0.1 的历史** ⇒ ⇒ 其中 `GraphReActAgent`／`ToolsNode`／4-mode MultiAgent 与旧 BSP 图引擎
  已随 ADK 2.0 收口**整体退役** ⇒ ⇒ 现在那一族是 `synapse::adk::workflow` ⇒ ⇒
  见 [ADK 2.0 兼容](docs/concepts/adk2.md)。）

---

## 🛠️ SDK 选型说明 / SDK Choice Rationale

### ACP — 官方 SDK (`agent-client-protocol` 2.2) / Official SDK

四个正确性陷阱由上游 SDK 处理：协议版本协商、请求/响应 ID 关联、`$/cancelRequest` 取消语义、stdio framing。ACP 官方有 Rust SDK — 不存在 vendor 风险。
*The four correctness traps (protocol version negotiation, request/response correlation, `$/cancelRequest` cancel semantics, stdio framing) are handled by the upstream SDK. ACP ships an official Rust SDK — no vendor-strategy caveat.*

### OpenZiti — 第三方 SDK (`ziti-sdk` 0.3, jaschadub/ziti-rust)

⚠️ OpenZiti 项目没有官方 Rust 绑定；crates.io 上的 `jaschadub/ziti-rust` 是社区维护。**生产建议 vendor 化** —— fork 到组织命名空间并用 `[patch.crates-io]` 锁定，防止上游停滞拖垮 encephalon。
*⚠️ OpenZiti has no official Rust binding; `jaschadub/ziti-rust` on crates.io is community-maintained. **Vendor strategy recommended for production** — fork into the org namespace and pin via `[patch.crates-io]` so a stuck upstream doesn't take encephalon with it.*

---

## 📚 文档 / Documentation

完整使用文档 / Full docs: <https://ibloc.github.io/synapse/>

本地构建 / Build locally:
```bash
cargo install mdbook
cd docs && mdbook serve
```

设计 Specs / Design specs: `docs/superpowers/specs/`
概念文档 / Concept docs: [`docs/concepts/`](docs/concepts/) — [a2a](docs/concepts/a2a.md) · [acp](docs/concepts/acp.md) · [lobe](docs/concepts/lobe.md) · [ziti](docs/concepts/ziti.md) · [architecture](docs/concepts/architecture.md) · [mcp](docs/concepts/mcp.md) · [wasm](docs/concepts/wasm.md) · [multiagent](docs/concepts/multiagent.md) · …
AGENTS.md / 模块全景 / Module map: [`AGENTS.md`](AGENTS.md)

---

## 🤝 贡献 / Contributing

见 [`CONTRIBUTING.md`](CONTRIBUTING.md)。欢迎 PR — 至少跑 `cargo test --all-features` + `cargo clippy --all-features -- -D warnings`。
*See [`CONTRIBUTING.md`](CONTRIBUTING.md). PRs welcome — please run `cargo test --all-features` and `cargo clippy --all-features -- -D warnings`.*

---

## 📝 License

[Apache License 2.0](LICENSE)
