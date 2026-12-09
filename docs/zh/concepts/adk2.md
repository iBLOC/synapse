---
title: ADK 2.0 兼容
---

# ADK 2.0 兼容

这一页逐条说清：Synapse 支持 ADK 2.0 的**哪几部分**、**哪几部分已退役**，
以及每一条怎么复现。

> **范围说明。** Synapse 侧的「ADK 2.0 兼容」是**三族**互不相干的事 ⇒ ⇒
> 它们的状态各不相同 ⇒ ⇒ 所以分开写：**workflow 运行时**（Synapse 自己
> 对 ADK 2.0 执行模型的实现）、**A2A 协议面**（与官方 ADK SDK 的互通）、
> **命名与注册面**（官方概念用官方名字）。

## 一览

| 族 | 状态 | 位置 |
|---|---|---|
| ADK 2.0 workflow 运行时 | **已支持** | `synapse::adk::workflow` |
| 官方事件／路由／节点命名 | **已支持** | `synapse::adk::workflow::{event, route, node}` |
| A2A v1.0 协议面 | **已支持** | `synapse::a2a` |
| A2A 扩展协商 | **已支持** | `synapse::a2a::extension` |
| 与官方 ADK SDK 互通 | **已验** —— 仓内（真 socket）**加上跨实现**、**两个方向**（2026-12-09 复测） | `synapse::a2a`、`examples/a2a_sdk_probe.py`、`examples/adk_remote_probe.py`、`examples/a2a_interop_client.rs` |
| 旧 BSP 图引擎（`compose::graph` 一族） | **已退役** | 随 `dc76107`（即 P4a 那一刀，落地 2026-11-27）删除 |
| ADK 1.x 多 agent 族（`adk::multiagent`） | **已退役** | 随 `dc76107`（即 P4a 那一刀）删除 |

## workflow 运行时

`synapse::adk::workflow` 是 Synapse 对 ADK 2.0 执行模型的实现：agent、
tool、纯函数、人机门、动态编排器、join 屏障 —— 全都是**一张图**里的节点，
引擎在它们之间显式路由。

```rust
use synapse::adk::workflow::prelude::*;
use serde_json::Value;
use std::sync::Arc;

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
wf.route("router", vec![(Route::string("BUG"), "bug")]);

let outcome = wf.run(Value::Null).await?;
```

### 这一族实现了什么

| ADK 2.0 概念 | Synapse | 说明 |
|---|---|---|
| 显式边的图 | `Workflow` ＋ `chain` / `link` / `route` | 边是显式的；`entry()` 声明入口节点 |
| 节点发出路由值 | `RouterNode` 返回 `Vec<String>` | 上线的是字符串，与官方 `[]string` 一致 |
| `Default` 兜底路由 | `Route::default_route()` | 哨兵自己不匹配，由调度器单独认出 |
| 节点级 `RetryConfig` | `NodeConfig` 上的 `RetryConfig` | 不配就不重试 |
| 节点级 `timeout` | `NodeConfig::timeout` | 每次尝试各算各的 |
| `RequestInput` 暂停／恢复 | `HumanNode` ＋ `NodeConfig::rerun_on_resume` | `interruptId` 把请求与回答配对 |
| 动态节点（`ctx.run_node`） | `DynamicNode` ＋ `DynamicCtx::run_node` | 重放时已完成的子节点自动跳过 |
| join／fan-in 屏障 | `JoinNode` | 合并上游产物 |
| `isolationScope` | `IsolationMode::Branch` | 每条并行分支一个状态作用域 |
| 时间／UUID provider 可注入 | `Platform` | 事件因此可确定、可重放 |
| 一张图就是一个 agent | `WorkflowAgent` | 实现 `Agent` trait ⇒ ⇒ 能当另一张图的节点 |

### 线上是官方的名字

事件形状用的是官方字段名 ⇒ ⇒ 官方消费者**不用翻译层**就能读：

| 官方字段 | Synapse 字段 |
|---|---|
| `id` | `Event::id` |
| `timestamp` | `Event::timestamp` |
| `invocationId` | `Event::invocation_id` |
| `author` | `Event::author` |
| `actions` | `Event::actions` |
| `nodeInfo` | `Event::node_info` |
| `output` | `Event::output` |
| `routes` | `Event::routes` |
| `isolationScope` | `Event::isolation_scope` |
| `requestedInput` | `Event::requested_input` |

