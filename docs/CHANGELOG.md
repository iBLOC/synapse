<!-- 本文件由 docs/scripts/sync-root-docs.mjs 从仓库根 `CHANGELOG.md` 生成 —— 改根文件，别改这里。 -->

# Changelog

All notable changes to Synapse are documented here.

## [Unreleased]

### Added
- **ADK 2.0 workflow runtime** — `synapse::adk::workflow`: nodes + edges + explicit routing (router, per-node retry, HITL pause/resume, join barrier, official event shape); `cargo run --example adk2_workflow` runs it with no key and no network
- **ACP client** (feature `acp`) — drive external coding agents (OpenCode, Claude Code via `claude-agent-acp`, Codex via `codex-acp`, …) over stdio via the official `agent-client-protocol` SDK; prompts stream back as `AgentStreamEvent`s
- **DocumentTransformer trait + 3 chunkers** — Character / RecursiveCharacter / MarkdownHeader
- **MCP client (stdio)** — Model Context Protocol integration
- **A2A Adapter** — Agent-to-Agent protocol
- **WasiHttpClient** — wasip2 HTTP for WASM sandbox execution
- **OpenAIClient + AnthropicClient** — multi-provider LLM support
- **InMemory RAG** — VectorStore / Indexer / Retriever with cosine similarity
- **OpenAI Embedding** — text-embedding-3-small support
- **ToolMiddleware** — pre/post hooks for tool execution
- **DocumentParser** — Text + JSON parsers
- **Runner** — Agent executor with state management

### Removed
- **MultiAgent 4 modes** (`RouterSupervisor` / `OrchestratorAgent` / `HandoffSupervisor` / `HybridSupervisor`), **`GraphReActAgent`**, **`ToolsNode`** and the old BSP graph engine (`compose::graph` family) — retired in the ADK 2.0 cut; coordination is now expressed as one graph (`AgentNode` / `RouterNode` / `JoinNode` / `HumanNode`). See `docs/concepts/adk2.md`.

### Refactored
- **Unified Document type** — `document::Document` is canonical, `retriever::Document` is re-export
- **Unified Document::text()** — convenient constructor with default mime_type

### Fixed
- **ACP client dropped agent message chunks** — `session/update` notifications were parsed as a bare `SessionUpdate` instead of the `SessionNotification` envelope (`{sessionId, update}`), so `AgentMessageChunk` text never reached consumers; now tries the envelope first and logs unparsable notifications at debug level instead of dropping silently

### Tests
- 557 lib tests green as of 2026-12-09 (`cargo test --offline --lib`); the integration targets are run one by one

---

## Specs (Design Documents)

- `docs/superpowers/specs/2026-03-26-phase3-graph-react-agent-design.md` — GraphReActAgent
- `docs/superpowers/specs/2026-06-26-wasm-a2a-design.md` — WASM/A2A transport
- `docs/superpowers/specs/2026-06-28-multiagent-router-design.md` — Router/Supervisor
- `docs/superpowers/specs/2026-06-28-multiagent-orchestrator-design.md` — Host/Orchestrator
- `docs/superpowers/specs/2026-06-28-multiagent-handoff-design.md` — Conversational Handoff
- `docs/superpowers/specs/2026-06-28-multiagent-handoff-design.md` — Hybrid
- `docs/superpowers/specs/2026-06-28-document-transformer-design.md` — Chunking
- `docs/superpowers/specs/2026-06-28-unify-document-type.md` — Document refactor
