//! Workflow state with ADK 2.0 scoping semantics.
//!
//! ADK 2.0 lets a node read/write session state through `ctx.state`, with a
//! `temp:` prefix marking values that only live for the current session.
//! We keep the same convention: `temp:` keys are dropped when a run
//! completes normally, plain keys survive a checkpoint/resume round-trip.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};



/// Scope prefix for values that live only for the current run.
pub const TEMP_PREFIX: &str = "temp:";

/// Shared state map handed to every node of one run.
#[derive(Clone, Default)]
pub struct WorkflowState {
    inner: Arc<Mutex<BTreeMap<String, serde_json::Value>>>,
}

impl WorkflowState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn get(&self, key: &str) -> Option<serde_json::Value> {
        self.inner.lock().ok()?.get(key).cloned()
    }

    pub fn set(&self, key: impl Into<String>, value: serde_json::Value) {
        if let Ok(mut map) = self.inner.lock() {
            map.insert(key.into(), value);
        }
    }

    pub fn remove(&self, key: &str) {
        if let Ok(mut map) = self.inner.lock() {
            map.remove(key);
        }
    }

    /// Is this key temporary (dropped at the end of a completed run)?
    pub fn is_temp(key: &str) -> bool {
        key.starts_with(TEMP_PREFIX)
    }

    /// Snapshot for checkpointing.
    pub fn snapshot(&self) -> BTreeMap<String, serde_json::Value> {
        self.inner.lock().map(|m| m.clone()).unwrap_or_default()
    }

    /// Restore from a checkpoint snapshot.
    pub fn from_snapshot(map: BTreeMap<String, serde_json::Value>) -> Self {
        Self {
            inner: Arc::new(Mutex::new(map)),
        }
    }

    /// Drop every temporary (`temp:`) key.
    pub fn clear_temp(&self) {
        if let Ok(mut map) = self.inner.lock() {
            map.retain(|k, _| !Self::is_temp(k));
        }
    }

    /// Number of keys currently held (test/diagnostic helper).
    pub fn len(&self) -> usize {
        self.inner.lock().map(|m| m.len()).unwrap_or(0)
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

impl std::fmt::Debug for WorkflowState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WorkflowState")
            .field("keys", &self.snapshot().keys().collect::<Vec<_>>())
            .finish()
    }
}

/// Serializable snapshot of the state map.
pub type StateSnapshot = BTreeMap<String, serde_json::Value>;