`NodeInfo` 恰好是官方那三个（`path`、`messageAsOutput`、`outputFor`），
`RequestInput` 恰好是官方那四个（`interruptId`、`message`、`responseSchema`、
`payload`）⇒ ⇒ 旧名（`node_info`、`requested_input`、`isolation_scope`）
**不许回来**。

> **权威在哪。** 官方词表快照由父仓以**脚本产物**的形式维护
> （`fixtures/adk2/adk2_official_vocab.json`，一手取自 `google/adk-go` main），
> 父仓的闸 `scripts/check-adk2-official-names.mjs` 拿它判 Rust 源码。
> 同一件事的 Rust 侧那半在 `src/adk/workflow/official_tests.rs`。

### 有意的差别

如实写出来，因为「兼容」不等于「一样」：

- **协作模式**（`chat` / `task` / `single_turn`）**不照搬** —— 官方自己在
  ADK 2.0 的图工作流里就禁用了 `task`，而我们的叶区模型在自家场景更强。
- **`platform` 那份 provider 载体是显式的**，不是靠 ctx 携带 —— 官方靠 `ctx`
  传，Rust 这边没有 `ctx` ⇒ ⇒ 同一份行为用显式的 `Platform` 值到达。
- **`Route` 在这边是枚举**，官方（Go）是接口 —— 成员名逐字官方
  （`StringRoute` / `IntRoute` / `BoolRoute` / `MultiRoute` / `Default`），
  可观察行为一致。
- **恢复是「同一个 run 续跑」**，不是官方那种「新 run ＋ 从会话历史重建」
  ⇒ ⇒ 这一刀只把 `interruptId` 变成**真钥匙**：配不上就报错，不默默续跑。

## A2A 协议面

Synapse 的 A2A v1.0 走的是**官方 Rust SDK**（`a2a-lf` / `a2a-server-lf` /
`a2a-client-lf`），不是手搓的 JSON-RPC 栈。服务端是 `synapse::a2a::server`，
客户端是 `synapse::a2a::client`。

### 扩展协商

A2A v1.0 规范把请求头写作 `A2A-Extensions`；早期草案 —— 以及 Google 的
ADK —— 用的是 `X-A2A-Extensions`。Synapse **两个都收、两个都答**
⇒ ⇒ 那只是命名沿革，而只认一个拼写的服务端会拒掉一半客户端。

协商是**报出来**的，不是假设的：回包 metadata 里带着「已激活」的扩展
（`activatedExtensions`）与「没法满足」的扩展（`unsupportedExtensions`）。

### 终态

任务结束按官方口径：**只有**带终态的 `Task` 或 `StatusUpdate` 才算走到
终态。`ArtifactUpdate` 是**内容** —— 答复通常就是这么到的 —— 之后任务**仍
未结束**。⇒ ⇒ 所以服务端在 artifact 之后**再发**一个终态 ⇒ ⇒ 官方客户端
（它把没到终态的流读成「被截断」）才看得到这次交互结束了。

## 与官方 ADK SDK 的互通

两个方向都由 `examples/` 下的可运行探针覆盖：

| 方向 | 探针 | 需要 |
|---|---|---|
| 官方 `a2a-sdk` 客户端 → Synapse 服务端 | `examples/a2a_sdk_probe.py` | `pip install "google-adk[a2a]"` |
| 官方 ADK `RemoteA2aAgent` → Synapse 服务端 | `examples/adk_remote_probe.py` | `pip install "google-adk[a2a]"`，**不需要模型 key** |
| Synapse 客户端 → 官方 ADK 服务端 | `examples/a2a_interop_client.rs` | 另一头有一个 ADK 服务端 |
| 官方 ADK 服务端 → Synapse 客户端 | `examples/adk_interop_agent/` | `pip install "google-adk[a2a]"` |

```bash
# 终端 1 —— Synapse 当 A2A 服务端
cargo run --example a2a_interop_server -- 9099

# 终端 2 —— 用 ADK 自己的客户端来打它
pip install "google-adk[a2a]"
python examples/adk_remote_probe.py
```

