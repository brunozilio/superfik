//! The engine boundary: what every engine implements and what it talks to.

use std::sync::Arc;

use superfik_core::{AskId, Decision, EngineEvent, EngineKind, ModelOption, PermissionMode, PromptRequest, RunId};

/// Receives engine events. Implemented by backends (to forward events to a
/// client) and by tests (to record them). Called from engine threads.
pub trait EventSink: Send + Sync {
    fn emit(&self, run: RunId, event: EngineEvent);
}

impl<F> EventSink for F
where
    F: Fn(RunId, EngineEvent) + Send + Sync,
{
    fn emit(&self, run: RunId, event: EngineEvent) {
        self(run, event);
    }
}

/// Control over an in-flight run.
pub trait RunHandle: Send {
    /// Stops the run. The engine emits [`EngineEvent::Cancelled`] unless the
    /// run had already finished. Calling it twice is harmless.
    fn cancel(&mut self);

    /// Answers an [`EngineEvent::Asked`]. Unknown or already answered asks
    /// are ignored. Engines that never ask keep the default.
    fn answer(&mut self, _ask: &AskId, _decision: &Decision) {}

    /// Changes what the rest of the run may do without asking.
    fn set_mode(&mut self, _mode: PermissionMode) {}
}

/// An execution engine able to run prompts.
pub trait AgentEngine: Send + Sync {
    fn kind(&self) -> EngineKind;

    /// Models this engine can run, in display order.
    fn models(&self) -> Vec<ModelOption>;

    /// Whether the engine's CLI or credentials were found on this machine.
    /// A missing engine stays selectable; its runs fail with a clear notice.
    fn is_installed(&self) -> bool {
        true
    }

    /// Starts a run. Events (ending with exactly one terminal event) are
    /// delivered to `sink` asynchronously. Errors are returned only when the
    /// request is rejected up front; failures after start arrive as
    /// [`EngineEvent::Failed`].
    fn start(
        &self,
        run: RunId,
        request: &PromptRequest,
        sink: Arc<dyn EventSink>,
    ) -> Result<Box<dyn RunHandle>, EngineError>;
}

#[derive(Debug, thiserror::Error)]
pub enum EngineError {
    #[error("no engine registered for {0}")]
    UnknownEngine(&'static str),
    #[error("model `{model}` belongs to {expected}, not {actual}")]
    WrongEngine { model: String, expected: &'static str, actual: &'static str },
    #[error("failed to start {engine}: {source}")]
    Spawn {
        engine: &'static str,
        #[source]
        source: std::io::Error,
    },
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use super::*;

    #[test]
    fn closures_are_sinks() {
        let seen = Arc::new(Mutex::new(Vec::new()));
        let record = Arc::clone(&seen);
        let sink: Arc<dyn EventSink> = Arc::new(move |_run: RunId, event: EngineEvent| {
            if let Ok(mut events) = record.lock() {
                events.push(event);
            }
        });
        sink.emit(RunId::new(), EngineEvent::Cancelled);
        assert_eq!(*seen.lock().expect("lock"), vec![EngineEvent::Cancelled]);
    }

    #[test]
    fn wrong_engine_message_is_readable() {
        let error = EngineError::WrongEngine { model: "gpt".into(), expected: "Codex", actual: "Claude Code" };
        assert_eq!(error.to_string(), "model `gpt` belongs to Codex, not Claude Code");
    }
}
