---
title: Agent
---

# Agent

The `Agent` trait is the central abstraction in Synapse. Every autonomous
unit — an LLM agent with tools, a workflow, custom logic — implements this
trait.

## Definition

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

## Input/Output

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
    /// Transfer to another agent by name (a hand-off).
    pub transfer_to: Option<String>,
    pub interrupted: Option<InterruptInfo>,
}
```

## Built-in Agent Implementations

| Agent | Use Case | Run Loop |
|-------|----------|----------|
| `WorkflowAgent` | An entire graph as one agent (ADK 2.0) | The workflow engine |
| `ChatModelAgent<M, T>` | Single LLM + tools | ReAct loop |
| `DeepAgent<M>` | Deep research with sub-agents | ReAct loop + sub-agents |
| `Supervisor<M>` | Supervision over named sub-agents | ReAct loop + sub-agents |

> The ADK 1.x multi-agent supervisors (`RouterSupervisor`,
> `OrchestratorAgent`, `HandoffSupervisor`, `HybridSupervisor`) and
> `GraphReActAgent` were **retired** — zero consumers across the workspace.
> Coordination is expressed as a graph instead; see
> [MultiAgent](/concepts/multiagent) and
> [ADK 2.0 Compatibility](/concepts/adk2).

## Implementing a Custom Agent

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

## Agent Composition

Since `Agent` is a trait, agents can be composed:

```rust
let outer: Arc<dyn Agent> = Arc::new(my_outer_agent);
let inner: Arc<dyn Agent> = Arc::new(my_inner_agent);
outer.run(input).await?;
```

A workflow participates the same way: `WorkflowAgent` implements
`Agent`, so a graph can be a node inside another graph. See
[MultiAgent](/concepts/multiagent).
