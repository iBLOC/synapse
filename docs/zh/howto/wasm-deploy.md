---
title: Deploy as WASM Module
---

# 部署为 WASM 模块

把 Synapse 的 agent 放进 WebAssembly 沙箱里跑。

## 目标

把一个 agent 打成 WASM 模块，在 `wasmtime` 宿主里加载。

## 第 1 步：装工具链

```bash
rustup target add wasm32-wasip2
```

## 第 2 步：agent 模块

WASM ABI 的细节见 [WASM 概念](/zh/concepts/wasm)。简单说：模块导出一个
`handle` 入口，进去一个 JSON 请求，出来一个 JSON 响应。

```rust
// lib.rs —— 一个导出到 WASM 的 agent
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
    // 从线性内存读请求、跑 agent、写回响应。宿主在偏移 `ptr` 处读 N 字节。
    // ...
    0
}
```

## 第 3 步：编译

```bash
cargo build --target wasm32-wasip2 --release
```

产物：`target/wasm32-wasip2/release/my_agent.wasm`

## 第 4 步：在宿主里跑

宿主那侧是 `synapse::wasm`：`WasmRuntime` 加载模块，`RuntimeConfig` 设限，
出网的唯一通道是 HTTP 桥（`WasiHttpClient`）。

```rust
use synapse::wasm::{RuntimeConfig, WasmRuntime};

let runtime = WasmRuntime::new(RuntimeConfig::default())?;
let result = runtime.execute_package(&package).await?;
```

## 为什么要 WASM 沙箱

agent 跑在 WASM 里时：

- ✅ **没有直接出网** —— 对外 HTTP 走宿主的 WASI HTTP 桥
- ✅ **内存隔离** —— agent 读不到宿主内存
- ✅ **资源限额** —— CPU、内存、时间由宿主控制
- ✅ **可审计** —— 宿主可以记录每一次 HTTP 调用

## 相关阅读

- [WASM 概念](/zh/concepts/wasm)
- [跨进程 A2A](/zh/howto/a2a-cross-process)
