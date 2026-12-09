---
title: Examples
---

# 示例

可运行的示例在仓里的
[`examples/`](https://github.com/iBLOC/synapse/tree/master/examples) 目录。
所有 Rust 示例都用 `cargo build --examples` 编译；跑起来通常需要一个
OpenAI 兼容的服务端（把 `sk-...` 换成你的 key）。

| 示例 | 演示什么 |
|---|---|
| [`adk2_workflow`](https://github.com/iBLOC/synapse/blob/master/examples/adk2_workflow.rs) | **ADK 2.0 的 workflow 运行时** —— 路由、节点级重试，以及一个按 id 配对回答的人工门。**不需要 key，不联网。** |
| [`rag_pipeline`](https://github.com/iBLOC/synapse/blob/master/examples/rag_pipeline.rs) | 分块 → embedding → 建索引 → 用内存向量库检索 |
| [`a2a_interop_server`](https://github.com/iBLOC/synapse/blob/master/examples/a2a_interop_server.rs) | 把 Synapse 的 agent 当成 A2A v1.0 服务端，让别的实现来调 |
| [`a2a_interop_client`](https://github.com/iBLOC/synapse/blob/master/examples/a2a_interop_client.rs) | 去调远端的 A2A 服务端（比如 Google ADK），把它的卡片与回答打出来 |

> `simple_agent`、`agent_with_tools`、`react_agent` 这三个示例随已退役的
> ADK 1.x agent 那一族一起删掉了。等价的内容现在在实操指南里，
> ADK 2.0 那条可运行的路线是 `examples/adk2_workflow.rs`。

### 互通探针（Python）

这两个**不是** cargo 目标 —— 它们对着活的服务端走线，需要
`pip install "google-adk[a2a]"`。

| 探针 | 演示什么 |
|---|---|
| [`a2a_sdk_probe.py`](https://github.com/iBLOC/synapse/blob/master/examples/a2a_sdk_probe.py) | 用 Google 自己的 `a2a-sdk` 客户端驱动服务端 —— 那正是 ADK 依赖的那个 |
| [`adk_remote_probe.py`](https://github.com/iBLOC/synapse/blob/master/examples/adk_remote_probe.py) | 用 ADK 自己的 `RemoteA2aAgent` 驱动它 —— ADK 用户看到的那一面；**不需要模型 key** |

```bash
cargo run --example a2a_interop_server -- 9099
python examples/adk_remote_probe.py
```

### 让 ADK 当服务端（agent 模板）

[`adk_interop_agent/`](https://github.com/iBLOC/synapse/blob/master/examples/adk_interop_agent/)
是一个可运行的 ADK agent ⇒ ⇒ 另一个方向也能测：Synapse 当客户端，ADK 当服务端。

```bash
pip install "google-adk[a2a]"
adk api_server --a2a --port 8001 --host 127.0.0.1 examples/adk_interop_agent
cargo run --example a2a_interop_client -- http://127.0.0.1:8001/a2a/interop_agent
```

它不调模型就能回答 `ADK_OFFLINE_OK <你的文字>` —— 不需要 key，不联网。
设 `INTEROP_MODEL`（以及 `GOOGLE_API_KEY`）就能改成真调模型；key 留在环境变量里。

## 跑起来

```bash
git clone https://github.com/iBLOC/synapse
cd synapse
cargo run --example adk2_workflow
```

## 加一个示例

1. 建 `examples/<你的示例>.rs` —— 它像别的目标一样对着本 crate 编译 ⇒ ⇒ `cargo build --examples` 会在 CI 里把住它。
2. 顶上写 doc 注释，说清它演示什么、怎么跑。
3. 在 `docs/guide/examples.md` 与 `docs/zh/guide/examples.md` **两处**的表里各加一行。
4. Python 互通探针不需要编译 —— 加到 *互通探针* 那张表里，并写清它需要什么（`google-adk[a2a]`）。

## 接下来看什么

- [ADK 2.0 兼容](/zh/concepts/adk2) —— 哪些已支持、哪些已退役
- [快速开始](/zh/guide/quick-start) —— 带你写第一个 agent
- [实操指南](/zh/howto/simple-agent) —— 分步配方
