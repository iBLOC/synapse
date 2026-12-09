---
title: MultiAgent Handoff
---

# MultiAgent：移交

> **这一页原来写的 `HandoffSupervisor` API 已退役。** 移交现在是一条
> 显式的边：每个节点的产物就是下一个节点的输入，顺序在图里看得见。

## 目标

把一次对话从一个专家转交给另一个。

## 代码

```rust
use std::sync::Arc;
use synapse::adk::workflow::prelude::*;
use serde_json::Value;

let mut wf = Workflow::new("handoff");

wf.add_node(
    "billing",
    Arc::new(AgentNode::new("billing", billing_agent)),
);
wf.add_node(
    "refund",
    Arc::new(AgentNode::new("refund", refund_agent)),
);

// 这条链就是移交。
wf.link("billing", "refund");

let outcome = wf.run(Value::Null).await?;
```

## 决定往哪儿移交

若下一步取决于内容，在前面放一个 router 显式路由：

```rust
wf.add_node(
    "triage",
    Arc::new(RouterNode::new("triage", |_ctx: NodeContext, input: Value| async move {
        let route = if input.as_str().unwrap_or("").contains("refund") {
            "REFUND"
        } else {
            "BILLING"
        };
        Ok((Value::Null, vec![route.to_string()]))
    })),
);
wf.route(
    "triage",
    vec![
        (Route::string("BILLING"), "billing"),
        (Route::string("REFUND"), "refund"),
    ],
);
```

## 移交里要人批的时候

当移交需要审批，用 `HumanNode` —— 它把图暂停，用回答恢复，并按
`interruptId` 配对。

## 相关页面

- [MultiAgent 模式](/zh/reference/multiagent-patterns) —— 那一族
- [ADK 2.0 兼容](/zh/concepts/adk2) —— 兼容口径