> **互通的读数是怎么来的。** Rust 侧由离线测试覆盖：
> `tests/a2a_task_lifecycle.rs`（真 socket 上的任务生命周期）、
> `tests/a2a_extension_negotiation.rs`（扩展头上线）、
> `tests/a2a_client_reply.rs`（答复从哪来）、
> `tests/adk2_compat_surface.rs`（ADK 2.0 workflow 运行时经 A2A 那条路可达）。
> Python 探针是**跨实现**那一半：它用 Google 自己的客户端与服务端说话
> ⇒ ⇒ 读数来自**与被测者不同的实现**。它们需要装 `google-adk`
> ⇒ ⇒ **不**进离线 CI 闸。
>
> **Python 那一腿的状态 —— 2026-12-09 实测。** 两个探针对着活的
> `a2a_interop_server` 复跑了一次（`google-adk` 2.16.0 ＋
> `a2a-sdk` 1.4.1）：Google 自己的客户端解析出了 v1.0 卡片、走了默认
> 客户端路径、把落库的任务回读成 `COMPLETED` 且答复是
> `SYNAPSE_REPLIED_OK`；去掉 `A2A-Version` 头的**负控**被
> `VersionNotSupportedError` 拒掉。ADK 的 `RemoteA2aAgent` 读到
> `LIVE_ROUND_OK True` 且没有错误 —— 而它**进程内那个「修前」假对端**仍报
> `A2A response stream ended before task t-pre-fix reached a terminal state.`
> ⇒ ⇒ 终态事件是唯一变量。**另一个方向**（Synapse 当客户端、官方 ADK 当对端）
> 也测了：`PEER_REPLY ADK_OFFLINE_OK INTEROP PROBE` ＋
> `STREAM_REPLY ADK_OFFLINE_OK INTEROP PROBE`，**不需要 key**。
> 但它仍要装 `google-adk` ⇒ ⇒ 那一腿**留在离线 CI 闸外** ——
> 是**手工跑的读数**，不是**流水线读数**。

## 已退役的那几族

两族更老的东西被删掉了 —— 理由是它们在全仓**零消费方**，留着等于同一个
问题有两套答案：

| 退役的族 | 换成 |
|---|---|
| `compose::graph`（旧 BSP 图引擎）、`compose::tool_node`、`compose::chain`、`compose::node`、`compose::state`、`compose::checkpoint` | `synapse::adk::workflow` |
| `adk::multiagent`（`AgentTool`、`RouterSupervisor`、`HandoffSupervisor`、`HybridSupervisor`）与 `GraphReActAgent` | `synapse::adk::workflow`（`AgentNode`、`WorkflowAgent`） |

`compose` **还在** —— 它留下的是**流式内核**（`Context`、`StreamReader`、
`StreamWriter`），provider／tool／transport／llm 那一族都在用 ⇒ ⇒ 走的是
图引擎那一半。

现在 `Workflow` 这个名字在仓里**只有一个含义**。旧 BSP 引擎曾导出过一个
同名不同义的类型 —— 那份歧义已经没了。

## 怎么复现

```bash
# ADK 2.0 兼容面（离线）
cargo test --offline --test adk2_compat_surface

# workflow 运行时自己的那一族
cargo test --offline --lib adk::workflow

# A2A 协议面
cargo test --offline --test a2a_task_lifecycle
cargo test --offline --test a2a_extension_negotiation
cargo test --offline --test a2a_client_reply

# 可运行示例（不需要 key，不联网）
cargo run --example adk2_workflow
```

## 还不支持什么

写出来是为了不让「ADK 2.0 兼容」被读成比它实际更大的东西：

- **把端脑自己的 flow 层改写成这个运行时** —— 那是**另一个仓**的另一笔活。
  Synapse 提供运行时；端脑仍有它自己的 flow 层。
- **跨框架传 ADK 2.0 的事件流** —— 官方事件形状已实现，但跨框架目前**只**
  交换最终产物；事件流需要一层事件方言，那一层还不存在。
- **协作模式**（`chat` / `task` / `single_turn`），同上。
- **把外部 ADK agent 当成一个叶区接进来** —— 协议面有了、**两个方向**现在
  都实测过（2026-12-09：官方 ADK 服务端对 Synapse 自己的客户端回的是
  `ADK_OFFLINE_OK`），但**还没有**对应的叶区注册入口。
