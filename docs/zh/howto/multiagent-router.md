---
title: MultiAgent Router
---

# MultiAgent：路由

> **这一页原来写的 supervisor API 已退役。** `RouterSupervisor` 与它的
> 同族在全仓零消费方，已被删除。路由现在是图里的一个 `RouterNode`，
> **由引擎**激活命中的那条分支。

## 目标

把一个请求路由到若干专家 agent 中的一个。

## 代码

```rust
use std::sync::Arc;
use synapse::adk::workflow::prelude::*;
use serde_json::Value;

let mut wf = Workflow::new("router");

// router 发出路由值。
wf.add_node(
    "router",
    Arc::new(RouterNode::new("router", |_ctx: NodeContext, input: Value| async move {
        // 实际场景里，分类器就放在这一格。
        let route = if input.get("kind").and_then(|v| v.as_str()) == Some("bug") {
            "BUG"
        } else {
            "OTHER"
        };
        Ok((Value::Null, vec![route.to_string()]))
    })),
);

// 每条分支是一个 agent 节点。
wf.add_node(
    "bug",
    Arc::new(AgentNode::new("bug", bug_agent)),
);
wf.add_node(
    "other",
    Arc::new(AgentNode::new("other", other_agent)),
);

wf.route(
    "router",
    vec![
        (Route::string("BUG"), "bug"),
        (Route::string("OTHER"), "other"),
    ],
);

let outcome = wf.run(Value::Null).await?;
```

## 为什么比「LLM 路由的 supervisor」更好

- **恰好一条分支会跑。** 引擎激活 matcher 接受那个路由值的那条分支，
  其余被跳过。
- **兜底是显式的。** `wf.default_route("router", "other")` 声明了兜底
  ⇒ ⇒ 「没有分支命中」是一个**声明过**的结果，而不是意外。
- **路由值按字符串匹配**（与官方 ADK 2.0 口径一致）—— `Route::int(1)` 与
  `Route::string("1")` 都命中 `"1"`。

## 相关页面

- [MultiAgent 模式](/zh/reference/multiagent-patterns) —— 那一族
- [ADK 2.0 兼容](/zh/concepts/adk2) —— 兼容口径
