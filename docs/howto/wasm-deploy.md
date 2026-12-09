---
title: Deploy as WASM Module
---

# Deploy as WASM Module

Run a Synapse agent inside a WebAssembly sandbox.

## Goal

Package an agent as a WASM module and load it in a `wasmtime` host.

## Step 1: Set Up Toolchain

```bash
rustup target add wasm32-wasip2
```

## Step 2: The agent module

The WASM ABI is described in detail in [WASM concepts](/concepts/wasm).
The short version: the module exports a `handle` entry point that takes
a JSON request and returns a JSON response.

```rust
// lib.rs — a WASM-exported agent
use synapse::adk::agent::{Agent, AgentInput};
use synapse::adk::react::ChatModelAgent;
use synapse::components::model::OpenAIModel;
use synapse::llm::create_default_http_client;
use std::sync::Arc;

pub fn build_agent() -> impl Agent {
    let http = create_default_http_client();
    let model = Arc::new(OpenAIModel::new(http, "sk-..."));
    ChatModelAgent::new("wasm-agent", "Runs inside a WASM sandbox", model)
}

#[no_mangle]
pub extern "C" fn handle(ptr: u32, len: u32) -> u32 {
    // Read the request from linear memory, run the agent, write the
    // response back. The host reads N bytes at offset `ptr`.
    // ...
    0
}
```

## Step 3: Compile

```bash
cargo build --target wasm32-wasip2 --release
```

Output: `target/wasm32-wasip2/release/my_agent.wasm`

## Step 4: Run in the host

The host side is `synapse::wasm`: `WasmRuntime` loads the module,
`RuntimeConfig` sets the limits, and the HTTP bridge (`WasiHttpClient`)
is the only way out.

```rust
use synapse::wasm::{RuntimeConfig, WasmRuntime};

let runtime = WasmRuntime::new(RuntimeConfig::default())?;
let result = runtime.execute_package(&package).await?;
```

## Why WASM Sandbox?

When the agent runs in WASM:

- ✅ **No direct network access** — outbound HTTP goes through the
  host's WASI HTTP bridge
- ✅ **Memory isolation** — the agent cannot read host memory
- ✅ **Resource limits** — the host controls CPU, memory and time
- ✅ **Auditable** — the host can log every HTTP call

## See Also

- [WASM concepts](/concepts/wasm)
- [Cross-Process A2A](/howto/a2a-cross-process)
