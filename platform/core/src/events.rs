use std::sync::{Arc, Mutex};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Event {
    InstallStarted { plugin_id: String },
    InstallCompleted { plugin_id: String },
    InstallFailed { plugin_id: String, error: String },
    RemoveCompleted { plugin_id: String },
    AiMessage { conversation_id: String },
}

type Listener = Arc<dyn Fn(&Event) + Send + Sync>;

#[derive(Clone, Default)]
pub struct EventBus {
    listeners: Arc<Mutex<Vec<Listener>>>,
}

impl EventBus {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn subscribe<F>(&self, f: F)
    where
        F: Fn(&Event) + Send + Sync + 'static,
    {
        self.listeners.lock().unwrap().push(Arc::new(f));
    }

    pub fn emit(&self, event: Event) {
        tracing::debug!(?event, "event");
        for listener in self.listeners.lock().unwrap().iter() {
            listener(&event);
        }
    }
}
