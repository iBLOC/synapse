---
title: MultiAgent Patterns
---

# MultiAgent 模式

> **这一页原来列的那四种 supervisor 模式已退役。** `RouterSupervisor`、
> `OrchestratorAgent`、`HandoffSupervisor`、`HybridSupervisor` 随 ADK 1.x
> 多 agent 那一族一起删掉了 —— 理由是它们在全仓零消费方。留下来的是
> ADK 2.0 的做法：协调表达成**一张图**。

## 现在的模式：一张节点图

| 协调需求 | 现在怎么表达 |
|---|---|
| 在若干专家里选一个 | `RouterNode` 发出路由值 ⇒ ⇒ **只**激活一条分支 |
| 分发给多个专家 | 一个节点出多条边 ⇒ ⇒ 每条分支各自跑 |
| 把结果合回来 | `JoinNode` 合并上游产物 |
| 顺序移交 | 显式的 `link` 边 —— 每个节点的产物就是下一个节点的输入 |
| 人在环里 | `HumanNode` 把图暂停，用回答恢复 |
| 某一步可能失败并要重试 | 那个节点上的 `RetryConfig` |
| 某一步不许挂死 | 那个节点上的 `NodeConfig::timeout` |

## API 快速参考

```rust
use synapse::adk::workflow::prelude::*;
use serde_json::Value;
use std::sync::Arc;

let mut wf = Workflow::new("multi-agent");

// 一个 router 选分支。
wf.add_node(
    "router",
    Arc::new(RouterNode::new("router", |_ctx, _input| async move {
        Ok((Value::Null, vec!["WRITE".to_string()]))
    })),
);

// 一个已有的 agent 就是节点。
wf.add_node(
    "researcher",
    Arc::new(AgentNode::new("researcher", researcher_agent)),
);

// 一个子流程也是节点。
wf.add_node(
    "writer",
    Arc::new(AgentNode::new("writer", Arc::new(WorkflowAgent::new(writer_wf)))),
);

wf.route(
    "router",
    vec![
        (Route::string("RESEARCH"), "researcher"),
        (Route::string("WRITE"), "writer"),
    ],
);

let outcome = wf.run(Value::Null).await?;
```

## 这比已退役的那些模式多出什么

- **分支由引擎决定。** 一个路由值**只**激活一条分支 —— 已退役的那些
  supervisor 靠 LLM 的一次工具调用来决定，而那次调用**可能一条分支都不选**。
- **逐步策略。** 重试与超时属于**那个节点**，不属于整个循环。
- **嵌套就是普通组合。** 一个子流程只是又一个节点。

## 相关阅读

- [MultiAgent 概念](/zh/concepts/multiagent)
- [ADK 2.0 兼容](/zh/concepts/adk2)
