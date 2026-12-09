---
title: MultiAgent Orchestrator
---

# MultiAgent：分发与合并

> **这一页原来写的 `OrchestratorAgent` API 已退役。** 分发现在就是普通的
> 图结构：一个节点出多条边，再用 `JoinNode` 把结果合回来。

## 目标

并行跑若干专家 agent，再把结果合并。

## 代码

```rust
use std::sync::Arc;
use synapse::adk::workflow::prelude::*;
use serde_json::Value;

let mut wf = Workflow::new("fan-out");

wf.add_node(
    "researcher",
    Arc::new(AgentNode::new("researcher", researcher_agent)),
);
wf.add_node(
    "analyst",
    Arc::new(AgentNode::new("analyst", analyst_agent)),
);
wf.add_node("join", Arc::new(JoinNode::new("join")));

// 两个专家都跑。
wf.link("researcher", "join");
wf.link("analyst", "join");
wf.entry("researcher");
wf.entry("analyst");

let outcome = wf.run(Value::Null).await?;
```

join 节点把上游产物合并成一个对象，键是上游节点 id。

## 分支隔离

当并行分支**不许**互相看见状态时，把工作流切成分支隔离：

```rust
wf.with_isolation(IsolationMode::Branch);
```

于是每条 fan-out 分支有自己的状态作用域 ⇒ ⇒ 一条分支里的写对它的兄弟
不可见。join 节点再把各分支的作用域合回共同父作用域。

## 相关页面

- [MultiAgent 模式](/zh/reference/multiagent-patterns) —— 那一族
- [ADK 2.0 兼容](/zh/concepts/adk2) —— 兼容口径
