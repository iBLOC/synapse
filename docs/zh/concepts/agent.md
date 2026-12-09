---
title: Agent
---

# Agent（智能体）

`Agent` trait 是 Synapse 的核心抽象。每一个自治单元 —— 带工具的 LLM agent、一张工作流、自定义逻辑 —— 都实现这个 trait。

## 定义

```rust
#[async_trait]
pub trait Agent: Send + Sync {
    fn name(&self) -> String;
    fn description(&self) -> String;

    async fn run(&self, input: AgentInput) -> AgentResult<AgentEvent>;

    async fn resume(
        &self,
        checkpoint: Vec<u8>,
        info: ResumeInfo,
    ) -> AgentResult<AgentEvent>;
}
```

## 输入/输出

```rust
pub struct AgentInput {
    pub messages: Vec<Message>,
    pub enable_streaming: bool,
}

pub struct AgentEvent {
    pub agent_name: String,
    pub output: AgentOutput,
    pub error: Option<AgentError>,
}

pub struct AgentOutput {
    pub message: Option<Message>,
    pub action: Option<AgentAction>,
}

pub struct AgentAction {
    pub exit: bool,
    /// 按名字移交到另一个 agent。
    pub transfer_to: Option<String>,
    pub interrupted: Option<InterruptInfo>,
}
```

## 内置 Agent 实现

| Agent | 用例 | 运行循环 |
|-------|----------|----------|
| `WorkflowAgent` | 整张图当一个 agent（ADK 2.0） | workflow 引擎 |
| `ChatModelAgent<M, T>` | 单个 LLM + 工具 | ReAct 循环 |
| `DeepAgent<M>` | 带子 agent 的深度研究 | ReAct 循环 + 子 agent |
| `Supervisor<M>` | 一组具名子 agent 之上的监督 | ReAct 循环 + 子 agent |

> ADK 1.x 的多 agent supervisor 那一族（`RouterSupervisor`、
> `OrchestratorAgent`、`HandoffSupervisor`、`HybridSupervisor`）与
> `GraphReActAgent` **已退役** —— 全仓零消费方。协调改用图来表达 ⇒ ⇒
> 见 [MultiAgent](/zh/concepts/multiagent) 与
> [ADK 2.0 兼容](/zh/concepts/adk2)。

## 实现自定义 Agent

```rust
use async_trait::async_trait;
use synapse::adk::agent::{
    Agent, AgentError, AgentEvent, AgentInput, AgentOutput, AgentResult, ResumeInfo,
};

struct MyAgent {
    name: String,
    description: String,
}

#[async_trait]
impl Agent for MyAgent {
    fn name(&self) -> String { self.name.clone() }
    fn description(&self) -> String { self.description.clone() }

    async fn run(&self, input: AgentInput) -> AgentResult<AgentEvent> {
        Ok(AgentEvent {
            agent_name: self.name.clone(),
            output: AgentOutput {
                message: Some(Message::assistant("Hello!")),
                action: None,
            },
            error: None,
        })
    }

    async fn resume(
        &self,
        _checkpoint: Vec<u8>,
        _info: ResumeInfo,
    ) -> AgentResult<AgentEvent> {
        Err(AgentError::Agent("Resume not supported".into()))
    }
}
```

## Agent 组合

`Agent` 是一个 trait，因此 agent 可以组合：

```rust
let outer: Arc<dyn Agent> = Arc::new(my_outer_agent);
let inner: Arc<dyn Agent> = Arc::new(my_inner_agent);
outer.run(input).await?;
```

工作流也以同样的方式参与：`WorkflowAgent` 实现 `Agent` ⇒ ⇒ 一张图能
当另一张图的节点。见 [MultiAgent](/zh/concepts/multiagent)。
