---
title: MultiAgent Hybrid
---

# MultiAgent：混合模式

> **这一页原来写的 `HybridSupervisor` API 已退役。** 把路由与移交混起来，
> 现在就是一张**同时含有两者**的图 —— 一个 router 节点 ＋ 显式的边。

## 目标

先路由、再移交 —— 两种模式的混合。

## 代码

```rust
use std::sync::Arc;
use synapse::adk::workflow::prelude::*;
use serde_json::Value;

let mut wf = Workflow::new("hybrid");

// 第一步 —— 一次显式路由。
wf.add_node(
    "triage",
    Arc::new(RouterNode::new("triage", |_ctx: NodeContext, _input: Value| async move {
        Ok((Value::Null, vec!["SPECIALIST".to_string()]))
    })),
);
wf.add_node(
    "specialist",
    Arc::new(AgentNode::new("specialist", specialist_agent)),
);
wf.route("triage", vec![(Route::string("SPECIALIST"), "specialist")]);

// 第二步 —— 从专家那里移交出去。
wf.add_node(
    "reviewer",
    Arc::new(AgentNode::new("reviewer", reviewer_agent)),
);
wf.link("specialist", "reviewer");

let outcome = wf.run(Value::Null).await?;
```

## 为什么一张图就够了

已退役的 `HybridSupervisor` 必须把两种协调风格塞进一个类型里。图不需要：
路由与移交只是**不同种类的边**，两者可以出现在同一张工作流里。

## 相关页面

- [MultiAgent 模式](/zh/reference/multiagent-patterns) —— 那一族
- [ADK 2.0 兼容](/zh/concepts/adk2) —— 兼容口径
