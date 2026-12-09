//! `AgentStreamEvent` — the unified event bus for agent execution.
//!
//! Every `Agent::stream_run` emits a stream of these events. Consumers
//! receive a complete picture of the agent's behavior (text deltas, tool
//! calls, internal state transitions, multi-agent routing) without needing
//! to introspect provider-specific response shapes.

use crate::adk::agent::AgentError;
use crate::adk::workflow::event::RequestInput;
use crate::schema::{Message, ToolCall};

pub type AgentStream = crate::stream::StreamReader<AgentStreamEvent>;

/// One event in an agent's execution stream.
#[derive(Debug, Clone)]
pub enum AgentStreamEvent {
    /// LLM output token delta. The consumer should append `delta` to the
    /// current assistant message in their UI / aggregator.
    TokenDelta { agent: String, delta: String },

    /// A complete, well-formed tool call has been assembled from
    /// [`Self::ToolStart`] / token deltas. Carries the fully-built call.
    ToolCall { agent: String, call: ToolCall },

    /// Tool execution start (pre-middleware). `args` is the raw JSON string.
    ToolStart { agent: String, name: String, args: String },

    /// Tool execution end (post-middleware). `latency_ms` is wall-clock time
    /// spent in the tool implementation, excluding middleware.
    ToolEnd {
        agent: String,
        name: String,
        result: String,
        latency_ms: u64,
    },

    /// Internal state transition (ReAct iteration, Graph node entered/exited).
    StepTransition {
        agent: String,
        from: String,
        to: String,
        step: usize,
    },

    /// Multi-agent routing decision (e.g. a supervisor picks a sub-agent).
    ///
    /// ⚠️ **P4a 刀（分期表记 2026-11-20；落地提交 `dc76107` 的作者日期是 2026-11-27）**：原来这里逐字点名 `RouterSupervisor`／
    /// `HandoffSupervisor` ⇒ ⇒ 那两个类型随旧引擎退休 ⇒ ⇒ **事件形状留着**
    /// （那是**线上协议**，改名字会打断读它的人）⇒ ⇒ 但**别再照着那些名字去找实现**。
    RouteDecision { supervisor: String, target: String, reason: String },

    /// Multi-agent handoff (e.g. a supervisor transfers the conversation).
    Handoff { from: String, to: String, context_size: usize },

    /// Successful terminal event. No more events will be emitted for this run.
    Final { agent: String, message: Message },

    /// The run **paused** — it is waiting for something outside it (ADK 2.0
    /// `RequestInput`, carried whole). Terminal for this stream: per the
    /// official wording, *resuming means starting a new run* whose resume
    /// entries answer [`Self::Paused`] by `request.interrupt_id`.
    ///
    /// ⚠️ **暂停不是失败** —— 以前这里只能表达成 `AgentError::Interrupted`
    ///   ⇒ ⇒ 引擎在暂停那一刻填的那枚官方 `interruptId` 在总线上就被丢掉
    ///   ⇒ ⇒ 消费者只能在协议面现编一枚 ⇒ ⇒ 线上的 `Interrupt.id` 对不回
    ///   引擎 ⇒ ⇒ resume 没法按 id 配对。
    Paused { agent: String, request: RequestInput },

    /// Failure terminal event. No more events will be emitted for this run.
    Error { agent: String, error: AgentError },
}

impl AgentStreamEvent {
    /// Returns the agent name carried by this event, or `None` for events
    /// that don't carry one.
    pub fn agent_name(&self) -> Option<&str> {
        match self {
            Self::TokenDelta { agent, .. }
            | Self::ToolCall { agent, .. }
            | Self::ToolStart { agent, .. }
            | Self::ToolEnd { agent, .. }
            | Self::StepTransition { agent, .. }
            | Self::Final { agent, .. }
            | Self::Paused { agent, .. }
            | Self::Error { agent, .. } => Some(agent.as_str()),
            Self::RouteDecision { supervisor, .. } => Some(supervisor.as_str()),
            Self::Handoff { from, .. } => Some(from.as_str()),
        }
    }

    /// Returns `true` for terminal events ([`Self::Final`], [`Self::Paused`]
    /// and [`Self::Error`]). Consumers that care about stream-end use this to
    /// detect completion without relying on channel closure.
    ///
    /// ⚠️ 暂停对**这条流**也是终态：官方口径是「resume ＝ 新开一个 run」
    ///   ⇒ ⇒ 这条流后面不会再有事件 ⇒ ⇒ 读下去会把「停」读成「还在跑」。
    pub fn is_terminal(&self) -> bool {
        matches!(self, Self::Final { .. } | Self::Paused { .. } | Self::Error { .. })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn is_terminal_only_for_final_and_error() {
        let e = AgentStreamEvent::Error {
            agent: "x".into(),
            error: AgentError::Interrupted,
        };
        assert!(e.is_terminal());

        let f = AgentStreamEvent::Final {
            agent: "x".into(),
            message: Message::user(""),
        };
        assert!(f.is_terminal());

        let t = AgentStreamEvent::TokenDelta {
            agent: "x".into(),
            delta: "hi".into(),
        };
        assert!(!t.is_terminal());
    }

    /// ⚠️ **暂停对这条流也是终态**（官方口径：resume ＝ 新开一个 run）
    /// ⇒ ⇒ 消费者读下去会把「停」读成「还在跑」。
    #[test]
    fn a_pause_is_terminal_for_this_stream() {
        let p = AgentStreamEvent::Paused {
            agent: "x".into(),
            request: RequestInput::new("approve?"),
        };
        assert!(p.is_terminal());
        assert_eq!(p.agent_name(), Some("x"), "Paused 也要报出它是哪个 agent 暂停的");
    }

    #[test]
    fn agent_name_extraction() {
        let e = AgentStreamEvent::Handoff {
            from: "a".into(),
            to: "b".into(),
            context_size: 1,
        };
        assert_eq!(e.agent_name(), Some("a"));
    }
}
